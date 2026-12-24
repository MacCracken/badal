// truth_sun.cpp — the exact values of the radiation, mesoscale, severe, bridge and sun modules.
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
        if (!(dt == R(0)) && R(a[2]) * abs(dt) < R(SMALLEST)) return Answer::outside();
        return one(dt < R(0) ? -sqrt(square) : sqrt(square));                        // equal temperatures do not hide a depth that is a NaN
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

// Brutsaert's clear sky and Unsworth and Monteith's clouds, by the vapour pressure in hPa.
void register_sky() {
    add("badal_sky_emissivity", {{'u', 210, 335, {273.15, 288.15, 311.85, 313.15, 29.65, 20}}, {'u', 30000, 108000, {101325, 0}}, {'u', 0, 100, {100, 50, 0, 1e-9}}, {'u', -0.1, 1.1, {0, 1, 0.5, NaN}}}, [](const double *a) {
        if (!(a[0] > 0) || !(a[1] >= 0) || !(a[2] >= 0 && a[2] <= 100)) return Answer::fail(!(a[0] > 0) ? 1 : !(a[1] >= 0) ? 2 : 3);
        R e = R(a[2]) / R(100) * es(R(a[0]) - K().kelvin) / R(100), clear = R("1.24") * pow(e / R(a[0]), R(1) / R(7)), c = clamp(R(a[3]), R(0), R(1));
        return one(min((R(1) - R("0.84") * c) * clear + R("0.84") * c, R(1)));
    });
}

// The weather for characters, 2.1.0's. Registered last: a function's draws go by its place in the list, so the rows of those before stay as
// they were.
void register_life() {
    // The weather: the last line of WMO's order that holds. From the sky up: its cover in eighths (NWS), the fog of 1 km, what falls, thunder.
    add("badal_weather_condition", {{'u', -0.1, 1.1, {0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.875, 1, INFINITY, -INFINITY, NaN}}, {'i', -1, 7, {0}},
                                    {'l', 20, 60000, {1000, 0, -1, INFINITY, -INFINITY, NaN}}, {'i', 0, 0, {1, -1, 0.5}}}, [](const double *a) {
        enum { UNKNOWN, CLEAR, MOSTLY_CLEAR, PARTLY, MOSTLY, OVERCAST, FOG, RAIN, SLEET, SNOW, HAIL, THUNDER };
        static const int falls[7] = {0, RAIN, RAIN, SNOW, SLEET, RAIN, HAIL};                // none, drizzle, rain, snow, sleet, freezing rain, hail
        R eighths = R(8) * R(a[0]);
        long w = UNKNOWN;
        if (eighths >= R(8)) w = OVERCAST;
        if (eighths < R(8)) w = MOSTLY;
        if (eighths <= R(4)) w = PARTLY;
        if (eighths <= R(2)) w = MOSTLY_CLEAR;
        if (eighths <= R(0)) w = CLEAR;
        if (R(a[2]) / R(1000) < R(1)) w = FOG;
        if (a[1] > 0 && a[1] < 7) w = falls[(int)a[1]];
        if (a[3] != 0) w = THUNDER;
        return Answer().n(w);
    });
    // Daylight's 110 lm/W: Treado and Kusuda's eq. 5.
    add("badal_irradiance_to_illuminance", {{'u', -20, 1400, {0, 1000, 1361, -1, 0.1, INFINITY, -INFINITY, NaN}}}, [](const double *a) {
        return one(R(110) * R(a[0]));
    });
}

