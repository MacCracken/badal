// truth_grid.cpp — the exact values of the soorat, thermal and coupling modules: fields on grids, and the heat between ground and air.
#include "air.hpp"
using namespace air;

static R f32(double x) { return R((double)(float)x); }                // an argument as the f32 that the port takes

// ── the noise ───────────────────────────────────────────────────────────────────────────────────────────────────────
// Perlin's reference permutation (2002), and the choice of slopes by a hash's last two bits: (x + y, -x + y, x - y, -x - y).
static const int PERMUTATION[256] = {
    151,160,137,91,90,15,131,13,201,95,96,53,194,233,7,225,140,36,103,30,69,142,8,99,37,240,21,10,23,190,6,148,247,120,234,75,0,26,197,62,94,252,219,
    203,117,35,11,32,57,177,33,88,237,149,56,87,174,20,125,136,171,168,68,175,74,165,71,134,139,48,27,166,77,146,158,231,83,111,229,122,60,211,133,230,
    220,105,92,41,55,46,245,40,244,102,143,54,65,25,63,161,1,216,80,73,209,76,132,187,208,89,18,169,200,196,135,130,116,188,159,86,164,100,109,198,173,
    186,3,64,52,217,226,250,124,123,5,202,38,147,118,126,255,82,85,212,207,206,59,227,47,16,58,17,182,189,28,42,223,183,170,213,119,248,152,2,44,154,163,
    70,221,153,101,155,167,43,172,9,129,22,39,253,19,98,108,110,79,113,224,232,178,185,112,104,218,246,97,228,251,34,242,193,238,210,144,12,191,179,162,
    241,81,51,145,235,249,14,239,107,49,192,214,31,181,199,106,157,184,84,204,176,115,121,50,45,127,4,150,254,138,236,205,93,222,114,67,29,24,72,243,141,
    128,195,78,66,215,61,156,180};
static int perm(long i) { return PERMUTATION[i & 255]; }
static R whole(const R &x) { R r; mpfr_floor(r.v, x.v); return r; }
static long cell(const R &x) {                                        // a whole number, mod 256
    R r, m(256);
    mpfr_fmod(r.v, x.v, m.v, MPFR_RNDN);
    return ((long)r.d() + 256) % 256;
}
static R perlin(const R &x, const R &y) {
    R fx = whole(x), fy = whole(y), u = x - fx, v = y - fy, one_(1);
    long i = cell(fx), j = cell(fy);
    auto ease = [](const R &t) { return R(6) * t * t * t * t * t - R(15) * t * t * t * t + R(10) * t * t * t; };
    auto slope = [](int hash, const R &a, const R &b) { return (hash & 1 ? -a : a) + (hash & 2 ? -b : b); };
    R n = (one_ - ease(u)) * (one_ - ease(v)) * slope(perm(perm(i) + j), u, v);
    n += ease(u) * (one_ - ease(v)) * slope(perm(perm(i + 1) + j), u - one_, v);
    n += (one_ - ease(u)) * ease(v) * slope(perm(perm(i) + j + 1), u, v - one_);
    n += ease(u) * ease(v) * slope(perm(perm(i + 1) + j + 1), u - one_, v - one_);
    return n;
}
static R fbm(const R &x, const R &y) {
    R sum(0), weights(0);
    for (int i = 0; i < 4; i++) {
        R size((double)(1 << i));
        sum += perlin(x * size, y * size) / size;
        weights += R(1) / size;
    }
    return sum / weights;
}
struct Pcg {                                                          // O'Neill's PCG-XSH-RR 64/32 (2014)
    uint64_t state = 0, inc;
    Pcg(uint64_t seed, uint64_t stream) : inc(stream << 1 | 1) { next(); state += seed; next(); }
    uint32_t next() {
        uint64_t old = state;
        state = old * 6364136223846793005ull + inc;
        uint32_t x = (uint32_t)(((old >> 18) ^ old) >> 27), r = old >> 59;
        return x >> r | x << (-r & 31);
    }
    R offset() { return R((double)next()) / R(16777216); }            // in [0, 256)
};
constexpr uint64_t STREAM = 0x626164616cull;                          // "badal"

