// truth_sun.cpp — the exact values of the radiation, mesoscale, severe and bridge modules.
#include "air.hpp"
using namespace air;

static R rad(const char *degrees) { return R(degrees) * pi() / R(180); }
// Whether there is no place at a latitude, or a declination: |φ| > π/2. Of a NaN there is none to say.
static bool past_pole(double angle) { return !(abs(R(angle)) <= pi() / R(2)); }
// The sunrise's hour angle: arccos(-tan φ tan δ), and which kind of day it is.
static int sunrise(const R &lat, const R &dec, R &omega) {
    R c = -(tan(lat) * tan(dec));
    if (c <= R(-1)) { omega = pi(); return 1; }
    if (c >= R(1)) { omega = R(0); return -1; }
    omega = acos(c);
    return 0;
}
struct Fao { R dr, dec, omega; int kind; };
static Fao fao(const R &lat, long day) {
    R j = R(2) * pi() * R(day) / R(365);
    Fao f{R(1) + R("0.033") * cos(j), R("0.409") * sin(j - R("1.39")), R(0), 0};
    f.kind = sunrise(lat, f.dec, f.omega);
    return f;
}
// Kasten and Young's air mass at |z|, and past π/2 that of the horizon, where cos z is 0.
static R air_mass(const R &z) {
    R degrees = abs(z) * R(180) / pi();
    bool set = degrees > R(90);
    return R(1) / ((set ? R(0) : cos(z)) + R("0.50572") * pow(R("96.07995") - (set ? R(90) : degrees), R("-1.6364")));
}

// The day's integral of τ^m cos z by the double exponential rule (Takahasi and Mori), its step halved until it settles.
static R insolation(const R &lat, long day, const R &tau) {
    Fao f = fao(lat, day);
    if (f.kind < 0 || mpfr_zero_p(tau.v)) return R(0);
    R ss = sin(lat) * sin(f.dec), cc = cos(lat) * cos(f.dec), log = ln(tau);
    auto light = [&](const R &h) {
        R c = clamp(ss + cc * cos(h), R(-1), R(1));
        if (c <= R(0)) return R(0);
        return exp(log * air_mass(acos(c))) * c;
    };
    R half = f.omega / R(2), quarter = pi() / R(2), sum(0), last(0);
    auto node = [&](double t) {                                       // both halves of the pair at ±t
        R u = quarter * (exp(R(t)) - exp(R(-t))) / R(2), e = exp(u), ch = (e + R(1) / e) / R(2);
        R w = quarter * (exp(R(t)) + exp(R(-t))) / R(2) / (ch * ch), x = R(1) / (e * ch);      // the distance to the end, 1 - tanh u
        return w * (light(half * x) + light(half * (R(2) - x)));
    };
    double step = 0.25;
    sum = node(0) / R(2);
    for (double t = step; t < 5; t += step) sum += node(t);
    last = sum * R(step);
    for (int level = 0; level < 9; level++) {
        step /= 2;
        for (double t = step; t < 5; t += 2 * step) sum += node(t);
        R now = sum * R(step);
        double off = (abs(now - last) / now).d();
        last = now;
        if (off < 1e-14) break;                                       // the next halving would square that
        if (level == 8) throw std::runtime_error("truth: an integral did not settle");
    }
    step /= 2;
    for (double t = step; t < 5; t += 2 * step) sum += node(t);
    return R("0.0820") * f.dr * R(1440) / pi() * half * sum * R(step);
}