// The sun by date and place, from the U.S. Naval Observatory's two pages: "Computing Approximate Solar Coordinates" for its place on the
// sky, with the right ascension by atan2 and the equation of time brought into half a turn, and "Computing Altitude and Azimuth" for the
// place's horizon. All of it in degrees, as they print it.
constexpr double J2000 = 2451545, REACH = 730500;                       // the dates that have an answer: 2,000 years of 365.25 days
static bool no_date(double jd) { return !(abs(R(jd) - R(J2000)) <= R(REACH)); }
static R sin_deg(const R &x) { return sin_part(x, 360); }
static R cos_deg(const R &x) { return cos_part(x, 360); }
static R whole(const R &x) { R r; mpfr_rint(r.v, x.v, MPFR_RNDN); return r; }
struct Solar { R sin_dec, dec, equation, distance; };                   // the declination in radians, the equation of time in degrees
static Solar solar(double jd) {
    R d = R(jd) - R(J2000);
    R g = R("357.529") + R("0.98560028") * d, q = R("280.459") + R("0.98564736") * d;
    R l = q + R("1.915") * sin_deg(g) + R("0.020") * sin_deg(R(2) * g);
    R e = R("23.439") - R("0.00000036") * d;
    R ra = atan2(cos_deg(e) * sin_deg(l), cos_deg(l)) * R(180) / pi(), eq = q - ra;
    R s = sin_deg(e) * sin_deg(l);
    return {s, pi() / R(2) - acos(s), eq - R(360) * whole(eq / R(360)), R("1.00014") - R("0.01671") * cos_deg(g) - R("0.00014") * cos_deg(R(2) * g)};
}
// The sun's hour angle (rad) over a place, of which the turns stay on, and what its cosine and sine give there.
static R hour_angle(double jd, const Solar &s, const R &longitude) {
    R noon(jd), days;
    mpfr_frac(days.v, noon.v, MPFR_RNDN);                               // a Julian date begins at noon
    return R(2) * pi() * days + s.equation * pi() / R(180) + longitude;
}
struct Sky { R up, zenith, azimuth; };
static Sky sky(const Solar &s, const R &latitude, const R &h) {
    R up = cos(h) * cos(s.dec) * cos(latitude) + s.sin_dec * sin(latitude);
    R a = atan2(-sin(h), tan(s.dec) * cos(latitude) - sin(latitude) * cos(h));
    return {up, acos(up), a < R(0) ? a + R(2) * pi() : a};
}
constexpr long SKY_BITS = 1500;                                         // a longitude of 1e270 takes 900 before the first of its own hour angle
static bool no_sky(double jd, double latitude, double longitude) { return no_date(jd) || past_pole(latitude) || !std::isfinite(longitude); }

static Answer sun_at(const double *a) {
    if (no_date(a[0])) return Answer().f(nan_()).f(nan_()).f(nan_());
    Solar s = solar(a[0]);
    return Answer().f(s.dec).f(s.equation * R(4)).f(s.distance);
}
static Answer sun_position(const double *a) {
    if (no_sky(a[0], a[1], a[2])) return Answer().f(nan_()).f(nan_());
    Precision more(SKY_BITS);
    Solar s = solar(a[0]);
    Sky k = sky(s, R(a[1]), hour_angle(a[0], s, R(a[2])));
    return Answer().f(k.zenith).f(k.azimuth);
}
static Answer sun_irradiance(const double *a) {
    if (no_sky(a[0], a[1], a[2])) return one(nan_());
    Precision more(SKY_BITS);
    Solar s = solar(a[0]);
    Sky k = sky(s, R(a[1]), hour_angle(a[0], s, R(a[2])));
    if (k.up <= R(0)) return one(R(0));
    return one(R(1361) * R(a[3]) * k.up / (s.distance * s.distance));
}