static void soorat() {
    Arg place{'u', -256, 512, {1, 255, 0.5, 256, -1, 0.0625, 100.25}};             // a map's places are not next to nothing
    add("_badal_noise_td", {place, place}, [](const double *a) {
        Precision more(2500);
        R n = fbm(R(a[0]), R(a[1]));
        // Next to a lattice point the octaves cancel but for their cubes. This one is private, and what the public ones make of it, an
        // f32 at a place with a random offset, is judged below.
        if (!mpfr_zero_p(n.v) && abs(n) < R("1e-30")) return Answer::fail(-999);
        return one(n);
    }, 4);
    Arg origin{'u', -1e5, 1e5, {0, -500, 1e7, 3e30}};
    Arg spacing{'l', 1, 1e5, {100, 1000, 0}};
    Arg length{'l', 10, 1e6, {1000, 5000, 0, -1, 1e-20, INFINITY}};
    Arg seed{'i', 0, 1e15, {0, 1, 42}};
    add("badal_cloud_coverage_map_from_noise", {origin, origin, spacing, {'u', -0.1, 1.1, {0, 1, 0.5, NaN, 1e-7}}, length, seed}, [](const double *a) {
        Precision more(1200);
        Pcg g((uint64_t)a[5], STREAM);
        R ox = g.offset(), oy = g.offset(), l = f32(a[4]), h = f32(a[2]);
        Answer out;
        if (std::isnan(a[3])) {
            for (int i = 0; i < 5; i++) out.f32(nan_());
            return out;
        }
        R c = clamp(f32(a[3]), R(0), R(1)), strength = R(2) * min(c, R(1) - c);
        for (int i = 0; i < 5; i++) {
            if (!(l > R(0)) || !l.finite() || !(strength > R(0))) { out.f32(c); continue; }
            R x = (f32(a[0]) + R(i % 3) * h) / l + ox, y = (f32(a[1]) + R(i / 3) * h) / l + oy;
            out.f32(clamp(c + strength * fbm(x, y), R(0), R(1)));
        }
        return out;
    }, 4);
    Arg wind{'u', -40, 40, {0, 10, 5}};
    add("badal_wind_vector_field_add_turbulence", {origin, origin, spacing, wind, wind, wind, {'u', 0, 1, {0.3, 0, -1, 0.1}}, length, seed}, [](const double *a) {
        Precision more(1200);
        Pcg g((uint64_t)a[8], STREAM);
        R o[4], l = f32(a[7]), h = f32(a[2]), u = f32(a[3]), v = f32(a[4]), w = f32(a[5]), k = f32(a[6]);
        for (R &x : o) x = g.offset();
        if (!(l > R(0)) || !l.finite() || !(k > R(0))) return Answer().f32(u).f32(v).f32(u).f32(v).f32(sqrt(u * u + v * v));
        R scale = k * sqrt(u * u + v * v), most(0);
        Answer out;
        for (int i = 0; i < 4; i++) {                                 // two points along x, on two levels
            R x = (f32(a[0]) + R(i % 2) * h) / l + R(i / 2) * R("37.31"), y = f32(a[1]) / l + R(i / 2) * R("37.31");
            R nu = u + scale * fbm(x + o[0], y + o[1]), nv = v + scale * fbm(x + o[2], y + o[3]);
            float fu = mpfr_get_flt(nu.v, MPFR_RNDN), fv = mpfr_get_flt(nv.v, MPFR_RNDN);
            most = max(most, sqrt(R((double)fu) * R((double)fu) + R((double)fv) * R((double)fv) + w * w));
            if (i % 3 == 0) out.f32(nu).f32(nv);
        }
        return out.f32(most);
    }, 4);
    add("badal_wind_vector_field_uniform_surface", {wind, wind}, [](const double *a) {
        return Answer().f32(sqrt(f32(a[0]) * f32(a[0]) + f32(a[1]) * f32(a[1])));
    });
    add("badal_atmospheric_section_isa", {{'u', 0, 90000, {11000, 20000, 0, 50000}}, {'i', 1, 40, {}}}, [](const double *a) {
        long n = a[1];
        R top = n > 1 ? f32(a[0]) : R(0), next = n > 1 ? f32(a[0]) / R((double)(n - 1)) : R(0);
        return Answer().f32(isa_t(next)).f32(isa_p(next)).f32(isa_t(top)).f32(isa_p(top));
    });
    add("badal_cloud_field_single_layer", {{'u', 0, 12000, {3000}}, {'u', -100, 5000, {1000, NaN}}, {'u', -0.1, 1.1, {0.5, 0, 1}}}, [](const double *a) {
        R c = clamp(f32(a[2]), R(0), R(1));
        return Answer().f32(f32(a[0]) + (a[1] > 0 ? f32(a[1]) : R(0))).f32(c).f32(R(5) * c);
    });
}

