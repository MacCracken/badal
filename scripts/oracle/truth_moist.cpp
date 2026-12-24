// truth_moist.cpp — the exact values of moist air's better models: vapour over water and over ice, the frost point, virtual temperature, the
// speed of sound, WMO's sea-level pressure and Romps's condensation level. Each is worked out from its source's own equation, by another way
// than the library's where there is one.
#include "lift.hpp"
using namespace air;

// Murphy & Koop (2005), eq. 7 and 10, as printed.
static R over_ice(const R &t) { return exp(dec("9.550426") - dec("5723.265") / t + dec("3.53068") * ln(t) - dec("0.00728332") * t); }
static R over_water(const R &t) {
    R e = exp(R(-2) * dec("0.0415") * (t - dec("218.8"))), tanh = (R(1) - e) / (R(1) + e);
    return exp(dec("54.842763") - dec("6763.22") / t - dec("4.210") * ln(t) + dec("0.000367") * t
               + tanh * (dec("53.878") - dec("1331.22") / t - dec("9.44523") * ln(t) + dec("0.014025") * t));
}

static Answer frost(const double *a) {
    if (!(a[1] > 0 && a[1] <= 100) || !(a[0] > -150.15 && a[0] < 58.85)) return Answer().n(0);
    R e = over_water(R(a[0]) + K().kelvin) * R(a[1]) / R(100);
    if (e > over_ice(R("273.16")) || e <= over_ice(R(110))) return Answer().n(0);
    return Answer().n(1).f(root([&](const R &t) { return ln(over_ice(t) / e); }, R(110), R("273.16")) - K().kelvin);
}

// Dalton's law: the dry air with the pressure that the vapour leaves, and the vapour. False for what no air has.
static bool density(const double *a, R &rho) {
    if (!(a[0] >= 0) || !(a[1] >= 0 && a[1] <= a[2]) || !(a[2] > 0) || std::isinf(a[2]) || a[0] == 0 || std::isinf(a[0])) return false;
    R t(a[0]), e(a[1]), p(a[2]);
    rho = (p - e) / (K().r * t) + e / (K().rv * t);
    return true;
}
// What the two functions of the density give where it is 0, infinite or none: air at 0 K, at an infinite temperature, or under an infinite
// pressure, of which a finite vapour pressure is no part.
static bool edge(const double *a, R &virtual_t) {
    if (!(a[0] >= 0) || !(a[1] >= 0 && a[1] <= a[2]) || !(a[2] > 0) || std::isinf(a[1])) { virtual_t = nan_(); return true; }
    if (a[0] == 0 || std::isinf(a[0]) || std::isinf(a[2])) { virtual_t = R(a[0]); return true; }
    return false;
}

// Romps (2017), eq. 4 and 15 to 22. The level is where the vapour's pressure, which falls as the air's does, is that of saturation; the
// paper solves it with Lambert's W, and this by bisection of the drop in temperature, from the equations before that.
struct Romps {
    R ra{"287.04"}, rv{461}, cva{719}, cvv{1418}, cvl{4119}, trip{"273.16"}, ptrip{"611.65"}, e0v{"2.3740e6"};
    R full(const R &t) const {
        return ptrip * pow(t / trip, (cvv + rv - cvl) / rv) * exp((e0v - (cvv - cvl) * trip) / rv * (R(1) / trip - R(1) / t));
    }
};
static Answer romps(const double *a) {
    if (!(a[1] > 0 && a[1] <= 100)) return Answer::fail(3);
    if (!(a[0] >= -43.15 && a[0] <= 56.85)) return Answer::fail(1);
    Romps x;
    R t = R(a[0]) + K().kelvin, p(a[2]), pv = R(a[1]) / R(100) * x.full(t);
    if (!(p > pv) || !p.finite()) return Answer::fail(2);
    if (a[1] == 100) return Answer().f(p).f(t).f(R(0));
    R q = x.ra * pv / (x.rv * p - (x.rv - x.ra) * pv);
    R rm = (R(1) - q) * x.ra + q * x.rv, cpm = (R(1) - q) * (x.cva + x.ra) + q * (x.cvv + x.rv);
    R d = root([&](const R &drop) { return ln(pv / x.full(t - drop)) + cpm / rm * ln((t - drop) / t); }, R("1e-40"), t * R(1 - 1e-6));
    return Answer().f(p * pow((t - d) / t, cpm / rm)).f(t - d).f(cpm * d / K().g);
}

