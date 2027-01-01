// truth.cpp — the exact mathematics of every badal function, by which the port is judged (ADR 002).
//
//     g++ -O2 -std=c++20 -pthread -o build/truth scripts/oracle/truth*.cpp -lmpfr -lgmp
//
// Each function's formula is written here from docs/architecture/math.md and the sources it cites, in 500-bit MPFR. Nothing is taken from
// src/ or from the Rust crate, and an integral, a root or a differential equation is solved by another method than the port's.
#include "air.hpp"

void register_td();
void register_air();
void register_lift();
void register_sun();
void register_grid();
void register_moist_air();
void register_flood();
void register_ground();
void register_sky();
void register_life();
void register_sun_by_date();
void register_moist();
void register_clouds();
void register_upper();

// The truth that a function has already, for one that is documented as the same, or that puts the results of several in one record.
static const Function &of(const std::string &name) {
    for (const Function &f : functions()) if (f.name == name) return f;
    throw std::runtime_error("no truth of " + name);
}
static bool has(const std::string &name) {
    for (const Function &f : functions()) if (f.name == name) return true;
    return false;
}
static void same(const char *name, const char *as) {
    if (has(name)) return;
    Function f = of(as);
    add(name, f.args, f.truth);
}

// The triple-double operations next to where they change their way: at 1 for the logarithm of 1 + a and for e^a - 1.
static void register_small() {
    auto three = [](const double *a) { return R(a[0]) + R(a[1]) + R(a[2]); };
    auto words = [](std::mt19937_64 &rng, double *a) {
        auto unit = [&] { return std::generate_canonical<double, 53>(rng); };
        a[0] = rng() % 2 ? 1.4 * unit() - 0.7 : std::exp(std::log(1e-9) + unit() * std::log(1e9)) * (rng() % 2 ? 0.7 : -0.7);
        a[1] = a[0] * (unit() - 0.5) * 0x1p-53;
        a[2] = a[1] * (unit() - 0.5) * 0x1p-53;
    };
    if (!has("td.ln1p")) add_drawn("td.ln1p", words, [=](const double *a) { return Answer().td(ln(R(1) + three(a))); });
    if (!has("td.expm1")) add_drawn("td.expm1", words, [=](const double *a) { return Answer().td(exp(three(a)) - R(1)); });
    if (!has("td.sub")) add_drawn("td.sub", [=](std::mt19937_64 &rng, double *a) { words(rng, a), words(rng, a + 3); }, [=](const double *a) {
        R x = three(a), y = three(a + 3), z = x - y;
        return abs(z) < abs(x) * R(0x1p-10) ? Answer::outside() : Answer().td(z);                 // it is good to 2^-150 of the larger one
    });
}

// What hands on another function's result, a table, or the settings of a grid.
static void register_rest() {
    same("badal_anabatic_wind", "badal_katabatic_wind");
    same("badal_atmospheric_longwave", "badal_longwave_emission");
    same("badal_wind_at_height", "badal_log_wind_profile");
    same("badal_lifting_condensation_level", "badal_cloud_base_altitude");
    Truth temperature = of("badal_standard_temperature").truth, pressure = of("badal_standard_pressure").truth;
    auto state = [=](const double *a) {
        return Answer().f(temperature(a).values[0].x).f(pressure(a).values[0].x).f(R(50)).f(R(a[0]));
    };
    add("badal_atmospheric_state_at_altitude", of("badal_standard_temperature").args, state);
    add_drawn("badal_atmospheric_state_sea_level", [](std::mt19937_64 &, double *) {}, state, 100);        // at 0 m, the only row there is
    Arg wind{'u', -50, 50, {0, 10}};
    auto components = [](const double *a) { return Answer().f(R(a[0])).f(R(a[1])); };
    add("badal_extract_wind_field", {wind, wind}, components);
    add("badal_extract_wind_vectors", {wind, wind}, components);
    Truth speed = of("badal_wind_speed").truth, direction = of("badal_wind_direction").truth;
    add("badal_extract_wind_speed_direction", {wind, wind}, [=](const double *a) {
        return Answer().f(speed(a).values[0].x).f(direction(a).values[0].x);
    });
    add("badal_snow_liquid_ratio", {{'u', -40, 10, {-15, -5, 0, NAN}}}, [](const double *a) {
        if (std::isnan(a[0])) return one(nan_());
        return one(R(a[0] < -15 ? 15 : a[0] < -5 ? 12 : 8));
    });
    add("badal_cloud_type_typical_base_range", {{'i', -1, 10, {}}}, [](const double *a) {
        // Cumulus, stratus, cirrus, cumulonimbus, stratocumulus, altostratus, altocumulus, nimbostratus, cirrostratus, cirrocumulus (m).
        static const int bases[10][2] = {{500, 2000}, {0, 2000}, {6000, 12000}, {500, 2000}, {500, 2000}, {2000, 6000}, {2000, 6000}, {500, 3000},
                                         {6000, 12000}, {6000, 12000}};
        int k = a[0];
        return k < 0 || k > 9 ? Answer().f(R(0)).f(R(0)) : Answer().f(R(bases[k][0])).f(R(bases[k][1]));
    }, 20);
    Arg place{'u', -1e5, 1e5, {0, -500}};
    add("badal_precipitation_map_uniform", {place, place, {'l', 1, 1e5, {100}}, {'u', -5, 120, {0, 10, NAN}}, {'i', -1, 256, {0, 3, 255}}}, [](const double *a) {
        if (a[4] < 0 || a[4] > 255) return Answer::fail(6);
        auto single = [](double x) { return R((double)(float)x); };
        R rate = a[3] > 0 ? single(a[3]) : R(0);
        return Answer().f32(rate).f32(rate).f32(single(a[1])).f32(single(a[2])).n((long)a[4]);
    });
    // The settings: 1 km cells, steps of 1 s, air's viscosity, no confinement, and Smagorinsky's 0.15.
    add_drawn("badal_atmo_flow_config_default", [](std::mt19937_64 &, double *) {}, [](const double *) {
        return Answer().f(R(1000)).f(R(1)).f(R("0.000015")).f(R(0)).f(R("0.15"));
    }, 100);
    add("badal_horizontal_grid_config", {{'l', 1e-3, 100, {1}}, {'l', 1e-6, 1, {1.5e-5, 0}}, {'u', 0, 1, {0, 0.05}}, {'u', 0, 1, {0.15, 0}}}, [](const double *a) {
        return Answer().f(R(a[0])).f(R(a[1])).f(R(a[2])).f(R(a[3])).f(R(0));
    });
    add("badal_atmospheric_grid", {{'i', 0, 12, {3, 4}}, {'i', 0, 12, {3, 4}}, {'l', 1, 1e4, {1000, 0, -1, NAN, INFINITY}}}, [](const double *a) {
        if (a[0] < 4 || a[1] < 4 || !(a[2] > 0) || std::isinf(a[2])) return Answer::fail(5);                 // pravash's
        return Answer().n((long)a[0]).n((long)a[1]).f(R(a[2])).n((long)(a[0] * a[1])).f(R(0));               // at rest: no cell is warmer
    });
}