// ── heat ────────────────────────────────────────────────────────────────────────────────────────────────────────────
static R saturation(double kelvin) { return es(R(kelvin) - K().kelvin); }
static R rain_of(double u) { return u > 0 ? R(u) : R(0); }              // a NaN rate is none
static R wind_or_calm(double u) { return u < 0 ? R(0) : R(u); }        // a NaN is no calm

// The code that the state of a row's first arguments is refused with, or 0.
static long refused(double t, double p, double rh) {
    return !(t > 0) ? 1 : !(p >= 0) ? 2 : !(rh >= 0 && rh <= 100) ? 3 : 0;
}

static void thermal() {
    Arg kelvin{'u', 230, 330, {298.15, 273.15, 288.15}};
    Arg pressure{'u', 30000, 108000, {101325, 81800, 0}};
    Arg humidity{'u', 0, 100, {50, 100, 0}};
    Arg wind{'u', 0, 25, {0, 2, 5, -1, NaN}};
    add("badal_surface_energy_balance", {{'u', -200, 900, {500, 0, INF, -INF}}, {'u', -0.1, 1.1, {0.1, 0, 1}}, {'u', -1.5, 6, {0.5, 1, -1, 0, -0.5, NaN, INFINITY}}}, [](const double *a) {
        R g = clamp(R(a[1]), R(0), R(1)), rest = R(a[0]) * (R(1) - g), b = a[2] > -1 ? R(a[2]) : R(0);
        bool dry = std::isinf(a[2]) && a[2] > 0;                      // H/LE is infinite where LE is 0, and H is all of the rest
        R le = dry ? R(0) * rest : rest / (R(1) + b), h = dry ? rest : b * le;
        R ground = R(a[0]) * g;
        return Answer().f(ground).f(h).f(le).f((ground + h + le).nan() ? nan_() : R(0));      // ∞ - ∞ leaves a NaN, too
    });
    add("badal_penman_monteith_et0", {kelvin, pressure, humidity, {'u', -5, 35, {15, 0}}, {'u', -3, 5, {0}}, wind}, [](const double *a) {
        if (long code = refused(a[0], a[1], a[2])) return Answer::fail(code);
        if (std::isnan(a[3]) || std::isnan(a[4]) || std::isnan(a[5])) return one(nan_());
        R t = R(a[0]) - K().kelvin, e = es(t) / R(1000), u = wind_or_calm(a[5]);
        if (mpfr_zero_p(e.v)) return one(R(0));                                                  // no vapour, whatever the pressure
        R slope = e * R("17.67") * R("243.5") / ((t + R("243.5")) * (t + R("243.5"))), gamma = R("0.665e-3") * R(a[1]) / R(1000);
        // 0.408 Δ (Rn - G) + γ 900/(T + 273) u (es - ea), whose terms may cancel to nothing: without es, and times 1e7 x² z for
        // x = 100 (t + b) and z = 100 (t + 273), they are products of f64s and whole numbers, which enough bits hold exactly.
        Precision exact(std::max<mpfr_prec_t>(BITS, 3000));
        R x = R(100) * R(a[0]) - R(2965), z = R(100) * R(a[0]) - R(15);
        R top = R(408L * 4302645 * 100000) * (R(a[3]) - R(a[4])) * z + R(5985) * R(a[1]) * u * (R(100) - R(a[2])) * x * x;
        return one(max(e * top / (R(10000000) * x * x * z) / (slope + gamma * (R(1) + R("0.34") * u)), R(0)));
    });
    add("badal_open_water_evaporation", {kelvin, pressure, humidity, wind}, [](const double *a) {
        if (long code = refused(a[0], a[1], a[2])) return Answer::fail(code);
        R e = saturation(a[0]) / R(1000);
        return one(R("2.6") * (R(1) + R("0.54") * wind_or_calm(a[3])) * e * (R(100) - R(a[2])) / R(100));
    });
    add("badal_sensible_heat_flux", {kelvin, kelvin, wind, {'u', 0.3, 1.5, {1.225, 0}}}, [](const double *a) {
        return one(R(a[3]) * R(1005) * R("0.003") * wind_or_calm(a[2]) * (R(a[0]) - R(a[1])));
    });
    add("badal_latent_heat_flux", {kelvin, pressure, humidity, kelvin, wind, {'u', -0.1, 1.1, {1, 0, 0.5}}}, [](const double *a) {
        if (long code = refused(a[0], a[1], a[2])) return Answer::fail(code);
        if (std::isnan(a[3]) || std::isnan(a[4]) || std::isnan(a[5])) return one(nan_());
        if (a[1] <= 0) return one(R(0));
        // the quotient first: it is exactly 1 at 100 %, so that air and surface at one temperature lack exactly nothing
        R lack = max(saturation(a[3]) - saturation(a[0]) * (R(a[2]) / R(100)), R(0)), rho = R(a[1]) / (K().r * R(a[0]));
        return one(rho * R(2450000) * R("0.003") * wind_or_calm(a[4]) * R("0.622") * lack / R(a[1]) * clamp(R(a[5]), R(0), R(1)));
    });
    add("badal_ground_heat_flux", {kelvin, kelvin, {'u', 0.01, 5, {0.5, 0, -1, NaN, 1e-31}}, {'l', 0.02, 2200, {1.7, 0, -1}}}, [](const double *a) {
        if (!std::isfinite(a[0]) || !std::isfinite(a[1])) return Answer::fail(1);
        if (!(a[2] > 0) || !std::isfinite(a[2])) return Answer::fail(6);
        if (!(a[3] >= 0) || a[2] < 1e-30) return Answer::fail(5);         // ushma's
        return one(R(a[3]) * (R(a[0]) - R(a[1])) / R(a[2]));
    });
    add("badal_radiative_cooling", {{'u', 180, 340, {300, 0, -1}}, {'u', 180, 340, {250, 300, 0, NaN}}, {'u', -0.05, 1.05, {0.95, 1, 0}}}, [](const double *a) {
        if (!(a[2] >= 0 && a[2] <= 1) || !(a[0] >= 0) || !(a[1] >= 0)) return Answer::fail(5);
        R s(a[0]), k(a[1]);
        return one(R(a[2]) * K().sigma * (s * s * s * s - k * k * k * k));
    });
    add("badal_air_thermal_diffusivity", {{'u', 0.01, 1.5, {1.225, 0, -1}}}, [](const double *a) {
        return one(a[0] <= 0 ? R(0) : R("0.026") / (R(a[0]) * R(1005)));
    });
    add("badal_atmospheric_htc", {{'u', -1, 12, {0, 5, 10}}, {'u', 0, 10, {0, 1}}}, [](const double *a) {
        return one(a[0] <= 0 || a[1] <= 0 ? R(5) : R("5.7") + R("3.8") * R(a[0]));
    });
}