void register_moist() {
    Arg celsius{'u', -160, 65, {0, 0.01, 0.010000000000000002, -150.15, -163.15, 58.85, 20, 100, -273.15, -300, INF, NaN}};
    add("badal_vapor_pressure_over_water", {celsius}, [](const double *a) {
        return one(a[0] > -150.15 && a[0] < 58.85 ? over_water(R(a[0]) + K().kelvin) : nan_());
    });
    add("badal_vapor_pressure_over_ice", {{'u', -170, 5, {0, 0.01, 0.010000000000000002, -163.15, -40, 20, INF, NaN}}}, [](const double *a) {
        return one(a[0] > -163.15 && a[0] <= 0.01 ? over_ice(R(a[0]) + K().kelvin) : nan_());
    });
    add("badal_frost_point", {{'u', -155, 25, {0, 0.01, -10, -150.15, 58.85, 1e-3, NaN}}, {'u', 0, 100, {100, 50, 0, -1, 101, 1e-6, 1e-12, NaN}}}, frost);
    Arg kelvin{'u', 150, 340, {273.15, 288.15, 0, -5, 1e-3, INF, NaN}};
    Arg vapour{'l', 0.01, 20000, {0, 611.657, 101325, -1, -0.0, INF, NaN}};
    Arg total{'l', 1000, 110000, {101325, 0, 611.657, 100000, -1, INF, NaN}};
    add("badal_moist_virtual_temperature", {kelvin, vapour, total}, [](const double *a) {
        R rho, t;
        if (edge(a, t)) return one(t);
        return density(a, rho) ? one(R(a[2]) / (K().r * rho)) : one(nan_());
    });
    add("badal_moist_speed_of_sound", {kelvin, vapour, total}, [](const double *a) {
        R rho, t;
        if (edge(a, t)) return one(sqrt(R(7) / R(5) * K().r * t));
        if (!density(a, rho)) return one(nan_());
        R h = R(a[1]) / R(a[2]);
        return one(sqrt((R(7) + h) / (R(5) + h) * R(a[2]) / rho));
    });
    add("badal_moist_sea_level_correction", {{'u', 30000, 108000, {101325, 100000, 0, -1, INF, NaN}}, {'u', -400, 6000, {0, 1000, INF, NaN}},
        {'u', 200, 330, {288.15, 0, -5, 1e-3, INF, NaN}}, {'l', 0.01, 12000, {0, 611.657, 101325, 100000, -1, INF, NaN}}}, [](const double *a) {
        if (!(a[3] >= 0 && a[3] <= a[0])) return one(nan_());
        R mean = R(a[2]) + dec("0.0065") * R(a[1]) / R(2) + R(a[3]) / R(100) * dec("0.12");
        return one(mean <= R(0) ? nan_() : grown(R(a[0]), K().g * R(a[1]) / (K().r * mean)));
    });
    Arg surface{'u', 60000, 106000, {101325, 100000, 0, -1, 500, INF, NaN}};
    add("badal_moist_condensation_level", {{'u', -45, 58, {0, 20, 30, -43.15, 56.85, -273.15, INF, NaN}}, {'u', 0, 100, {100, 50, 0, -1, 101, 1e-6, NaN}}, surface},
        romps);
    add_drawn("badal_moist_level_near_saturation", [](std::mt19937_64 &g, double *a) {
        auto unit = [&] { return std::generate_canonical<double, 53>(g); };
        a[0] = -43 + 98 * unit();
        a[1] = 100 - 100 * std::exp(-36 * unit());
        a[2] = 60000 + 45000 * unit();
        if (g() % 4 == 0) {                                                              // a pressure hardly above the vapour's
            a[2] = (Romps().full(R(a[0]) + K().kelvin) * R(a[1]) / R(100)).d() * (1 + std::exp(-30 * unit()));
        }
    }, romps);
}
