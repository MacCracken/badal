// truth_air.cpp — the exact values of the atmosphere, pressure, moisture, wind, cloud and precipitation modules.
#include "air.hpp"
using namespace air;

static void atmosphere() {
    Arg altitude{'u', -6000, 95000, {0, 11000, 20000, 32000, 47000, 51000, 71000, 84852, -5000, 5e5, INF, NaN}};
    Arg pressure{'l', 0.05, 200000, {101325, 100000, 50000, 22632, 5474.889, 868.0187, 0, -1, 1e-3, INF, NaN}};
    Arg kelvin{'u', 150, 340, {288.15, 273.15, 0, -5, 216.65, INF, NaN}};
    add("badal_standard_temperature", {altitude}, [](const double *a) { return one(isa_t(R(a[0]))); });
    add("badal_standard_pressure", {altitude}, [](const double *a) { return one(isa_p(R(a[0]))); });
    add("badal_standard_density", {altitude}, [](const double *a) { return one(isa_rho(R(a[0]))); });
    add("badal_geopotential_altitude", {{'u', -1e4, 1e5, {0, 86000, -6356766, -7e6, 1e-8, 6356766, INF, NaN}}}, [](const double *a) {
        R r0(6356766), z(a[0]);
        return one(z <= -r0 ? nan_() : a[0] == INF ? r0 : r0 * z / (r0 + z));
    });
    add("badal_geometric_altitude", {{'u', -1e4, 1e5, {0, 84852, 6356766, 7e6, -6356766, 1e-8, -INF, NaN}}}, [](const double *a) {
        R r0(6356766), h(a[0]);
        return one(h >= r0 ? nan_() : a[0] == -INF ? -r0 : r0 * h / (r0 - h));
    });
    add("badal_air_density", {pressure, kelvin}, [](const double *a) { return one(a[1] <= 0 ? R(0) : R(a[0]) / (K().r * R(a[1]))); });
    add("badal_virtual_temperature", {kelvin, {'u', 0, 0.04, {0, 1, INF, NaN}}}, [](const double *a) { return one(R(a[0]) * (R(1) + R("0.608") * R(a[1]))); });
    add("badal_potential_temperature", {kelvin, pressure}, [](const double *a) {
        return one(a[1] < 0 ? R(0) : theta(R(a[0]), R(a[1])));                              // none for a negative pressure: 1.x's 0
    });
    add("badal_pressure_altitude", {pressure}, [](const double *a) { return one(isa_h(R(a[0]))); });
    add("badal_density_altitude", {pressure, kelvin}, [](const double *a) {
        if (a[0] > 0 && std::isfinite(a[0]) && R(a[0]) * R(5763) == R(a[1]) * R(2026500)) return one(R(0));       // P/T is 101325/288.15, at 0 m
        if (a[1] == 0 && a[0] > 0) return one(-R(INF));                                      // the density grows without end
        return one(a[1] <= 0 ? nan_() : isa_h_of_density(R(a[0]) / (K().r * R(a[1]))));
    });
    add("badal_atmospheric_state_new", {{'u', -10, 340, {0, INF, NaN}}, {'u', -10, 110000, {0, INF, NaN}}, {'u', -5, 105, {0, 100, INF, NaN}},
        {'u', -5000, 90000, {0, INF, NaN}}},
        [](const double *a) {
            if (!(a[0] > 0) || !std::isfinite(a[0])) return Answer::fail(1);
            if (!(a[1] >= 0) || !std::isfinite(a[1])) return Answer::fail(2);
            if (!(a[2] >= 0 && a[2] <= 100)) return Answer::fail(3);
            if (!std::isfinite(a[3])) return Answer::fail(4);
            return Answer().f(R(a[1]) / (K().r * R(a[0]))).f(R(a[0]) - K().kelvin);
        });
}