// ── grids of pravash's ──────────────────────────────────────────────────────────────────────────────────────────────
static void coupling() {
    Arg wind{'u', -50, 50, {0, 10}};
    Arg pascal{'u', 95000, 105000, {101325}};
    add("badal_grid_config", {{'u', 200, 330, {288.15}}, {'u', 1000, 108000, {101325, 100000, 0}}}, [](const double *a) {
        if (long code = refused(a[0], a[1], 50)) return Answer::fail(code);
        R theta = a[1] > 0 ? R(a[0]) * pow(R(100000) / R(a[1]), K().r / K().cp) : R(a[0]);
        return one(K().g / theta);
    });
    add("badal_apply_coriolis", {{'u', -1.5707, 1.5707, {0, 0.7853981633974483}}, {'l', 0.1, 1e5, {3600, 0, -60}}, wind, wind}, [](const double *a) {
        if (!std::isfinite(a[0]) || !std::isfinite(a[1])) return Answer::fail(6);
        Precision turns(std::max<mpfr_prec_t>(BITS, 3000));           // up to 1,024 of them are whole turns
        R w = R(2) * K().omega * sin(R(a[0])) * R(a[1]), u(a[2]), v(a[3]);
        return Answer().f(u * cos(w) + v * sin(w)).f(v * cos(w) - u * sin(w));
    });
    add("badal_apply_pressure_gradient", {pascal, pascal, pascal, pascal, {'u', 0.3, 1.5, {1.225, 0, -1, NaN}}, {'l', 1, 1e4, {1000}}, {'u', 0, 600, {1, 0}}, wind, wind}, [](const double *a) {
        if (!(a[4] > 0)) return Answer::fail(6);
        Precision exact(std::max<mpfr_prec_t>(BITS, 3000));           // one quotient of a sum without error, which may be 0
        R two = R(2) * R(a[4]) * R(a[5]), dt(a[6]);
        (void)(dt / two);                                             // a step: where it is past the limit's sizes, so is the row
        return Answer().f((two * R(a[7]) - (R(a[1]) - R(a[0])) * dt) / two).f((two * R(a[8]) - (R(a[3]) - R(a[2])) * dt) / two);
    });
    Arg rate{'u', -5, 120, {0, 10, 5, NaN}}, hours{'u', 0, 48, {1, 2, 0, -1, NaN}};
    add("badal_flood_from_rainfall", {rate, hours}, [](const double *a) {
        if (!(a[1] >= 0)) return Answer::fail(6);
        return one(rain_of(a[0]) * R(a[1]) / R(1000));
    });
    add("badal_add_rainfall", {rate, hours, {'u', -1, 3, {0, 0.5}}, {'u', -1, 3, {0, 0.5}}}, [](const double *a) {
        if (!(a[1] >= 0)) return Answer::fail(6);
        return one(max(R(a[2]), R(a[3])) + rain_of(a[0]) * R(a[1]) / R(1000));
    });
}

