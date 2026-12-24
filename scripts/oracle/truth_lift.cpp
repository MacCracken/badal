// truth_lift.cpp — the exact values of what is solved for: the condensation level, the wet bulb, the pseudo-adiabat, and the stability
// indices that use them.
#include "lift.hpp"
using namespace air;

static Answer lcl_answer(const double *a) {
    if (!(a[0] > -273.15) || !std::isfinite(a[0]) || !std::isfinite(a[1])) return Answer::fail(1);
    double spread = std::fabs(a[0] - a[1]);
    Precision more(500 + (spread > 0 && spread < 1 ? (long)(-std::log2(spread)) : 0));
    Lcl l = lcl(R(a[0]) + K().kelvin, R(a[1]), a[1] >= a[0], R(a[2]));
    return l.code ? Answer::fail(l.code) : Answer().f(l.p).f(l.t).f(l.z);
}

// ASHRAE's balance as it is printed, times P - e_s(t*) so that it has no pole where water boils, solved for the bulb. Up to 2501/2.326 °C,
// where its latent heat ends, it has one root (math.md): between the dry bulb, or where water boils if that is lower, and the vapour's pole.
static Answer bulb(const double *a) {
    if (!(a[1] > 0 && a[1] <= 100)) return Answer::fail(3);
    if (!(a[0] > -273.15) || !std::isfinite(a[0]) || a[0] > 1075) return Answer::fail(1);
    Precision more(900);
    R t(a[0]), p(a[2]), full = es(t), eps("0.621945"), e = R(a[1]) * full / R(100);
    if (!(p > e) || !p.finite()) return Answer::fail(2);
    if (a[1] == 100 || mpfr_zero_p(full.v)) return one(t);
    R w = eps * e / (p - e);
    auto balance = [&](const R &d) {
        R x = t - d, s = es(x);
        return (w * (R(2501) + R("1.86") * t - R("4.186") * x) + R("1.006") * d) * (p - s) - (R(2501) - R("2.326") * x) * eps * s;
    };
    R least("1e-700");
    if (full >= p) { R x = ln(p / K().e0); least = t - K().b * x / (K().a - x); }
    return one(t - root(balance, least, t + K().b));
}

// A parcel's temperature at a pressure, or the code.
static long parcel(const double *a, double target, R &t) {
    if (!(target > 0) || !std::isfinite(target)) return 2;
    if (!(a[0] > -273.15) || !std::isfinite(a[0]) || !std::isfinite(a[1])) return 1;
    R t0 = R(a[0]) + K().kelvin, p0(a[2]), p1(target);
    Lcl l = lcl(t0, R(a[1]), a[1] >= a[0], p0);
    if (l.code) return l.code;
    if (p1 >= l.p) { t = t0 * pow(p1 / p0, K().r / K().cp); return 0; }
    if (l.t > R(1e90)) return -999;                                                             // its cube is past where the limit holds
    Point end;
    if (!moist(l.t, l.p, ln(p1 / l.p), end)) return 2;
    t = end.t;
    return 0;
}

// ── the sounding ────────────────────────────────────────────────────────────────────────────────────────────────────
// Arguments: the number of levels, the dew point (K), 13 pressures and 13 temperatures. The parcel is followed over cells of at most 0.02
// in ln P, each within one level and on one side of the condensation level. A cell is searched for crossings by the buoyancy at its ends
// and, where its slope turns inside, at the turn.
constexpr int LEVELS = 13;
struct Cell { R v0, v1, t0, env0, rate; bool dry; };                                      // heights ln(P₀/P); the temperatures at v0

struct Parcel {
    R p0, t0;
    bool steep;                                                                          // a level so hot that its line leaves a sliver of energy
    // The temperature, and its integral over the height, at s over a cell's foot.
    Point at(const Cell &c, const R &s) const {
        if (mpfr_zero_p(s.v)) return {c.t0, R(0)};
        if (c.dry) {
            R k = K().r / K().cp, t = c.t0 * exp(-k * s);
            return {t, (c.t0 - t) / k};
        }
        double off;
        Point q = long_step(c.t0, p0 * exp(-c.v0), -s, off, steep ? 20 : 10);
        if (off > (steep ? 1e-75 : 1e-32)) throw std::runtime_error("truth: a cell is too long");
        return {q.t, -q.area};
    }
    R lift(const Cell &c, const R &s) const { return at(c, s).t - c.env0 - c.rate * s; }
    R bend(const Cell &c, const R &s) const {                                            // the lift's slope
        R t = at(c, s).t;
        return -(c.dry ? K().r / K().cp * t : slope(t, p0 * exp(-(c.v0 + s)))) - c.rate;
    }
    R area(const Cell &c, const R &a, const R &b) const {
        return at(c, b).area - at(c, a).area - (c.env0 * (b - a) + c.rate * (b * b - a * a) / R(2));
    }
};
template <class F> R between(F f, R a, R b, double settled) {                            // a root between two points of opposite signs
    bool up = f(a) < R(0);
    for (int i = 0; i < 24; i++) { R m = (a + b) / R(2); ((f(m) < R(0)) == up ? a : b) = m; }
    R fa = f(a), fb = f(b);
    for (int i = 0; i < 40; i++) {
        if (mpfr_zero_p(fb.v) || mpfr_equal_p(fa.v, fb.v)) return b;
        R x = b - fb * (b - a) / (fb - fa), moved = abs(x - b);
        a = b, fa = fb, b = x, fb = f(x);
        if (moved.d() < settled) return x;
    }
    throw std::runtime_error("truth: a crossing did not settle");
}