static void pressure() {
    Arg pa{'u', 30000, 108000, {101325, 100000, 0, -1, INF, NaN}};
    Arg kelvin{'u', 200, 330, {288.15, 0, -5, 1e-3, INF, NaN}};
    Arg f{'u', -1.5e-4, 1.5e-4, {0, 1e-4, -1e-4, 1e-16, TINY, INF, NaN}};
    Arg density{'u', 0.01, 1.5, {1.225, 0, -1, 1e-16, 1, INF, NaN}};
    Arg slope{'u', -0.02, 0.02, {0, 0.001, -0.001, INF, NaN}};
    add("badal_barometric_pressure", {{'u', -500, 30000, {0, 1000, INF, NaN}}, pa, kelvin}, [](const double *a) {
        return one(a[2] <= 0 ? R(0) : grown(R(a[1]), -K().g * R(a[0]) / (K().r * R(a[2]))));
    });
    add("badal_pressure_gradient_force", {slope, density}, [](const double *a) { return one(std::fabs(a[1]) < TINY ? R(0) : -R(a[0]) / R(a[1])); });
    add("badal_geostrophic_wind_speed", {slope, density, f}, [](const double *a) {
        R d = R(a[1]) * abs(R(a[2]));
        return one(d < R(TINY) ? R(0) : abs(R(a[0])) / d);
    });
    add("badal_geostrophic_wind", {slope, slope, density, f}, [](const double *a) {
        R d = R(a[2]) * R(a[3]);
        if (abs(d) < R(TINY) || a[2] <= 0) return Answer().f(R(0)).f(R(0));
        return Answer().f(-R(a[1]) / d).f(R(a[0]) / d);
    });
    add("badal_sea_level_correction", {pa, {'u', -400, 6000, {0, 1000, INF, NaN}}, kelvin}, [](const double *a) {
        R t = R(4000) * R(a[2]) + R(13) * R(a[1]);                                          // 4000 times the mean, T + 0.0065 h/2: exact
        return one(t <= R(0) ? nan_() : grown(R(a[0]), K().g * R(a[1]) * R(4000) / (K().r * t)));
    });
    add("badal_altimeter_setting", {pa, {'u', -400, 6000, {0, 1000, INF, NaN}}, kelvin}, [](const double *a) {
        return one(isa_p(isa_h(R(a[0])) - R(a[1])));
    });
}

static R heat_index(const R &c, const R &rh) {
    R t = c * R("1.8") + R(32);
    if (t <= R(40)) return c;
    R simple = (t + R(61) + (t - R(68)) * R("1.2") + rh * R("0.094")) / R(2);
    if (R(1980) * c + R(47) * rh < R(55100)) return (simple - R(32)) / R("1.8");            // simple < 80, in whole numbers: exact at 80
    R hi = R("-42.379") + R("2.04901523") * t + R("10.14333127") * rh - R("0.22475541") * t * rh - R("0.00683783") * t * t
         - R("0.05481717") * rh * rh + R("0.00122874") * t * t * rh + R("0.00085282") * t * rh * rh - R("0.00000199") * t * t * rh * rh;
    if (rh < R(13) && t >= R(80) && t <= R(112)) hi -= (R(13) - rh) / R(4) * sqrt((R(17) - abs(t - R(95))) / R(17));
    else if (rh > R(85) && t >= R(80) && t <= R(87)) hi += (rh - R(85)) / R(10) * ((R(87) - t) / R(5));
    return (hi - R(32)) / R("1.8");
}

// vapour/d, for a denominator that falls to 0 as the vapour grows: infinite there, and none past it.
static R share(const R &vapour, const R &d) {
    if (d > R(0)) return vapour / d;
    return d == R(0) && vapour > R(0) ? R(INF) : nan_();
}

