// truth_upper.cpp — the air from 86 to 1000 km: U.S. Standard Atmosphere, 1976, equations 6 to 8 and 25 to 42, as a system of differential
// equations that is solved here by Gragg's midpoint rule and extrapolation (Bulirsch and Stoer) from 86 km to the height asked for. Nothing of
// scripts/oracle/constants.py, which has the library's numbers from Taylor series and closed forms, is used.
#include "air.hpp"
#include <mutex>
using namespace air;

namespace {
constexpr int STATES = 7;                                             // ln(n T) of N2, O, O2, Ar and He, ∫ g/(R* T) dZ, and eq. 39's integral from 150 km
constexpr mpfr_prec_t WORK = 300;
using State = std::array<R, STATES>;

struct Us76 {
    R r0{"6356.766"}, rs{"8314.32"}, na{"6.022169e26"}, m0{"28.9644"}, t7{"186.8673"}, t9{240}, l9{12}, hot{1000};
    R m[6] = {R("28.0134"), R("31.9988") / R(2), R("31.9988"), R("39.948"), R("4.0026"), R("2.01594") / R(2)};         // table 3, and half a molecule
    R n7[5] = {R("1.129794e20"), R("8.6e16"), R("3.030898e19"), R("1.3514e18"), R("7.5817e14")};
    R a[6] = {R(0), R("6.986e20"), R("4.863e20"), R("4.487e20"), R("1.7e21"), R("3.305e21")};
    R b[6] = {R(0), R("0.75"), R("0.75"), R("0.87"), R("0.691"), R("0.5")};
    R q[5] = {R(0), R("-5.809644e-4"), R("1.366212e-4"), R("9.434079e-5"), R("-2.457369e-4")};
    R u[5] = {R(0), R("56.90311"), R(86), R(86), R(86)};
    R w[5] = {R(0), R("2.706240e-5"), R("8.333333e-5"), R("8.333333e-5"), R("6.666667e-4")};
    R low_q{"-3.416248e-3"}, low_u{97}, low_w{"5.008765e-4"}, zero{"273.15"}, tc, amp, axis, lambda, g0k;
    Us76() {
        R span(19);
        tc = (l9 * span * t9 + t7 * t7 - t9 * t9) / (l9 * span + R(2) * t7 - R(2) * t9);         // B-8, B-5 and B-9
        amp = t7 - tc;
        axis = span * amp / sqrt(amp * amp - (t9 - tc) * (t9 - tc));
        lambda = l9 / (hot - R(360));
        g0k = K().g * R(1000);                                        // m²/s² a km
    }
    // The temperature and its slope (K/km). At a stop the slope is that of the layer above, and all but 110 km's are the same on both sides.
    void warm(const R &z, R &t, R &dt) const {
        if (z <= R(91)) { t = t7, dt = R(0); return; }
        if (z <= R(110)) {
            R x = (z - R(91)) / axis, s = sqrt(R(1) - x * x);
            t = tc + amp * s, dt = -amp / axis * x / s;
            return;
        }
        if (z <= R(120)) { t = t9 + l9 * (z - R(110)), dt = l9; return; }
        R e = (hot - R(360)) * exp(-lambda * (z - R(120)) * (r0 + R(120)) / (r0 + z)), f = (r0 + R(120)) / (r0 + z);
        t = hot - e, dt = lambda * f * f * e;
    }
};
const Us76 &air76() { static const Us76 x = [] { Precision p(WORK + 20); return Us76(); }(); return x; }

// The system's right-hand side at z km, in the layer that holds `inside`.
State slope(const R &z, const State &y, double inside) {
    const Us76 &c = air76();
    State d;
    R t, dt, one_(1);
    c.warm(z, t, dt);
    R g = K().g * c.r0 * c.r0 / ((c.r0 + z) * (c.r0 + z)) * R(1000) / (c.rs * t), n[5];           // g/(R* T) a km
    for (int i = 0; i < 5; i++) n[i] = exp(y[i]) / t;
    R k(0);
    if (inside < 95) k = R(120);
    else if (inside < 115) k = z >= R(115) ? R(0) : R(120) * exp(one_ - R(400) / (R(400) - (z - R(95)) * (z - R(95))));
    R all = n[0] + n[1] + n[2], mean = (n[0] * c.m[0] + n[1] * c.m[1] + n[2] * c.m[2]) / all;
    d[0] = -(inside < 100 ? c.m0 : c.m[0]) * g;
    for (int i = 1; i < 5; i++) {
        R around = i < 3 ? n[0] : all, m = inside < 100 ? c.m0 : i < 3 ? c.m[0] : mean;
        R diff = c.a[i] / around * pow(t / c.zero, c.b[i]), alpha = i == 4 ? R("-0.4") : R(0);
        R x = z - c.u[i], v = c.q[i] * x * x * exp(-c.w[i] * x * x * x);
        if (i == 1 && inside < 97) { R o = c.low_u - z; v += c.low_q * o * o * exp(-c.low_w * o * o * o); }
        d[i] = -(diff / (diff + k) * (c.m[i] * g + m * g * k / diff + alpha * dt / t) + v);
    }
    d[5] = g;
    d[6] = R(0);
    if (inside >= 150 && inside < 500) {                              // φ/D (T)^(3/4) e^(M(H) ∫), per km, its constants outside
        R diff = c.a[5] / (all + n[3] + n[4]) * pow(t / c.zero, c.b[5]);
        d[6] = R("7.2e11") * R(1000) / diff * pow(t, R("0.75")) * exp(c.m[5] * y[5]);
    }
    return d;
}

// One step from z by h km. False where sixteen columns do not settle to some 1e-34.
bool step(const R &z, const State &y, const R &h, double inside, State &out) {
    constexpr int MOST = 16;
    std::vector<State> row, last;
    State first = slope(z, y, inside);
    for (int j = 0; j < MOST; j++) {
        int n = 2 * (j + 1);
        R s = h / R(n), two = s * R(2);
        State a = y, b;
        for (int i = 0; i < STATES; i++) b[i] = y[i] + s * first[i];
        for (int k = 1; k < n; k++) {
            State f = slope(z + s * R(k), b, inside);
            for (int i = 0; i < STATES; i++) { R next = a[i] + two * f[i]; a[i] = b[i]; b[i] = next; }
        }
        State f = slope(z + h, b, inside);
        row.assign(1, State());
        for (int i = 0; i < STATES; i++) row[0][i] = (a[i] + b[i] + s * f[i]) / R(2);
        for (int k = 1; k <= j; k++) {
            R ratio = R(n) / R(2 * (j - k + 1)), part = ratio * ratio - R(1);
            row.push_back(State());
            for (int i = 0; i < STATES; i++) row[k][i] = row[k - 1][i] + (row[k - 1][i] - last[k - 1][i]) / part;
        }
        if (j > 5) {
            bool settled = true;
            for (int i = 0; i < STATES && settled; i++) {
                R off = abs(row[j][i] - row[j - 1][i]), size = i == 6 ? abs(row[j][i]) : R(1);
                if (off > size * R("1e-34")) settled = false;
            }
            if (settled) { out = row[j]; return true; }
        }
        last = row;
    }
    return false;
}

struct Stop { double z, reach; State y; };                            // a height from which the next is one step away, and how far that is
const double STOPS[] = {86, 91, 95, 97, 100, 110, 115, 120, 150, 500, 1000};

const std::vector<Stop> &path() {
    static const std::vector<Stop> all = [] {
        Precision p(WORK);
        const Us76 &c = air76();
        std::vector<Stop> v;
        State y;
        for (int i = 0; i < 5; i++) y[i] = ln(c.n7[i] * c.t7);
        double z = 86, h = 0.5;
        for (int k = 0; k + 1 < (int)(sizeof STOPS / sizeof *STOPS); k++) {
            while (z < STOPS[k + 1]) {
                h = std::min(h, STOPS[k + 1] - z);
                State next;
                if (!step(R(z), y, R(h), z + h / 2, next)) { h /= 2; continue; }
                v.push_back({z, h, y});
                y = next, z += h, h *= 1.5;
                h = std::ldexp(std::floor(std::ldexp(h, 12)), -12);
                if (h < 0x1p-12) throw std::runtime_error("truth: the upper air's steps grew too small");
            }
        }
        v.push_back({1000, 0, y});
        return v;
    }();
    return all;
}

struct Gases { R t, n[6]; };                                          // the temperature (K) and the number densities (1/m³)
}