static Answer sounding(const double *a) {
    int n = (int)a[0];
    const double *p = a + 2, *t = a + 2 + LEVELS;
    if (n < 2) return Answer::fail(5);
    for (int i = 0; i < n; i++) if (!(p[i] > 0) || !std::isfinite(p[i]) || (i && p[i] >= p[i - 1])) return Answer::fail(2);
    for (int i = 0; i < n; i++) if (!(t[i] > 0) || !std::isfinite(t[i])) return Answer::fail(1);
    if (!std::isfinite(a[1])) return Answer::fail(1);
    // The energy next to a level of H kelvin is as little as the square of the lift over H, and over a level an f64 thick 1e16 times less.
    double hottest = *std::max_element(t, t + n);
    if (t[0] > 1e90) return Answer::outside();                                                  // the parcel's cube is past where the limit holds
    bool steep = hottest > 1e5;
    Parcel q{R(p[0]), R(t[0]), steep};
    double settled = steep ? 1e-120 : 1e-24;
    Lcl l = lcl(q.t0, R(a[1]) - K().kelvin, a[1] >= t[0], q.p0);
    if (l.code) return Answer::fail(l.code);
    Precision less(steep ? 600 + 2 * std::ilogb(hottest) : 320);
    R level = ln(q.p0 / l.p), here(0), now = q.t0;
    // Stretches of one sign, from the ground up.
    struct Stretch { R v0, v1, area; int sign; };
    std::vector<Stretch> all;
    bool above = false;
    for (int i = 0; i + 1 < n; i++) {
        R foot = ln(q.p0 / R(p[i])), head = ln(q.p0 / R(p[i + 1])), rate = (R(t[i + 1]) - R(t[i])) / (head - foot);
        here = foot;
        while (here < head) {
            if (!above && here >= level) above = true, now = l.t;
            R stop = here + R(0.02);
            if (stop > head) stop = head;
            if (!above && stop > level) stop = level;
            Cell c{here, stop, now, R(t[i]) + rate * (here - foot), rate, !above};
            if (above && es(now - K().kelvin) >= q.p0 * exp(-here)) return Answer::fail(2);
            R s = stop - here, y0 = q.lift(c, R(0)), y1 = q.lift(c, s), d0 = q.bend(c, R(0)), d1 = q.bend(c, s);
            std::vector<R> marks{R(0)};
            auto split = [&](const R &from, const R &to) {
                if ((q.lift(c, from) < R(0) && q.lift(c, to) > R(0)) || (q.lift(c, from) > R(0) && q.lift(c, to) < R(0)))
                    marks.push_back(between([&](const R &x) { return q.lift(c, x); }, from, to, settled));
            };
            bool same = !(y0 < R(0) && y1 > R(0)) && !(y0 > R(0) && y1 < R(0));
            bool turns = (d0 < R(0) && d1 > R(0)) || (d0 > R(0) && d1 < R(0));
            if (same && turns) {
                R turn = between([&](const R &x) { return q.bend(c, x); }, R(0), s, settled);
                split(R(0), turn);
                split(turn, s);
            } else split(R(0), s);
            marks.push_back(s);
            for (size_t k = 0; k + 1 < marks.size(); k++) {
                R mid = q.lift(c, (marks[k] + marks[k + 1]) / R(2));
                all.push_back({here + marks[k], here + marks[k + 1], q.area(c, marks[k], marks[k + 1]), mid > R(0) ? 1 : -1});
            }
            now = q.at(c, s).t;
            here = stop;
        }
        here = head;
    }
    if (above && es(now - K().kelvin) >= R(p[n - 1])) return Answer::fail(2);
    // The level of free convection, the equilibrium level, and the energies between.
    size_t first = 0;
    while (first < all.size() && !(all[first].sign > 0 && all[first].v0 >= level - R(1e-40))) first++;
    if (first == all.size()) return Answer().f(R(0)).f(R(0)).f(R(0)).f(R(0)).n(0);
    R cape(0), cin(0), el(0);
    for (size_t i = 0; i < first; i++) if (all[i].sign < 0) cin -= all[i].area;
    for (size_t i = first; i < all.size(); i++) if (all[i].sign > 0) cape += all[i].area;
    bool ends = all.back().sign < 0;
    if (ends) {
        size_t i = all.size() - 1;
        while (all[i - 1].sign < 0) i--;
        el = q.p0 * exp(-all[i].v0);
    }
    return Answer().f(K().r * cape).f(K().r * cin).f(q.p0 * exp(-all[first].v0)).f(ends ? el : R(0)).n(1 + 2 * ends);
}