void register_grid() {
    soorat();
    thermal();
    coupling();
}

// Ground under pravash's shallow water. Registered last, so that the rows that the others draw stay what they were.
void register_flood() {
    // The new height of the ground, the level and the old height, and Manning's n: the new level, and what pravash is told.
    auto laid = [](const double *a) {
        if (!(a[3] >= 0) || std::isinf(a[3]) || !std::isfinite(a[0])) return Answer::fail(6);
        Precision exact(std::max<mpfr_prec_t>(BITS, 3000));           // a sum of three f64s without error, which may be 0
        bool dry = a[1] <= a[2];                                      // at its ground or below, both at one infinity among them
        R depth = dry ? R(0) : R(a[1]) - R(a[2]);
        return Answer().f(R(a[0]) + depth).f(R(a[0])).f(R(a[3])).f(K().g).n(1);
    };
    Arg height{'u', -10, 3000, {0, 0.5, 100}};
    add("badal_flood_ground", {height, {'u', -10, 3000, {0, 0.06, 100.1, INF, -INF}}, {'u', -10, 3000, {0, 100, INF, -INF}},
        {'u', 0, 0.2, {0.03, 0, -1, NaN, INF}}}, laid);
    // A little water on the ground, and levels whose exact sum is half way between two f64s, or next to it, or 0.
    add_drawn("badal_flood_ground_half_way", [](std::mt19937_64 &rng, double *a) {
        auto unit = [&] { return std::generate_canonical<double, 53>(rng); };
        auto sign = [&] { return rng() % 2 ? 1.0 : -1.0; };
        int small = -(int)(rng() % 60);
        a[3] = 0.03;
        a[2] = sign() * std::ldexp(1 + unit(), (int)(rng() % 12) + (rng() % 3 ? small : 0));
        a[1] = a[2] + std::ldexp(1 + unit(), -(int)(rng() % 20));
        a[0] = sign() * std::ldexp(1 + unit(), (int)(rng() % 13));
        if (rng() % 2) return;
        double x = std::ldexp(1 + unit(), (int)(rng() % 12)), half = (std::nextafter(x, INFINITY) - x) / 2;
        a[0] = sign() * x, a[1] = half, a[2] = rng() % 3 ? sign() * std::ldexp(half, -(int)(1 + rng() % 200)) : 0;
        if (rng() % 4 == 0) a[1] = std::fabs(a[0]) + (rng() % 2 ? half * 2 : 0), a[0] = -std::fabs(a[0]);
        if (rng() % 4 == 0) std::swap(a[0], a[1]);
    }, laid);
}