static void radiation() {
    Arg latitude{'u', -1.5707963267948966, 1.5707963267948966, {0, 0.7853981633974483, 1.5707963267948966, -1.5707963267948966, 1.2, 0.35, 1.1617, 2, -3, NaN}};
    Arg declination{'u', -0.41, 0.41, {0, 0.409, -0.409, 0.1, 2.5}};
    Arg hour{'u', -3.2, 3.2, {0, 1.5707963267948966, 3.141592653589793, 1e-8}};
    Arg day{'i', 1, 366, {}};
    Arg fraction{'u', -0.1, 1.1, {0, 1, 0.5, NaN}};
    Arg kelvin{'u', 180, 340, {288, 0, -5, 255}};
    auto zenith = [](const double *a) {
        Precision more(4000);                                         // cos z tells z = 1e-270 from 0 only past 1800 bits
        R c = sin(R(a[0])) * sin(R(a[1])) + cos(R(a[0])) * cos(R(a[1])) * cos(R(a[2])), hair = pow(R(2), R(-3900));
        bool over = R(1) - c < hair, under = R(1) + c < hair;
        BEYOND = false;                                               // the hair and its neighbours are none of the angle's steps
        return one(over ? R(0) : under ? pi() : acos(c));
    };
    add("badal_solar_zenith_angle", {latitude, declination, hour}, zenith);
    add_drawn("badal_solar_zenith_angle_overhead", [](std::mt19937_64 &g, double *a) {            // the sun all but overhead, or underfoot
        auto unit = [&] { return std::generate_canonical<double, 53>(g); };
        auto small = [&] { return (g() % 4 ? std::exp((g() % 2 ? -80 : -600) * unit()) : 0.0) * (g() % 2 ? 1 : -1); };
        bool past = g() % 4 == 0;                                     // the latitude is past a pole
        double side = g() % 2 ? 1 : -1;
        a[0] = past ? side * (1.6 + 1.5 * unit()) : g() % 5 ? unit() - 0.5 : 0;
        a[1] = (g() % 2 ? 1 : -1) * (past ? side * 3.141592653589793 - a[0] : a[0]) + small();
        a[2] = ((a[1] * a[0] >= 0) == past ? 3.141592653589793 : 0) + small();
    }, zenith);
    add("badal_solar_declination", {day}, [](const double *a) { return one(-rad("23.44") * cos(R(2) * pi() * (R(a[0]) + R(10)) / R(365))); });
    add("badal_hour_angle", {{'u', 0, 24, {12, 0, 6, 18, 24}}}, [](const double *a) { return one((R(a[0]) - R(12)) * rad("15")); });
    add("badal_day_length", {latitude, declination}, [](const double *a) {
        if (past_pole(a[0]) || past_pole(a[1])) return one(nan_());
        R w;
        int kind = sunrise(R(a[0]), R(a[1]), w);
        return one(kind ? R(12 + 12 * kind) : w * R(24) / pi());
    });
    add("badal_sunrise_sunset", {latitude, declination}, [](const double *a) {
        if (past_pole(a[0]) || past_pole(a[1])) return Answer().f(nan_()).f(nan_());
        R w;
        int kind = sunrise(R(a[0]), R(a[1]), w);
        if (kind) return Answer().f(R(6 - 6 * kind)).f(R(18 + 6 * kind));
        return Answer().f(R(12) - w * R(12) / pi()).f(R(12) + w * R(12) / pi());
    });
    add_drawn("badal_sunrise_sunset_grazing", [](std::mt19937_64 &g, double *a) {                  // the longest and the shortest days
        auto unit = [&] { return std::generate_canonical<double, 53>(g); };
        a[1] = 0.05 + 0.36 * unit();
        a[0] = 1.5707963267948966 - a[1] - std::exp(-36 * unit());
        if (g() % 2) a[0] = -a[0];
    }, [](const double *a) {
        R w;
        int kind = sunrise(R(a[0]), R(a[1]), w);
        if (kind) return Answer().f(R(6 - 6 * kind)).f(R(18 + 6 * kind));
        return Answer().f(R(12) - w * R(12) / pi()).f(R(12) + w * R(12) / pi());
    });
    add("badal_clear_sky_irradiance", {{'u', 0, 3.2, {0, 1.5707963267948966, 1}}, {'u', 0, 1, {0.75, 0, 1}}}, [](const double *a) {
        R c = cos(R(a[0]));
        return one(c <= R(0) ? R(0) : R(1361) * R(a[1]) * c);
    });
    add("badal_cloud_attenuated_irradiance", {{'u', 0, 1100, {1000, 0}}, fraction}, [](const double *a) {
        R n = clamp(R(a[1]), R(0), R(1));
        return one(R(a[0]) * (R(1) - R("0.75") * pow(n, R("3.4"))));
    });
    add("badal_longwave_emission", {{'u', 0, 1, {0.95, 1, 0}}, kelvin}, [](const double *a) {
        R t(a[1]);
        return one(a[1] <= 0 ? R(0) : R(a[0]) * K().sigma * t * t * t * t);
    });
    add("badal_atmospheric_longwave", {{'u', 0, 1, {0.75, 0.78, 0}}, kelvin}, [](const double *a) {
        R t(a[1]);
        return one(a[1] <= 0 ? R(0) : R(a[0]) * K().sigma * t * t * t * t);
    });
    Arg flux{'u', 0, 1100, {0, 1000, 400, 350, 1e-3, INFINITY}};
    add("badal_net_radiation", {flux, {'u', 0, 1, {0.3, 0, 1, 0.2}}, flux, flux}, [](const double *a) {
        Precision more(2000);
        return one((R(1) - R(a[1])) * R(a[0]) + R(a[2]) - R(a[3]));
    });
    add("badal_diurnal_temperature_range", {{'u', -50, 900, {500, 0}}, fraction}, [](const double *a) {
        if (a[0] <= 0) return one(R(0));
        return one(R(a[0]) * R(21600) / (R("1.225") * R(1005) * R(1000)) * (R(1) - clamp(R(a[1]), R(0), R(1)) / R(2)));
    });
    add("badal_equilibrium_temperature", {{'u', 0, 3000, {1361, 0, -100, INF}}, {'u', 0, 1.05, {0.3, 1, 0, 2, INF, -INF}}}, [](const double *a) {
        if (std::isnan(a[0]) || std::isnan(a[1])) return one(nan_());
        if (a[0] <= 0 || a[1] >= 1) return one(R(0));                     // no light, below 0 as well, or none taken in
        return one(pow(R(a[0]) * (R(1) - R(a[1])) / (R(4) * K().sigma), R(0.25)));
    });
    add("badal_extraterrestrial_radiation_daily", {latitude, day}, [](const double *a) {
        if (past_pole(a[0])) return one(nan_());
        R lat(a[0]);
        Fao f = fao(lat, a[1]);
        R w = f.kind > 0 ? R(0) : sin(f.omega);
        return one(R(1440) / pi() * R("0.0820") * f.dr * (f.omega * sin(lat) * sin(f.dec) + cos(lat) * cos(f.dec) * w));
    });
    add("badal_air_mass", {{'u', -0.1, 1.7, {0, 1.5707963267948966, 1.5707963267948968, 1, 0.5, 5, -2, NaN}}}, [](const double *a) { return one(air_mass(R(a[0]))); });
    add("badal_clear_sky_insolation_daily", {latitude, day, {'u', 0, 1, {0, 1, 0.7, 0.8, 0.75, 1.5, -1, 1e-6}}}, [](const double *a) {
        if (std::isnan(a[0]) || std::isnan(a[2])) return one(nan_());                             // the integral of a NaN never settles
        if (past_pole(a[0])) return one(nan_());
        R lat(a[0]);
        if (a[2] >= 1) {
            Fao f = fao(lat, a[1]);
            R w = f.kind > 0 ? R(0) : sin(f.omega);
            return one(R(1440) / pi() * R("0.0820") * f.dr * (f.omega * sin(lat) * sin(f.dec) + cos(lat) * cos(f.dec) * w));
        }
        Precision less(200);
        return one(insolation(R(a[0]), a[1], max(R(a[2]), R(0))));
    }, 20);
}