static void draw_sounding(std::mt19937_64 &g, double *a) {
    auto unit = [&] { return std::generate_canonical<double, 53>(g); };
    int n = 2 + g() % (LEVELS - 1);
    double *p = a + 2, *t = a + 2 + LEVELS;
    double ground = 85000 + 20000 * unit(), top = 8000 + 60000 * unit();
    a[0] = n;
    p[0] = ground;
    t[0] = 275 + 35 * unit();
    double wiggle = g() % 3 ? 1 : 4, lapse = 4 + 6 * unit();                             // K, and K/km
    for (int i = 1; i < n; i++) {
        p[i] = ground * std::pow(top / ground, (i - 0.4 * unit()) / (n - 1));
        double z = 8.4 * std::log(p[i - 1] / p[i]);
        t[i] = std::max(195.0, t[i - 1] - lapse * z + wiggle * (unit() - 0.5));
        if (g() % 4 == 0) p[i] = std::round(p[i]), t[i] = std::round(t[i] * 10) / 10;
    }
    if (g() % 10 == 0) {                                                                 // all of the energy between two levels some ulps apart
        a[0] = n = 3;
        p[1] = p[2] = ground * std::exp(-0.7 - 6 * unit());
        for (int k = 1 + g() % 4; k > 0; k--) p[2] = std::nextafter(p[2], 0);
        t[1] = t[0] + unit(), t[2] = 150 * unit() + 1e-3;
        for (int i = 3; i < LEVELS; i++) p[i] = t[i] = 0;
    }
    a[1] = t[0] - (g() % 8 ? 20 * unit() * unit() : -unit());                            // one in eight is saturated
    int wrong = g() % 60;
    if (wrong == 0) p[n - 1] = p[n - 2];
    if (wrong == 1) t[n / 2] = -1;
    if (wrong == 2) a[0] = 1;
    if (wrong == 3) a[1] = NaN;
}