// ── the ground under the weather ────────────────────────────────────────────────────────────────────────────────────
// The weather on the end of ushma's grid, one step of Newton's method for the surface's balance Q(T) = 0: h = -Q'(T0), and T0 + Q(T0)/h, as one
// quotient, whose sum may cancel to nothing. The arguments: the air's temperature, the film, the light, the albedo, the emissivity, the long-wave
// radiation, the evaporation and the surface's temperature.
static Answer ground_weather(const double *a) {
    auto some = [](double x) { return std::isfinite(x) && x > 0; };
    auto share = [](double x) { return x >= 0 && x <= 1; };
    if (!some(a[0]) || !some(a[7])) return Answer::fail(1);
    if (!(a[1] >= 0) || std::isinf(a[1]) || !(a[5] >= 0) || std::isinf(a[5]) || !share(a[3]) || !share(a[4])) return Answer::fail(6);
    if (!std::isfinite(a[2]) || !std::isfinite(a[6])) return Answer::fail(6);
    Precision exact(std::max<mpfr_prec_t>(BITS, 3000));
    R t(a[7]), black = R(a[4]) * K().sigma, film(a[1]);
    R h = film + R(4) * black * t * t * t;
    if (h == R(0)) return Answer::fail(5);
    R balance = max(R(a[2]), R(0)) * (R(1) - R(a[3])) + R(a[4]) * R(a[5]) - black * t * t * t * t - film * (t - R(a[0])) - R(a[6]);
    return Answer().f(h).f((t * h + balance) / h);
}

void register_ground() {
    Arg kelvin{'u', 230, 340, {298.15, 273.15, 288.15, 300}};
    add("badal_ground_weather", {{'u', 230, 330, {298.15, 273.15, 288.15, 300}}, {'u', -0.5, 80, {0, 2.8, 5.7, 10, NaN, INF}}, {'u', -5, 1200, {0, 1000, -INF}},
        {'u', -0.02, 1.02, {0.1, 0, 1, 0.35}}, {'u', -0.02, 1.02, {0.95, 0, 1}}, {'u', -5, 500, {0, 300, 400}}, {'u', -100, 900, {0, 3000, 1e4, INF}},
        kelvin}, ground_weather);
    // An evaporation that takes all of the rest but 2^-53 to 2^-265 of it: the f64 above what the surface and the air give, and then the others, each an
    // f64 of its own size that makes good what is still left, until one of them is left out.
    add_drawn("badal_ground_weather_spent", [](std::mt19937_64 &g, double *a) {
        auto unit = [&] { return std::generate_canonical<double, 53>(g); };
        auto down = [](const R &x) { return mpfr_get_d(x.v, MPFR_RNDD); };
        auto up = [](const R &x) { return mpfr_get_d(x.v, MPFR_RNDU); };
        Precision more(3000);
        int depth = g() % 6;
        bool level = g() % 8 == 0;                                    // exactly nothing is left, for which no σ may be in it
        double e = level || (depth < 4 && g() % 4 == 0) ? 0 : g() % 3 ? 0.5 + 0.5 * unit() : 1, t = 230 + 100 * unit(), air = 230 + 100 * unit();
        double film = depth > 3 && !level ? 0 : 1 + 40 * unit(), light = 0, albedo = 0, sky = 0;
        if (level) film = 1 + g() % 99, air = 200 + g() % 100;
        R rest = R(3) * R(e) * K().sigma * R(t) * R(t) * R(t) * R(t) + R(film) * R(air);
        double latent = up(rest);
        rest = R(latent) - rest;
        if (!level && depth > 0) light = up(rest), rest = R(light) - rest;                                                // too much, by this
        if (!level && depth > 1) albedo = up(rest / R(light)), rest = R(light) * R(albedo) - rest;                        // too little again
        if (!level && depth > 2 && e > 0) sky = down(rest / R(e)), rest = rest - R(e) * R(sky);
        if (!level && depth > 3 && e > 0) film = down(rest / R(air));
        if (g() % 16 == 0) latent = std::nextafter(latent, INFINITY);
        if (light == 0 && g() % 2) light = -1.0 - (double)(g() % 9), albedo = 0.35;                             // below 0, and so none
        double off = 1 + std::ldexp(g() % 2 ? 1 : -1, -(int)(1 + g() % 52));                       // the last of them a part of itself off
        if (!level && g() % 2) (depth == 1 ? light : depth == 2 ? albedo : depth == 3 ? sky : film) *= off;
        double all[8] = {air, film, light, albedo, e, sky, latent, t};
        std::memcpy(a, all, sizeof all);
    }, ground_weather, 10);                                           // σ to 2,560 bits takes milliseconds
}