// The gases at a height of z m from 86 to 1000 km.
static Gases gases(const R &metres) {
    R z = metres / R(1000), dt;
    const auto &p = path();
    const Us76 &c = air76();
    size_t i = 0;
    while (i + 1 < p.size() && z > R(p[i + 1].z)) i++;
    State y = p[i].y;
    if (z > R(p[i].z)) {
        R h = z - R(p[i].z);
        if (h < R(p[i].reach) && !step(R(p[i].z), y, h, p[i].z + p[i].reach / 2, y)) throw std::runtime_error("truth: a step into the upper air did not settle");
        if (!(h < R(p[i].reach))) y = p[i + 1].y;
    }
    Gases g;
    c.warm(z, g.t, dt);
    for (int k = 0; k < 5; k++) g.n[k] = exp(y[k]) / g.t;
    g.n[5] = R(0);
    if (z >= R(150)) {                                                // eq. 39; over 500 km its integral is left out, as the standard says
        size_t top = 0;
        while (p[top].z < 500) top++;
        R t11, none, far = p[top].y[5], power("0.75");
        c.warm(R(500), t11, none);
        R flow = z < R(500) ? (p[top].y[6] - y[6]) * exp(-c.m[5] * far) / pow(t11, power) : R(0);
        g.n[5] = (R("8e10") + flow) * pow(t11 / g.t, power) * exp(-c.m[5] * (y[5] - far));
    }
    return g;
}