static void moisture() {
    Arg celsius{'u', -90, 60, {0, 100, -243.5, -243.4, -250, 20, 25, -40, 1e5, NaN}};
    Arg rh{'u', 0, 100, {100, 50, 0, -1, 101, 1e-6, NaN}};
    Arg vapour{'l', 0.01, 20000, {0, 611.2, 101325, 37800, INF, NaN}};
    Arg total{'u', 1000, 110000, {101325, 0, 611.2, 100000, INF, NaN}};
    add("badal_saturation_vapor_pressure", {celsius}, [](const double *a) { return one(es(R(a[0]))); });
    add("badal_dew_point", {celsius, rh}, [](const double *a) {
        if (!(a[1] > 0 && a[1] <= 100) || R(a[0]) < -K().b) return Answer().n(0);            // es is 0 below its pole: no vapour
        if (R(a[0]) == -K().b) return Answer().n(1).f(R(a[0]));                             // the limit, for any humidity
        R x = K().a * R(a[0]) / (K().b + R(a[0])) + ln(R(a[1]) / R(100));
        return Answer().n(1).f(K().b * x / (K().a - x));
    });
    add("badal_mixing_ratio", {vapour, total}, [](const double *a) { return one(share(K().eps * R(a[0]), R(a[1]) - R(a[0]))); });
    add("badal_relative_humidity", {vapour, vapour}, [](const double *a) {
        return one(a[1] <= 0 ? R(0) : clamp(R(a[0]) / R(a[1]) * R(100), R(0), R(100)));
    });
    add("badal_specific_humidity", {vapour, total}, [](const double *a) {
        return one(share(R(311) * R(a[0]), R(500) * R(a[1]) - R(189) * R(a[0])));             // 500 times both: 1 - 0.622 = 189/500
    });
    add("badal_heat_index", {{'u', -10, 50, {40, 30, 4.4, 26.7, 44.4, 5, 35, -INF, NaN}}, {'u', 0, 100, {0, 13, 85, 100, 5, 40, 90, NaN}}},
        [](const double *a) { return one(heat_index(R(a[0]), R(a[1]))); });
    add("badal_wet_bulb_temperature", {{'u', -20, 50, {20, 0, -20, INF, NaN}}, {'u', 0, 100, {50, 0, 5, 99, -1, -5, 1.676331, NaN}}}, [](const double *a) {
        R t(a[0]), h(a[1]);
        if (h < R(0)) return one(nan_());
        return one(t * atan(R("0.151977") * sqrt(h + R("8.313659"))) + atan(t + h) - atan(h - R("1.676331"))
                   + R("0.00391838") * h * sqrt(h) * atan(R("0.023101") * h) - R("4.686035"));
    });
}

// The two gases of moist air (Dalton's law): dry air with the pressure that the vapour leaves, and the vapour. The library has them in one
// fraction.
static Answer moist_density(const double *a) {
    if (!(a[0] >= 0) || !(a[2] >= 0) || std::isnan(a[1])) return one(nan_());
    if (a[0] == 0 && a[1] > 0) return one(R(INF));                                           // the density grows without end
    R t(a[0]), p(a[1]), e = es(t - K().kelvin) * R(a[2]) / R(100);
    if (p < e || a[0] == 0) return a[1] == 0 && e < R(SMALLEST) && a[0] > 0 ? Answer::outside() : one(nan_());
    return one((p - e) / (K().r * t) + e / (K().rv * t));
}

// Registered last, so that the rows that the others draw stay what they were.
void register_moist_air() {
    Arg kelvin{'u', 150, 340, {273.15, 308.15, 288.15, 29.65, 29.649999999999977, 29.7, 35, 0, -0.0, -5, 1e-3, NaN}};
    Arg pressure{'l', 1, 200000, {101325, 100000, 611.2, 0, -0.0, -1, INF, NaN}};
    Arg percent{'u', 0, 100, {0, 100, 50, 1e-6, -0.0, -1, NaN}};
    add("badal_atmospheric_state_moist_density", {kelvin, pressure, percent}, moist_density);
    // Air that is nearly all vapour: the pressure is within some f64s, or some part, of the vapour's own.
    add_drawn("badal_moist_density_near_vapour", [](std::mt19937_64 &rng, double *a) {
        auto unit = [&] { return std::generate_canonical<double, 53>(rng); };
        a[0] = rng() % 4 ? 180 + 220 * unit() : 30 + 150 * unit();
        a[2] = rng() % 3 ? 100 * unit() : 100;
        double e = (es(R(a[0]) - K().kelvin) * R(a[2]) / R(100)).d();
        int steps = rng() % 4;
        for (double to = rng() % 2 ? INFINITY : 0; steps--;) e = std::nextafter(e, to);
        if (rng() % 4 == 0) e += std::ldexp(rng() % 2 ? e : -e, -(int)(1 + rng() % 52));
        a[1] = e;
    }, moist_density);
}