// Where the terms of a result cancel, or its formula changes: the value, what it is there, the argument that is solved for, and the one
// whose f64s are tried for the closest pair.
static void register_ties() {
    tie("badal_apply_coriolis", 0, 0, 2, 3);
    tie("badal_apply_coriolis", 1, 0, 3, 2);
    tie("badal_apply_pressure_gradient", 0, 0, 7, 6);
    tie("badal_apply_pressure_gradient", 1, 0, 8, 6);
    tie("badal_penman_monteith_et0", 0, 0, 3, 5);
    tie("badal_penman_monteith_et0", 0, 0, 4, 2);
    tie("badal_net_radiation", 0, 0, 3, 0);
    tie("badal_net_radiation", 0, 0, 1, 0);
    tie("badal_latent_heat_flux", 0, 0, 2, 3);
    tie("badal_sensible_heat_flux", 0, 0, 0, 1);
    tie("badal_radiative_cooling", 0, 0, 0, 1);
    tie("badal_ground_heat_flux", 0, 0, 0, 1);
    tie("badal_ground_weather", 1, 0, 6, 1);                                                                 // the evaporation, by the film,
    tie("badal_ground_weather", 1, 0, 6, 5);                                                                 // by the long-wave radiation
    tie("badal_ground_weather", 1, 0, 6, 7);                                                                 // and by the surface's temperature
    tie("badal_sky_emissivity", 0, 1, 0, 2);                                                                 // as black as a sky can be
    tie("badal_k_index", 0, 0, 2, 3);
    tie("badal_total_totals", 0, 0, 2, 0);
    tie("badal_lifted_index", 0, 0, 0, 1);
    tie("badal_log_wind_profile", 0, 0, 2, 3);
    tie("badal_dew_point", 1, 0, 1, 0);
    tie("badal_frost_point", 1, 0, 1, 0);
    tie("badal_wet_bulb_temperature", 0, 0, 1, 0);
    tie("badal_wind_chill", 0, 0, 0, 1);
    tie("badal_heat_index", 0, 80 / 1.8 - 32 / 1.8, 0, 1);                                                   // Steadman's until 80 °F
    tie("badal_density_altitude", 0, 0, 0, 1);
    tie("badal_density_altitude", 0, 11000, 0, 1);
    tie("badal_cloud_base_altitude", 0, 0, 0, 1);
    tie("badal_sea_land_breeze", 0, 0, 0, 1);
    tie("badal_flood_ground", 0, 0, 0, 1);
    tie("badal_flood_ground", 0, 0, 2, 1);
    tie("badal_cloud_extinction", 0, 0, 3, 1);                                                               // where a cloud ends, by the noise
    tie("badal_cloud_extinction", 0, 0, 1, 3);                                                               // and by the cover
}

int main(int argc, char **argv) {
    mpfr_set_default_prec(BITS);
    register_td();
    register_air();
    register_lift();
    register_sun();
    register_grid();
    register_small();
    register_rest();
    register_moist_air();                                             // new ones from here on: a function's rows are drawn by its place
    register_flood();
    register_ground();
    register_sky();
    register_life();
    register_sun_by_date();
    register_moist();
    register_clouds();
    register_upper();
    register_ties();
    return harness(argc, argv);
}