// The pressure and the temperature below 86 km: the standard atmosphere's at the geopotential altitude.
static void low(const R &z, R &p, R &t) {
    R r0(6356766), h = r0 * z / (r0 + z);
    p = isa_p(h), t = isa_t(h);
}
static bool has(double z) { return z > -6356766 && z <= 1000000; }

void register_upper() {
    std::vector<double> edges{86000, 91000, 95000, 97000, 100000, 106500, 110000, 113125, 114875, 115000, 120000, 150000, 200000, 400000, 500000, 1000000};
    Arg ground{'u', -1000, 86000, {0, 11000, 86000, 85999.5, 80000}}, lower{'u', 86000, 150000, edges}, upper{'u', 150000, 1000000, edges};
    upper.special.insert(upper.special.end(), {1000001, INF, -INF, NaN, -6356766, 0});
    auto draw = [=](std::mt19937_64 &rng, double *a) {                // a fifth below 86 km, and of the rest as many below 150 km as above
        int which = rng() % 5;
        a[0] = ::draw(which == 0 ? ground : which < 3 ? lower : upper, rng);
    };
    auto sum = [](const double *a, bool mass) {                       // of the gases' numbers, or of their masses
        Precision p(WORK);
        Gases g = gases(R(a[0]));
        R s(0);
        for (int i = 0; i < 6; i++) s += mass ? g.n[i] * air76().m[i] : g.n[i] * g.t * air76().rs;
        return one(s / air76().na);
    };
    add_drawn("badal_us76_temperature", draw, [](const double *a) {
        if (!has(a[0])) return one(nan_());
        R p, t;
        if (a[0] < 86000) low(R(a[0]), p, t);
        else { Precision w(WORK); air76().warm(R(a[0]) / R(1000), t, p); }
        return one(t);
    });
    add_drawn("badal_us76_pressure", draw, [=](const double *a) {
        if (!has(a[0])) return one(nan_());
        if (a[0] >= 86000) return sum(a, false);
        R p, t;
        low(R(a[0]), p, t);
        return one(p);
    }, 2);
    add_drawn("badal_us76_density", draw, [=](const double *a) {
        if (!has(a[0])) return one(nan_());
        if (a[0] >= 86000) return sum(a, true);
        R p, t;
        low(R(a[0]), p, t);
        return one(p / (K().r * t));
    }, 2);
    // A result holds five values, so hydrogen has a name of its own.
    auto composition = [](const double *a, bool hydrogen) {
        static const char *share[6] = {"0.78084", "0", "0.209476", "0.00934", "0.00000524", "0"};
        if (!has(a[0])) return Answer::fail(4);
        R n[6];
        if (a[0] >= 86000) {
            Precision p(WORK);
            Gases g = gases(R(a[0]));
            for (int i = 0; i < 6; i++) n[i] = g.n[i];
        } else {
            R p, t;
            low(R(a[0]), p, t);
            for (int i = 0; i < 6; i++) n[i] = R(share[i]) * p * air76().na / (air76().rs * t);
        }
        return hydrogen ? one(n[5]) : Answer().f(n[0]).f(n[1]).f(n[2]).f(n[3]).f(n[4]);
    };
    add_drawn("badal_us76_composition", draw, [=](const double *a) { return composition(a, false); }, 2);
    add_drawn("badal_us76_composition_hydrogen", draw, [=](const double *a) { return composition(a, true); }, 2);
}