static void wind() {
    Arg latitude{'u', -1.6, 1.6, {0, 0.7853981633974483, 1.5707963267948966, 1e-9, 1e6, INF, NaN}};
    Arg f{'u', -1.5e-4, 1.5e-4, {0, 1e-4, -1e-4, 1e-16, TINY, INF, NaN}};
    Arg gradient{'u', -5e-5, 5e-5, {0, 1e-5, -1e-5, INF, NaN}};
    Arg component{'u', -60, 60, {0, 10, -10, 1e-17, -0.0, 5, INF, -INF, NaN}};
    add("badal_coriolis_parameter", {latitude}, [](const double *a) { return one(coriolis(R(a[0]))); });
    add("badal_wind_chill", {{'u', -50, 15, {10, 0, -10, -INF, NaN}}, {'u', 0, 120, {4.828032, 4.8, 30, 0, 5, INF, NaN}}}, [](const double *a) {
        if (a[0] > 10 || a[1] <= 4.828032) return one(R(a[0]));
        R t(a[0]), v = pow(R(a[1]), R("0.16"));
        return one(R("13.12") + R("0.6215") * t + (R("0.3965") * t - R("11.37")) * v);
    });
    add("badal_beaufort_scale", {{'u', 0, 40, {0, 0.3, 1.6, 3.4, 5.5, 8.0, 10.8, 13.9, 17.2, 20.8, 24.5, 28.5, 32.7, -1, INF, NaN}}}, [](const double *a) {
        const double least[12] = {0.3, 1.6, 3.4, 5.5, 8.0, 10.8, 13.9, 17.2, 20.8, 24.5, 28.5, 32.7};
        long b = 0;
        for (double x : least) b += a[0] >= x;
        return Answer().n(b);
    });
    add("badal_thermal_wind_shear", {gradient, f}, [](const double *a) {
        return one(std::fabs(a[1]) < TINY ? R(0) : K().g * abs(R(a[0])) / (abs(R(a[1])) * R(280)) * R(1000));
    });
    add("badal_wind_direction", {component, component}, [](const double *a) {
        if (std::fabs(a[0]) < TINY && std::fabs(a[1]) < TINY) return one(R(0));
        R d = atan2(-R(a[0]) + R(0), -R(a[1])) * R(180) / pi();
        if (a[0] == 0 && !std::isnan(a[1])) d = R(a[1] > 0 ? 180 : 360);
        return one(d <= R(0) ? d + R(360) : d);
    });
    add("badal_wind_vector", {{'u', 0, 60, {0, 10, INF, NaN}}, {'u', -30, 400, {0, 90, 180, 270, 360, 45, 30, 1e-9, INF, NaN}}}, [](const double *a) {
        return Answer().f(-R(a[0]) * sin_part(R(a[1]), 360)).f(-R(a[0]) * cos_part(R(a[1]), 360));
    });
    add("badal_thermal_wind", {gradient, gradient, f, {'u', 200, 310, {280, 0, -1, INF, NaN}}}, [](const double *a) {
        if (std::fabs(a[2]) < TINY || a[3] <= 0) return Answer().f(R(0)).f(R(0));
        R k = K().g * R(1000) / (R(a[2]) * R(a[3]));
        return Answer().f(-R(a[1]) * k).f(R(a[0]) * k);
    });
    add("badal_wind_speed", {component, component}, [](const double *a) { return one(sqrt(R(a[0]) * R(a[0]) + R(a[1]) * R(a[1]))); });
    add("badal_log_wind_profile", {{'u', 0, 40, {0, 10, -1, INF, NaN}}, {'u', 0.5, 100, {10, 2, 0.01, INF, NaN}}, {'u', 0.01, 200, {10, 100, 0.03, INF, NaN}},
        {'l', 1e-4, 2, {0.03, 0, -1, 1, INF, NaN}}},
        [](const double *a) {
            if (a[3] <= 0 || a[1] <= a[3] || a[2] <= a[3] || a[0] <= 0) return one(R(0));
            return one(R(a[0]) * ln(R(a[2]) / R(a[3])) / ln(R(a[1]) / R(a[3])));
        });
}