static void mesoscale() {
    Arg kelvin{'u', 260, 320, {300, 290, 0, -300}};
    Arg depth{'u', 0, 2000, {1000, 0, -1}};
    Arg fraction{'u', -0.1, 1.1, {0, 1, 0.5}};
    add("badal_sea_land_breeze", {kelvin, kelvin, depth}, [](const double *a) {
        R mean = (R(a[0]) + R(a[1])) / R(2), dt = R(a[0]) - R(a[1]);
        if (mean <= R(0) || a[2] <= 0) return one(R(0));
        R square = K().g * R(a[2]) * abs(dt) / mean;
        if (dt == R(0)) return one(R(0));
        if (R(a[2]) * abs(dt) < R(SMALLEST)) return Answer::outside();
        return one(dt < R(0) ? -sqrt(square) : sqrt(square));
    });
    add("badal_sea_breeze_penetration_km", {{'u', 0, 15, {5, 0}}, {'u', 0, 12, {8, 0}}}, [](const double *a) {
        return one(a[0] <= 0 || a[1] <= 0 ? R(0) : R(a[0]) * R(a[1]) * R("1.8"));
    });
    add("badal_katabatic_wind", {{'u', -1.6, 1.6, {0, 0.1}}, depth, {'u', -1, 20, {5, 0}}, kelvin}, [](const double *a) {
        if (a[3] <= 0 || a[2] <= 0 || a[1] <= 0) return one(R(0));
        R drop = R(a[1]) * abs(sin(R(a[0])));
        if (a[0] != 0 && (drop < R(SMALLEST) || drop * R(a[2]) < R(SMALLEST))) return Answer::outside();
        return one(sqrt(R(2) * K().g * drop * R(a[2]) / R(a[3])));
    });
    add("badal_valley_wind_phase", {{'u', 0, 24, {3, 9, 15, 21, 0, 24, 12, 27, -3}}}, [](const double *a) {
        Precision more(1500);
        return one(-cos_part(R(a[0]) - R(3), 24));
    });
    add("badal_urban_heat_island", {{'l', 100, 3e7, {1e6, 10000, 0, -1}}, {'u', 0, 20, {0.5, 0, 5}}, fraction}, [](const double *a) {
        if (a[0] <= 0) return one(R(0));
        return one(pow(R(a[0]) / R(10000), R("0.27")) / (R(1) + R("0.3") * max(R(a[1]) - R(0.5), R(0))) * (R(1) - R("0.6") * clamp(R(a[2]), R(0), R(1))));
    });
    add("badal_canyon_temperature_excess", {{'u', 0, 12, {3, 0}}, fraction}, [](const double *a) {
        return one(R(a[0]) * (R(2) - clamp(R(a[1]), R(0), R(1))));
    });
}