void register_sun_by_date() {
    using Rng = std::mt19937_64;
    static auto unit = [](Rng &g) { return std::generate_canonical<double, 53>(g); };
    static auto any_date = [](Rng &g) { return g() % 3 ? 2378496.5 + 146097 * unit(g) : J2000 + REACH * (2 * unit(g) - 1); };       // 1800 to 2200, or any
    static auto any_latitude = [](Rng &g) {
        static const double places[] = {0, 1.5707963267948966, -1.5707963267948966, 1e-9, 0.4090877, -0.4090877};
        return g() % 5 ? 3.141592653589793 * unit(g) - 1.5707963267948966 : places[g() % 6];
    };
    // The f64 nearest x, or one some steps or a small part of it off: 2^-1 to 2^-60 of it, or of 1 for a larger one.
    static auto about = [](Rng &g, const R &x) {
        double y = x.d();
        int how = g() % 3, steps = 1 + g() % 3;
        if (how == 1) for (double to = g() % 2 ? INFINITY : -INFINITY; steps--;) y = std::nextafter(y, to);
        if (how == 2) y += std::ldexp((g() % 2 ? 1 : -1) * std::min(1.0, std::fabs(y)), -(int)(1 + g() % 60));
        return y;
    };
    // The longitude at which the sun's hour angle is h, one time in four some turns off, up to as many as an f64 holds.
    static auto longitude = [](Rng &g, double jd, const R &h) {
        Precision more(SKY_BITS);
        Solar s = solar(jd);
        R turns = (hour_angle(jd, s, R(0)) - h) / (R(2) * pi());
        R at = (whole(turns) - turns) * R(2) * pi();
        if (g() % 4 == 0) at = at + R(2) * pi() * whole(R(std::ldexp(unit(g) - 0.5, g() % 4 ? g() % 60 : g() % 880)));
        return at;
    };
    // A date at which the sun's hour angle over longitude 0 is within a step of an f64 date of h. The longitude for h is near 0 there, where
    // f64s lie closest: a sum for the horizon then loses up to some 120 bits, one for the meridian some 98. cases.txt has one of 104.
    static auto date_at_zero = [](double jd, const R &h) {
        for (int k = 0; k < 6; k++) {
            R turns = (hour_angle(jd, solar(jd), R(0)) - h) / (R(2) * pi());
            jd = (R(jd) + whole(turns) - turns).d();
        }
        return jd;
    };
    static auto turned = [](double jd, const R &h) {                       // the longitude for h within half a turn of 0
        R turns = (hour_angle(jd, solar(jd), R(0)) - h) / (R(2) * pi());
        return (whole(turns) - turns) * R(2) * pi();
    };
    Arg date{'u', 1721045, 3182045, {2451545, 2452930.312847222, 1721045, 3182045, 2451544.5, 2460389.6208, 2378497, 0, NAN, INFINITY, -INFINITY}};
    Arg latitude{'u', -1.5707963267948966, 1.5707963267948966, {0, 0.7853981633974483, 1.5707963267948966, -1.5707963267948966, 0.4090877, 1.1617, 2, -3, NAN}};
    Arg longitudes{'u', -3.2, 6.3, {0, 3.141592653589793, -3.141592653589793, 6.283185307179586, 100, NAN, INFINITY, -INFINITY}};
    Arg share{'u', 0, 1, {1, 0.75, 0, 1.5, -1, NAN}};
    add("badal_sun_at", {date}, sun_at);
    add_drawn("badal_sun_at_crossing", [](Rng &g, double *a) {            // an equinox, a zero of the equation of time, or an end of the range
        double jd = any_date(g);
        bool time = g() % 2;
        auto value = [&](double x) { Solar s = solar(x); return time ? s.equation : s.sin_dec; };
        a[0] = jd;
        if (g() % 32 == 0) { a[0] = about(g, R(J2000 + (g() % 2 ? REACH : -REACH))); return; }
        double step = 5, last = value(jd).d();
        for (int k = 0; k < 80; k++, jd += step) {                      // a change of sign, and the date between by halving
            if (no_date(jd + step)) return;
            double now = value(jd + step).d();
            if ((now < 0) == (last < 0)) continue;
            double lo = jd, hi = jd + step;
            for (int n = 0; n < 60; n++) { double mid = lo + (hi - lo) / 2; ((value(mid) < R(0)) == (last < 0) ? lo : hi) = mid; }
            a[0] = g() % 2 ? lo : about(g, R(hi));
            return;
        }
    }, sun_at);
    add("badal_sun_position", {date, latitude, longitudes}, sun_position);
    add_drawn("badal_sun_position_meridian", [](Rng &g, double *a) {      // noon or midnight at a place: the sun due south or due north
        a[0] = any_date(g);
        a[1] = any_latitude(g);
        R h = g() % 2 ? R(0) : pi();
        if (g() % 4 == 0) {                                             // at a longitude near 0
            a[0] = date_at_zero(a[0], h);
            a[2] = g() % 2 ? turned(a[0], h).d() : about(g, turned(a[0], h));
            return;
        }
        a[2] = about(g, longitude(g, a[0], h));
    }, sun_position);
    add_drawn("badal_sun_position_overhead", [](Rng &g, double *a) {      // the place under the sun, or the one on the other side of the Earth
        a[0] = any_date(g);
        bool under = g() % 2;
        R at = solar(a[0]).dec;
        a[1] = about(g, under ? at : -at);
        a[2] = about(g, longitude(g, a[0], under ? R(0) : pi()));
    }, sun_position);
    add("badal_sun_irradiance", {date, latitude, longitudes, share}, sun_irradiance);
    add_drawn("badal_sun_irradiance_horizon", [](Rng &g, double *a) {     // a sun that rises or sets
        a[0] = any_date(g);
        a[1] = any_latitude(g);
        a[3] = g() % 4 ? unit(g) : 1;
        Solar s = solar(a[0]);
        R lat(a[1]), c = -(tan(lat) * tan(s.dec));
        if (abs(c) >= R(1)) {                                           // it does neither: at midnight or at noon, then, where it just does
            lat = pi() / R(2) - abs(s.dec);
            a[1] = about(g, g() % 2 ? lat : -lat);
            a[2] = about(g, longitude(g, a[0], s.dec * R(a[1]) > R(0) ? pi() : R(0)));
            return;
        }
        if (g() % 4 == 0) {                                             // at the latitude nearest to the horizon's over longitude 0, and then near 0
            a[1] = atan(-(cos(hour_angle(a[0], s, R(0))) / tan(s.dec))).d();
            c = -(tan(R(a[1])) * tan(s.dec));
            R one_way = turned(a[0], acos(c)), other = turned(a[0], -acos(c));
            one_way = abs(one_way) < abs(other) ? one_way : other;
            a[2] = g() % 2 ? one_way.d() : about(g, one_way);
            return;
        }
        a[2] = about(g, longitude(g, a[0], g() % 2 ? acos(c) : -acos(c)));
    }, sun_irradiance);
}