// The crate's order of the cloud types, which its JSON and its records keep.
enum { CUMULUS, STRATUS, CIRRUS, CUMULONIMBUS, STRATOCUMULUS, ALTOSTRATUS, ALTOCUMULUS, NIMBOSTRATUS, CIRROSTRATUS, CIRROCUMULUS };

static R rain_rate(long cloud, const R &cape) {
    R c = max(cape, R(0));
    if (cloud == CUMULONIMBUS) return clamp(R(2) * sqrt(c / R(100)), R(0), R(100));
    if (cloud == NIMBOSTRATUS) return clamp(R(1) + R("0.003") * c, R(0), R(10));
    if (cloud == STRATUS) return R(0.3);                                                  // the f64 nearest 0.3 is the answer's own
    return R(0);
}

static void cloud_and_precipitation() {
    Arg celsius{'u', -40, 45, {0, 20, 25, 30, -15, -5, -243.5, -300, -20, INF, NaN}};
    Arg cloud{'i', 0, 9, {}};
    Arg cape{'u', 0, 6000, {0, -5, 100, 2000, 2500, 250000, 3000, INF, NaN}};
    add("badal_cloud_base_altitude", {celsius, celsius}, [](const double *a) { return one(max(R(a[0]) - R(a[1]), R(0)) * R(125)); });
    add("badal_rain_rate", {cloud, cape}, [](const double *a) { return one(rain_rate(a[0], R(a[1]))); });
    add("badal_precipitation_type", {cloud, {'u', -10, 10, {0, INF, NaN}}, {'u', -5, 6, {0, 1.5, INF, NaN}}, cape}, [](const double *a) {
        long c = a[0];
        if (c != CUMULONIMBUS && c != NIMBOSTRATUS && c != STRATUS) return Answer().n(0);
        R rate = rain_rate(c, R(a[3]));
        if (!(rate > R(0))) return Answer().n(0);                                            // none too where what is compared is a NaN
        if (a[3] > 2000 && c == CUMULONIMBUS) return Answer().n(6);
        if (a[2] <= 0) return Answer().n(3);
        if (a[2] <= 1.5) return Answer().n(4);
        if (std::isnan(a[2]) || std::isnan(a[1])) return Answer().n(0);
        if (a[1] <= 0) return Answer().n(5);
        return Answer().n(rate < R(0.5) ? 1 : 2);
    });
    add("badal_classify_intensity", {{'u', 0, 70, {0, 2.5, 10, 50, -1, NaN, INF}}}, [](const double *a) {
        return Answer().n(!(a[0] > 0) ? 0 : a[0] < 2.5 ? 1 : a[0] < 10 ? 2 : a[0] < 50 ? 3 : 4);
    });
    add("badal_accumulation", {{'u', 0, 70, {0, -1, 10, INF, NaN}}, {'u', 0, 48, {0, -1, 1, INF, NaN}}}, [](const double *a) { return one(a[0] <= 0 || a[1] <= 0 ? R(0) : R(a[0]) * R(a[1])); });
    add("badal_snow_accumulation", {{'u', 0, 70, {0, -1, 10, INF, NaN}}, celsius}, [](const double *a) {
        if (a[0] > 0 && std::isnan(a[1])) return one(nan_());
        return one(a[0] <= 0 ? R(0) : R(a[0]) * R(a[1] < -15 ? 15 : a[1] < -5 ? 12 : 8) / R(10));
    });
    add("badal_freezing_level", {celsius}, [](const double *a) { return one(a[0] <= 0 ? R(0) : R(a[0]) / K().lapse); });
}

void register_air() {
    atmosphere();
    pressure();
    moisture();
    wind();
    cloud_and_precipitation();
}