static void severe() {
    Arg cape{'u', -100, 6000, {0, 1000, 2500, 1500}};
    Arg shear{'u', 0, 45, {10, 20, 12.5, 30, 0, 40}};
    Arg helicity{'u', -50, 600, {0, 50, 150, 300}};
    add("badal_supercell_composite", {cape, shear, helicity}, [](const double *a) {
        if (a[0] <= 0 || a[1] < 10 || a[2] <= 0) return one(R(0));
        return one(R(a[0]) / R(1000) * R(a[2]) / R(50) * min(R(a[1]) / R(20), R(1)));
    });
    add("badal_significant_tornado", {cape, shear, helicity, {'u', 0, 2500, {1000, 2000}}}, [](const double *a) {
        if (a[0] <= 0 || a[1] < 12.5 || a[2] <= 0) return one(R(0));
        return one(R(a[0]) / R(1500) * clamp((R(2000) - R(a[3])) / R(1000), R(0), R(1)) * R(a[2]) / R(150) * min(R(a[1]) / R(20), R(1.5)));
    });
    auto dcp = [](double d, double c, double s, double w) {
        if (d <= 0 || c <= 0 || s <= 0 || w <= 0) return one(R(0));
        R knot = R(1852) / R(3600);
        return one(R(d) / R(980) * R(c) / R(2000) * R(s) / (R(20) * knot) * R(w) / (R(16) * knot));
    };
    add("badal_derecho_composite", {cape, shear, shear}, [=](const double *a) { return dcp(980, a[0], a[1], a[2]); });
    add("badal_derecho_composite_full", {cape, cape, shear, shear}, [=](const double *a) { return dcp(a[0], a[1], a[2], a[3]); });
    add("badal_bulk_richardson_number", {cape, shear}, [](const double *a) {
        R d = R(a[1]) * R(a[1]) / R(2);
        return one(d < R(TINY) || a[0] <= 0 ? R(0) : R(a[0]) / d);
    });
    add("badal_energy_helicity_index", {cape, helicity}, [](const double *a) { return one(a[0] <= 0 || a[1] <= 0 ? R(0) : R(a[0]) * R(a[1]) / R(160000)); });
    add("badal_classify_threat", {{'u', 0, 10, {0.5, 1, 2, 4, 8, NaN}}, {'u', 0, 5, {0, 1, 2, 4, NaN}}}, [](const double *a) {
        double c = a[0], t = a[1];
        return Answer().n(t > 4 || c > 8 ? 5 : t > 2 || c > 4 ? 4 : t > 1 || c > 2 ? 3 : c > 1 ? 2 : c > 0.5 ? 1 : 0);
    });
}