void register_lift() {
    add_drawn("badal_sounding_cape_cin", draw_sounding, sounding, 10);
    Arg celsius{'u', -40, 45, {0, 20, 30, 25, -273.15, NaN, 1e-3}};
    Arg dew{'u', -60, 32, {0, 20, 30, 10, -243.5, -250, INF}};
    Arg surface{'u', 60000, 106000, {101325, 100000, 0, -1, 500}};
    Arg target{'u', 15000, 101325, {50000, 0, 85000, 100000, NaN}};
    add("badal_lifting_condensation_level_exact", {celsius, dew, surface}, lcl_answer);
    add_drawn("badal_lcl_near_saturation", [](std::mt19937_64 &g, double *a) {                      // a spread of any size, down to none
        auto unit = [&] { return std::generate_canonical<double, 53>(g); };
        a[0] = g() % 4 ? -40 + 85 * unit() : 0;
        double s = std::exp(-(a[0] == 0 ? 300 : 40) * unit());
        a[1] = a[0] - s;
        a[2] = 60000 + 45000 * unit();
    }, lcl_answer);
    add("badal_wet_bulb_temperature_psychrometric", {{'u', -60, 60, {0, 20, 30, 40, 100, 150, 300, 814, 815, 1050, 1075, 1076, -237.6, -243.5, -250, -273.15, INF, NaN}},
        {'u', 0, 100, {100, 50, 30, 0, 101, 1e-6, NaN}}, {'l', 1000, 200000, {101325, 80000, 611.2, 0, 1e9, 1.1e9, INF, NaN}}}, bulb);
    add_drawn("badal_wet_bulb_near_saturation", [](std::mt19937_64 &g, double *a) {
        auto unit = [&] { return std::generate_canonical<double, 53>(g); };
        a[0] = g() % 3 ? -40 + 85 * unit() : 1e-9 * unit();
        a[1] = 100 - 100 * std::exp(-36 * unit());
        a[2] = 60000 + 45000 * unit();
    }, bulb);
    add("badal_moist_adiabatic_lapse_rate", {{'u', 180, 380, {273.15, 0, -1, 29.65, 20}}, {'l', 100, 110000, {101325, 611.2, 0, -5}}}, [](const double *a) {
        if (a[0] <= 0 || a[1] <= 0) return one(R(0.0098));
        R t(a[0]), p(a[1]), e = es(t - K().kelvin), k = K().g / K().cp;
        if (e >= p) return one(K().g * K().rv * t / (K().r * K().lv));
        R r = K().eps * e / (p - e);
        return one(k * (R(1) + K().lv * r / (K().r * t)) / (R(1) + K().lv * K().lv * r / (K().cp * K().rv * t * t)));
    });
    add("badal_moist_adiabat_temperature", {{'u', 180, 325, {293, 273.15, 0, -1, NaN, 30, 272}}, {'l', 2000, 110000, {100000, 0, INF}},
        {'l', 2000, 110000, {80000, 60000, 50000, 40000, -1}}}, [](const double *a) {
        if (!(a[0] > 0) || !std::isfinite(a[0])) return Answer::fail(1);
        for (int i = 1; i < 3; i++) if (!(a[i] > 0) || !std::isfinite(a[i])) return Answer::fail(2);
        if (a[0] > 1e90) return Answer::fail(-999);                                             // its cube is past where the limit holds
        Point end;
        return moist(R(a[0]), R(a[1]), ln(R(a[2]) / R(a[1])), end) ? one(end.t) : Answer::fail(2);
    }, 5);
    add("badal_parcel_temperature", {celsius, dew, surface, target}, [](const double *a) {
        R t;
        long code = parcel(a, a[3], t);
        return code ? Answer::fail(code) : one(t);
    }, 5);
    auto lifted = [](const double *a) {
        R t;
        long code = parcel(a, 50000, t);
        return code ? Answer::fail(code) : one(R(a[3]) + K().kelvin - t);
    };
    add("badal_lifted_index_from_surface", {celsius, dew, surface, {'u', -45, 5, {-10, -15, 0}}}, lifted, 5);
    add_drawn("badal_lifted_index_near_parcel", [](std::mt19937_64 &g, double *a) {                  // the f64 nearest the parcel's, or near it
        auto unit = [&] { return std::generate_canonical<double, 53>(g); };
        a[0] = -10 + 45 * unit(), a[1] = a[0] - 15 * unit(), a[2] = 90000 + 15000 * unit();
        if (g() % 2) a[0] = 28.81422443106911 + (g() % 2 ? 1 : -1) * std::pow(10, -2 - 5 * unit()), a[1] = a[0] - 5, a[2] = 100000;   // to 0 °C at 500 hPa
        R t;
        if (parcel(a, 50000, t)) return;
        a[3] = (t - K().kelvin).d();
        if (g() % 2) a[3] += std::ldexp(a[3], -10 - (int)(g() % 36));
    }, lifted, 10);
    add("badal_classify_stability", {{'u', 0.004, 0.012, {0.0098, 0.006, 0.0101, 0.0095, 0.0063, 0.0057, NaN, INF}}, {'i', 0, 1, {}}}, [](const double *a) {
        R off = R(a[0]) - R(a[1] != 0 ? "0.006" : "0.0098");
        return Answer().n(abs(off) < R("0.0003") ? 1 : off > R(0) ? 2 : 0);
    });
    Arg kelvin{'u', 200, 320, {300, 280, 0, -1}};
    Arg depth{'u', -100, 12000, {1000, 0}};
    add("badal_cape_simple", {kelvin, kelvin, depth}, [](const double *a) {
        return one(a[1] <= 0 || a[2] <= 0 || a[0] <= a[1] ? R(0) : K().g * (R(a[0]) - R(a[1])) / R(a[1]) * R(a[2]));
    });
    add("badal_cin_simple", {kelvin, kelvin, depth}, [](const double *a) {
        return one(a[1] <= 0 || a[2] <= 0 || a[0] >= a[1] ? R(0) : K().g * (R(a[1]) - R(a[0])) / R(a[1]) * R(a[2]));
    });
    Arg level{'u', -60, 30, {0, 20, -10, 14, 1e-3, 1e17, -1e17}};
    add("badal_lifted_index", {level, level}, [](const double *a) { return one(R(a[0]) - R(a[1])); });
    add("badal_k_index", {level, level, level, level, level}, [](const double *a) {
        Precision more(2000);
        return one((R(a[0]) - R(a[1])) + R(a[2]) - (R(a[3]) - R(a[4])));
    });
    add("badal_total_totals", {level, level, level}, [](const double *a) {
        Precision more(2000);
        return one((R(a[0]) - R(a[1])) + (R(a[2]) - R(a[1])));
    });
    add("badal_brunt_vaisala_squared", {kelvin, {'u', -0.02, 0.02, {0}}}, [](const double *a) {
        return one(a[0] <= 0 ? R(0) : K().g / R(a[0]) * R(a[1]));
    });
}