static void bridge() {
    Arg altitude{'u', -2000, 90000, {0, 11000, 20000, 5000}};
    Arg fraction{'u', -0.1, 1.1, {0, 1, 0.5, NaN}};
    add("badal_altitude_to_isa", {altitude}, [](const double *a) { return Answer().f(isa_rho(R(a[0]))).f(isa_t(R(a[0]))).f(isa_p(R(a[0]))); });
    add("badal_altitude_to_viscosity", {altitude}, [](const double *a) {
        R t = isa_t(R(a[0])), t0("273.15"), s("110.4");
        return one(R("1.716e-5") * pow(t / t0, R(1.5)) * (t0 + s) / (t + s));
    });
    add("badal_atmosphere_to_speed_of_sound", {{'u', -60, 60, {0, 20, -40}}, {'u', -5, 105, {0, 100, 50}}}, [](const double *a) {
        return one(R("331.3") + R("0.606") * R(a[0]) + R("0.0124") * clamp(R(a[1]), R(0), R(100)));
    });
    add("badal_atmosphere_to_absorption_db_km", {{'u', -30, 60, {20, 0, 10, -273.15, -300}}, {'u', -5, 105, {70, 0, 100, 50, 10}}, {'l', 20, 20000, {1000, 4000, 125, 0}}},
        [](const double *a) {                                          // ISO 9613-1, as it is printed
        if (a[0] <= -273.15) return one(nan_());
        R t = R(a[0]) + K().kelvin, t0("293.15"), q = t / t0, f(a[2]);
        R c = R("-6.8346") * pow(R("273.16") / t, R("1.261")) + R("4.6151"), h = clamp(R(a[1]), R(0), R(100)) * pow(R(10), c);
        R o = R(24) + R(40400) * h * (R("0.02") + h) / (R("0.391") + h);
        R n = pow(q, R(-0.5)) * (R(9) + R(280) * h * exp(R("-4.170") * (pow(q, -R(1) / R(3)) - R(1))));
        R alpha = R("8.686") * f * f * (R("1.84e-11") * sqrt(q) + pow(q, R(-2.5)) * (R("0.01275") * exp(R("-2239.1") / t) / (o + f * f / o)
                  + R("0.1068") * exp(R("-3352.0") / t) / (n + f * f / n)));
        return one(alpha * R(1000));
    });
    add("badal_altitude_to_rayleigh_scale", {altitude}, [](const double *a) { return one(isa_p(R(a[0])) / R(101325)); });
    add("badal_cloud_cover_to_radiation_split", {fraction}, [](const double *a) {
        R n = clamp(R(a[0]), R(0), R(1)), d = R(1) - R("0.9") * n, s = R("0.1") + R("0.85") * n;
        return Answer().f(d / (d + s)).f(s / (d + s));
    });
    add("badal_atmosphere_to_growing_conditions", {{'u', 250, 320, {273.15, 300}}, {'u', -1, 40, {0, NaN}}, {'u', -30, 200, {0, 30, 90, 45, 180, NaN}}}, [](const double *a) {
        R s = std::isfinite(a[2]) ? sin_part(R(a[2]), 360) : R(NaN);
        return Answer().f(R(a[0]) - K().kelvin).f(a[1] > 0 ? R(a[1]) : R(0)).f(a[2] <= 0 || s <= R(0) ? R(0) : R(1361) * s * R("0.7"));
    });
    add("badal_frost_risk", {{'u', -15, 6, {3, -5, 0, NaN}}, {'i', 80, 320, {}}}, [](const double *a) {
        if (std::isnan(a[0]) || a[0] >= 3) return one(R(0));
        long d = a[1];
        R season = d < 90 || d > 305 ? R(1) : d < 120 || d > 275 ? R(0.5) : R("0.1");
        return one(clamp((R(3) - R(a[0])) / R(8), R(0), R(1)) * season);
    });
}

void register_sun() {
    radiation();
    mesoscale();
    severe();
    bridge();
}
