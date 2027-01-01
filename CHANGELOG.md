# Changelog

## [Unreleased]

## [2.3.0] - 2027-01-01

Two things above the ground: clouds with a top, a density and a shadow, which kiran asked for, and the air from 86 to 1000 km. Every function of 2.2.0 is there and gives the same
bits, and so do the cloud maps from a seed. A program changes its tag and nothing else. The formulas, tables and sources are in
[math.md](docs/architecture/math.md#clouds-as-bodies-density-and-shadow).

### Added
- **cloud**: how thick each of the ten types usually is, `badal_cloud_type_typical_thickness_range`, and how it is filled from its base to its top, `badal_cloud_type_profile`: a sheet, a dome, rolls, a
  wisp, or an anvil on a tower.
- **cloud**: the density of a cloud at a point as its extinction in 1/m, `badal_cloud_extinction(kind, cover, height_share, noise)`, with a noise of the caller's. Over a noise that is spread evenly its mean is exactly
  `badal_cloud_mean_extinction`, for a program that has none: so a game and its picture have the same clouds. `badal_cloud_type_extinction` is the one inside a cloud: 0.128 1/m for a cumulus, 0.00013 for a cirrus.
  A shader needs clamps and polynomials for it, and nothing else ([ADR 007](docs/adr/007-clouds-as-bodies.md)).
- **cloud**: `badal_cloud_optical_depth(kind, thickness_m, cover, zenith_rad)`, what the direct light of the sun passes, by type and thickness, where a layer of `badal_cloud_field_single_layer` has 5 times the cover.
- **soorat**: `badal_cloud_coverage_map_at(map, x, z, drift_x, drift_z)`, the cover over a place when the wind has moved the clouds by so many metres. The map goes on past its edges as its mirror image.
- **soorat**: `badal_cloud_layer_optical_depth`, the same depth from a place on the ground, on a hill or inside the cloud to a sun anywhere in the sky, through a map in the wind.
- **upper** (new module, in the core): `badal_us76_temperature`, `badal_us76_pressure`, `badal_us76_density` and `badal_us76_composition`, the U.S. Standard Atmosphere, 1976, by geometric height from the ground to 1000 km.
  Below 86 km they are the standard atmosphere that badal has; from there on N₂, O, O₂, Ar, He and H part by their masses. At 200 km the density is 2.54e-10 kg/m³, where `badal_standard_density` has
  1.5e-14 ([ADR 008](docs/adr/008-the-upper-air.md)).
- **docs**: recipes for a low orbit and for clouds in the [guide](docs/guides/bridges.md), and an example, [clouds.cyr](docs/examples/clouds.cyr), which the gates build and compare on three targets.
- **oracle**: `truth_cloud.cpp` and `truth_upper.cpp`. The second solves the standard's equations by an extrapolated midpoint rule, where `constants.py`, which writes the library's numbers, has Taylor series and closed forms.
- **tests**: `bodies.tcyr`; `upper.tcyr`, which holds the upper air to 54 numbers of the standard's table I and 66 of its table VIII.
- **benches**: thirteen, for the new functions.

### Changed
- A program without `dce`, or for aarch64 or Windows, whose builds keep what is not called, grows by the new functions and by some 24 KB of their numbers.
- **atmosphere**: the comments of `badal_standard_temperature`, `badal_standard_pressure` and `badal_standard_density` say what they do above 84.852 km, and name the functions that have the air up there.

### Performance
- The functions of 2.2.0 take the time they took: over eight turns of each release, one after the other on x86_64 on a busy machine, the least times of the 70 benches above 10 ns differ by 0.3 % in the median. Their code and their bits are the same.
- New, a call, on the same busy machine, which took twice as long for everything as on the day of 2.2.0: `badal_us76_density` 32 to 39 µs, `badal_us76_pressure` and
  `badal_us76_composition` 37 µs, `badal_us76_temperature` 4.3 µs, `badal_cloud_type_profile` 0.56 µs, `badal_cloud_mean_extinction` 1.1 µs, `badal_cloud_extinction` 2.1 µs,
  `badal_cloud_coverage_map_at` 6.5 µs, `badal_cloud_optical_depth` 11 µs, `badal_cloud_layer_optical_depth` 19 µs. [The table](docs/benchmarks-rust-v-cyrius.md) has all of them.
## [2.2.0] - 2026-12-24

Moist air: a better model beside each of the simple ones, under a name of its own ([ADR 003](docs/adr/003-accuracy-over-parity.md)). Every function of 2.1.0 is
there and gives the same bits. A program changes its tag and nothing else. The formulas, their sources and tables beside the old ones are in
[math.md](docs/architecture/math.md#vapor-pressure-over-water-and-over-ice--murphy--koop-2005).

### Added
- **moisture**: `badal_vapor_pressure_over_water` and `badal_vapor_pressure_over_ice`, Murphy & Koop (2005). Over water from −150.15 to 58.85 °C, supercooled below
  0 °C; over ice from −163.15 °C to the triple point; a NaN outside. At −10 °C ice has 9 % less than water, at −40 °C a third less.
  `badal_saturation_vapor_pressure` stays Bolton's, over water alone.
- **moisture**: `badal_frost_point`, where the vapour pressure over ice is the air's. Air at −10 °C and 50 % has −16.5 °C, and a dew point of −18.5 °C.
- **atmosphere**: `badal_moist_virtual_temperature(temperature_k, vapor_pressure, total_pressure)`, with the ratio of the gas constants in full, where
  `badal_virtual_temperature` has 0.608 q.
- **bridge**: `badal_moist_speed_of_sound(temperature_k, vapor_pressure, total_pressure)`, √(γ R T) of moist air as an ideal gas. It is within 0.07 % of real air's from
  −40 to 60 °C at a humidity of 50 % (Gavioso et al., 2025). `badal_atmosphere_to_speed_of_sound`, a line through everyday temperatures, is 1.5 m/s off at −40 °C, and 2.2 m/s below the new one at
  40 °C in saturated air.
- **pressure**: `badal_moist_sea_level_correction`, with WMO's humidity term, 0.12 K for each hPa of vapour. On a humid day at 700 m that is 0.8 hPa less than
  `badal_sea_level_correction` gives.
- **cloud**: `badal_moist_condensation_level(out, temp_celsius, humidity_percent, pressure_pa, err)`, Romps's (2017) exact level, with the heat capacities of moist air,
  for a relative humidity. At 30 °C with a dew point of 20 °C it is 1281 m, where `badal_lifting_condensation_level_exact` has 1263 and Espy's rule 1250.
  It takes air of −43.15 to 56.85 °C, where Romps fitted his vapour pressure; a level colder than that is an extrapolation, which the comment sizes.
- **oracle**: `truth_moist.cpp`, the exact values of the seven, and rows where they are hard: air 1 ulp from saturation, a pressure hardly above the vapour's, the ends of each
  range, a frost point next to 0 °C.
- **tests**: `moist.tcyr` holds them to what their sources print: Murphy and Koop's table for checking computer codes, two of IAPWS's values, Gavioso's
  table of the speed of sound, WMO's equation, and the number that Romps's own code is tested with.
- **benches**: seven, for the new functions.

### Changed
- A program without `dce`, or for aarch64 or Windows, whose builds keep what is not called, grows by the new functions of the core.
- **moisture**: the comment of `badal_saturation_vapor_pressure` says how near it is to the new formula, 0.2 % from −30 to 35 °C.
- **docs**: the [roadmap](docs/development/roadmap.md) has only what is left to do, in releases from 2.3.x on.
- **ci**: one job that ran every gate on three targets → a job each for x86_64, aarch64 and Windows, side by side. `scripts/gates.sh` takes the targets to run,
  and without one still runs them all. x86_64's job judges the answers; the other two check that theirs have the same bits.
- **ci**: the truth's rows are drawn from the commit's hash, not from a seed of each run's own. A tag is judged on the rows that its commit passed with on main.
- **scripts**: `scripts/gates.sh` prints the call that is past the limit, where it printed only how many were.

### Fixed
- **oracle**: the gates failed now and then, by the seed. The truth of `badal_sea_land_breeze` was 0 for a depth that is a NaN when the two temperatures were equal,
  since it returned before it looked at the depth; 2 of 400 seeds drew such a call. The library's NaN is right
  ([ADR 002](docs/adr/002-one-error-limit.md)), and has not changed. The call is now in `cases.txt`, so every run has it.

### Performance
- The functions of 2.1.0 take the time they took: over ten turns of each release, one after the other on x86_64, the least times of the 63 benches above 10 ns differ by
  −0.4 % to +1.0 %.
- New, a call: `badal_moist_virtual_temperature` 0.72 µs, `badal_moist_speed_of_sound` 1.51 µs, `badal_moist_sea_level_correction` 2.18 µs,
  `badal_vapor_pressure_over_ice` 3.37 µs, `badal_vapor_pressure_over_water` 5.81 µs, `badal_moist_condensation_level` 22.0 µs, `badal_frost_point` 26.5 µs. All are in
  [the table](docs/benchmarks-rust-v-cyrius.md), whose figures for the older functions are lower than 2.1.0's because the machine was less busy.

## [2.1.0] - 2026-12-24

The bridges: what a program needs to put badal's weather beside the other AGNOS libraries ([guide](docs/guides/bridges.md),
[ADR 006](docs/adr/006-bridges.md)). Every function of 2.0.1 is there and gives the same bits. A program changes its tag and nothing else.

### Added
- **sun** (new module, in the core): the sun at a Julian date of universal time, by the U.S. Naval Observatory's
  [approximate formulas](https://aa.usno.navy.mil/faq/sun_approx), good to about an arcminute from 1800 to 2200. `badal_sun_at` gives its declination,
  the equation of time and its distance; `badal_sun_position` its zenith angle and its azimuth over a place; `badal_sun_irradiance` its light on level ground,
  with the distance counted. A date more than 2,000 years from 2000 gives NaNs. Beside a VSOP87 sun the
  declination was within 0.3′ in 1950 to 2050; `badal_solar_declination`, which knows the day of the year alone and stays as it was, was up to 1.5° off.
- **condition** (new module, in the core): `badal_weather_condition(cloud_fraction, precipitation, visibility_m, thunder)` names the weather with one of twelve
  `BADAL_WEATHER_*`: thunder first, then what falls, then fog under 1000 m, then the sky by its eighths, or unknown for a NaN cover. Thunder is the
  caller's to say. The order is WMO-No. 306's and FMH-1's, the words the National Weather Service's. `badal_weather_name`, `badal_weather_to_json` and
  `badal_weather_from_json`, as the other enums have them.
- **thermal** (`dist/badal-thermo.cyr`): `badal_ground_weather` puts the weather on the left end of ushma's `UsGrid1D`, the surface of the ground, of a road or
  of a wall: the film coefficient and the fluid temperature that are the tangent to the surface's balance (light, long-wave, its own σ T⁴ and the wind) at its
  temperature now, with the evaporation as a given number. On wet ground in a wind the guide has the lines that put the evaporation's slope in,
  too. The program steps the grid with ushma's functions. A grid that is refused is left as it was.
- **coupling** (`dist/badal-fluids.cyr`): `badal_flood_ground` lays ground under the water of a pravash state and sets pravash so that the water runs. Each
  cell keeps its depth and its speed. On a slope of 1 in 100 with cells of 2 m, 60 mm of water runs at 0.47 m/s after 20 s, against 0.08 with pravash's own
  settings; Manning's formula gives 0.51.
- **moisture**: `badal_atmospheric_state_moist_density`, the density of a state's air with its vapour. Saturated air at 35 °C and 1013.25 hPa has 1.1214 kg/m³,
  where `badal_atmospheric_state_density`, dry air's, has 1.1455.
- **radiation**: `badal_sky_emissivity`, how much of a black body's heat a clear or a cloudy sky sends down, by Brutsaert (1975) and Unsworth & Monteith
  (1975): the emissivity that `badal_atmospheric_longwave` takes.
- **bridge**: `badal_irradiance_to_illuminance`, lux of daylight: 110 lm/W times the sunlight's irradiance (Treado & Kusuda 1981, with an average error of 8 %).
  `BADAL_DAYLIGHT_EFFICACY` is the factor.
- **docs**: [bridges.md](docs/guides/bridges.md), a recipe and the traps for ushma, pravash, pavan, bhava, garjan, goonj and prakash. Three
  examples, [sun.cyr](docs/examples/sun.cyr), [ground.cyr](docs/examples/ground.cyr) and [flood.cyr](docs/examples/flood.cyr), which the gates build and compare on
  three targets.
- **oracle**: truths for the nine new functions that compute, and rows where each is hard: the sun on the meridian, on the horizon and overhead, an evaporation
  that takes all but 2⁻⁵³ to 2⁻²⁶⁵ of what a surface gets, a level half way between two f64s.
- **tests**: `sun.tcyr` holds the sun to the Observatory's own almanac at eleven places and times, and to the example of NREL's Solar Position Algorithm.
- **benches**: nine, for the new functions.
- **scripts**: `doc_links.py` compares every call in the README, the guides and the architecture notes with the function's own arguments: how many there are, and
  whether a number is an f64 or an integer.

### Changed
- **surface** (new module, in the core): `badal_surface_energy_balance`, `badal_penman_monteith_et0`, `badal_open_water_evaporation`, `badal_sensible_heat_flux`,
  `badal_latent_heat_flux`, `badal_air_thermal_diffusivity` and `badal_atmospheric_htc` have moved there from `dist/badal-thermo.cyr`. They need nothing of ushma, so a
  program that wants evapotranspiration takes `dist/badal.cyr` alone. One that has both bundles finds them as before.
- A program without `dce`, or for aarch64 or Windows, whose builds keep what is not called, grows by the new functions of the core.

### Fixed
- **coupling**: two comments. pravash's own damping takes 63 % of the water's speed each second, so what `badal_flood_from_rainfall` makes hardly runs until
  `badal_flood_ground` has been called. pravash's step takes the wind of `badal_apply_pressure_gradient` out again: the wind of a pressure map is
  `badal_geostrophic_wind`'s. No result changes.
- **radiation**: the comments of `badal_solar_declination`, `badal_day_length` and `badal_sunrise_sunset` point to `badal_sun_at`, whose declination is of a date.
  **atmosphere**: that of `badal_atmospheric_state_density` to the density with the vapour.
- **soorat**: the comment of `badal_precipitation_map_uniform` says that its type is the map's own code (0 rain, 1 snow, 2 sleet, 3 hail) and not a
  `BADAL_PRECIPITATION_*`.

### Performance
- The functions of 2.0.1 take the time they took: over ten turns of each release, one after the other on x86_64, the least times of the 54 benches differ by −4.0 % to
  +2.1 %, on a machine that was doing other work. `badal_penman_monteith_et0`, now in the core: 5.80 → 5.83 µs.
- New, a call: `badal_sun_at` 13.1 µs, `badal_sun_position` 19.8 µs, `badal_sun_irradiance` 15.4 µs, `badal_sky_emissivity` 5.74 µs,
  `badal_atmospheric_state_moist_density` 3.30 µs, `badal_ground_weather` 1.69 µs, `badal_weather_condition` 19 ns, `badal_irradiance_to_illuminance` 10 ns, and
  `badal_flood_ground` 170 µs for 64 × 64 cells. All are in [the table](docs/benchmarks-rust-v-cyrius.md).

## [2.0.1] - 2026-12-23

An audit of 2.0.0 and its repairs: 123 findings, listed in the [report](docs/audit/2026-12-23-audit.md). No name, argument or error code changed,
so no caller has to be rewritten. Some answers changed. In weather they are the same f64s as before; what differs is at the edge of a formula's
range, for a NaN or an infinity, and where terms cancel almost to nothing.

### Answers that changed

| Call | 2.0.0 | 2.0.1 |
|---|---|---|
| `badal_pressure_altitude(0)`, `badal_density_altitude(0, 288.15)` | 0 m | +∞ |
| the same at −5 Pa; `badal_density_altitude(101325, -10)` | 0 m | NaN |
| `badal_density_altitude(101325, 0)` | 0 m | −∞ |
| `badal_geopotential_altitude(inf)`, `badal_geometric_altitude(-inf)` | NaN | ±6 356 766 m, the Earth's radius |
| `badal_density_altitude(168875, 480.25)`, the standard's own P/T | 5.8e-45 m | 0 |
| `badal_altimeter_setting(0, 0, 288)`, and at −5 Pa | 101325 Pa | 0, and NaN |
| `badal_potential_temperature(288, 0)` | 0 K | +∞ |
| `badal_sea_level_correction(95000, 500, -10)`, a mean column below 0 K | 95000 Pa | NaN |
| `badal_barometric_pressure(29072.9, inf, 0.001)` | NaN | +∞ |
| `badal_mixing_ratio(101325, 101325)`, and with more vapour than pressure | 0 | +∞, and NaN |
| `badal_specific_humidity(100000, 37800)`, and past that pole | 8.9e49, and 0 | +∞, and NaN |
| `badal_mixing_ratio(0, 0)`, `badal_specific_humidity(0, 0)` | 0 | NaN |
| `badal_dew_point(-250, 50, &out)` | 1, and −250.007 °C | 0, no dew point |
| `badal_wet_bulb_temperature_psychrometric(100, 10, 101325, …)`, a sauna | `BADAL_ERR_INVALID_PRESSURE` | 51.58 °C |
| `badal_wet_bulb_temperature_psychrometric(815, 50, 1e9, …)`, and up to 1075 °C | `BADAL_ERR_INVALID_TEMPERATURE` | 735.60 °C |
| `badal_lifting_condensation_level_exact` for saturated air whose vapour pressure is not below the pressure, 50 °C at 50 hPa | the start | `BADAL_ERR_INVALID_PRESSURE` |
| the same for saturated air at or below −243.5 °C | the start | `BADAL_ERR_COMPUTATION` |
| `badal_rain_rate` of a cumulonimbus, or a nimbostratus, with a NaN CAPE | 0, or 1 mm/h | NaN |
| `badal_snow_liquid_ratio(NaN)`, `badal_snow_accumulation(10, NaN)` | 8 | NaN |
| `badal_precipitation_type` where it turns on a NaN | rain, drizzle or snow | none |
| `badal_extraterrestrial_radiation_daily(2, 1)`, past a pole | −43.6 MJ/m² | NaN |
| `badal_day_length`, `badal_sunrise_sunset` past a pole, (2, 0.4) for the first | 3.0 h | NaN |
| `badal_net_radiation` for an infinite shortwave or albedo, or a shortwave of 2e300 | NaN | ±∞, or 1.4e300 |
| `badal_equilibrium_temperature(-1361, 2)`, and `(0, inf)` | 278 K, and NaN | 0 |
| `badal_heat_index(27.558294644431168, 11.373970298431644)`, exactly 80 °F by Steadman's rule | 26.67 °C | 26.18 °C |
| `badal_air_mass(5)`, a sun below the horizon | 3.2 | 37.9 |
| `badal_air_mass(-1.5)` | 14.1 | 12.2, that of 1.5 |
| `badal_penman_monteith_et0`, `badal_open_water_evaporation`, `badal_sensible_heat_flux`, `badal_latent_heat_flux` with a NaN wind | that of calm air | NaN |
| `badal_penman_monteith_et0(20, 101325, 50, NaN, 0, 2)`, a NaN radiation in air too cold for vapour | 0 | NaN |
| `badal_latent_heat_flux` with a NaN wetness, or without air a NaN surface temperature, where nothing evaporates | 0 | NaN |
| `badal_atmosphere_to_growing_conditions(288.15, 10, NaN)`, the light of a sun whose height is not known | 0 W/m², night's | NaN |
| `badal_surface_energy_balance(&b, 500, 0.1, inf)`, sensible flux | NaN | 450 W/m² |
| `badal_apply_coriolis` over 1e18 s | `BADAL_ERR_INVALID_PARAMETER` | the wind |
| `badal_add_rainfall` where the depth is a NaN | the ground's level | NaN |

### Added
- **wide**: arithmetic of 320 to 2,560 bits, in 64-bit integers, for the few sums and angles that are past a triple-double. It has no public
  function, and no ordinary call reaches it ([ADR 004](docs/adr/004-triple-double-evaluation.md)).
- **tests**: `flush.tcyr`, the golden rows' bits with the host's flush-to-zero mode set, on x86_64, aarch64 and Windows. `records.tcyr`, 408
  assertions on names, error texts, each record's JSON and what a reader refuses, copies and equality, every cell of the grids, and memory that
  runs out. `wide.tcyr`. The coupling suite holds each function to the whole field of a grid that is not square.
- **oracle**: truths for 15 public functions that had none, among them `badal_wind_at_height`, `badal_atmospheric_longwave` and
  `badal_anabatic_wind`; a full run fails for a public function without one. One row in eight of 19 functions is drawn where the result's terms
  cancel or its formula changes, and one in 128 has a NaN in one place. A result more than 0.500001 ulp off fails, not only one past 1 ulp. The
  gates draw arguments from 1e-270 to 1e270 too, the whole range that the limit holds for; they stopped at 1e±60.
- **scripts**: `toolchain.sh` installs the Cyrius that `cyrius.cyml` pins, for CI, from the release's tarball, held to the sum in
  `toolchain.sha256`.

### Changed
- **coupling**: `badal_apply_coriolis` answers every finite latitude and time. It refused an angle of 2⁴⁰ rad or more.
- **LICENSE** is the text of the GPL, version 3. It was a link.
- **release**: the assets are the source tarball, the three bundles with their `.deps`, LICENSE and SHA256SUMS. The program that `src/main.cyr`
  builds is no longer one.
- **CI**: actions for Node 24; a token that only reads, but in the release job; a push to main no longer cancels the run of the commit before it.
- **scripts**: `bench-history.sh` writes the benchmark page only for a label that is VERSION. The coverage step asks for 100 %.
- **ADR 002** says where the limit holds: the range of the quantities on the way, a lifted index closer to 0 than 1e-24 K, the caller's rounding
  mode and flush-to-zero.

### Fixed
- **atmosphere**: the altitudes, the density altitude at and below 0 K and the potential temperature at 0 Pa, as in the table (a guard answered with
  0, which is sea level's altitude → the formula's limit, or a NaN where it has no value). A pressure below 0 keeps 1.1.1's potential
  temperature of 0. `badal_atmospheric_state_new` tells a negative pressure or humidity by its bits, so a host's flush-to-zero mode does not let
  −2e-323 through.
- **pressure**: the altimeter setting and the sea-level correction, as in the table. `badal_pressure_gradient_force(inf, inf)` has the same bits on
  every target. `badal_barometric_pressure(-5912600.3, 1e-250, 288.15)` is within 1 ulp; it was 414 off (e^x past |x| = 700 dropped its lower
  words).
- **moisture**: the psychrometric wet bulb is found wherever ASHRAE's balance has its one root: for any air whose own vapour pressure is below the
  pressure, and up to 1075 °C. 2.0.0's reason for refusing air over 814 °C, that there may be several roots or none, was wrong: up to 2501/2.326 =
  1075.2 °C there is one below that temperature, and it is the bulb ([proof](docs/architecture/math.md)). It also settles in air with next to no
  vapour: some near −237.6 °C, and near −232 °C at a pressure close to the vapour's own, gave `BADAL_ERR_COMPUTATION`. Its pressure error now
  reads "… above the vapor pressure …", with the air's own.
- **cloud, stability**: a saturated parcel is held to the same rules as any other, in `badal_lifting_condensation_level_exact` and in
  `badal_parcel_temperature`, `badal_lifted_index_from_surface` and `badal_sounding_cape_cin`, which stand on it.
- **stability**: `badal_sounding_cape_cin` always returns. It ran without end for saturated air of 5e-324 K, for air of 1.2e100 to 5e102 K and for
  ways that cool below some 1e-290 K (no cap on the pieces of a way or of a level → 1,000 of each, and then `BADAL_ERR_COMPUTATION`).
- **stability**: `badal_lifted_index_from_surface` holds 1 ulp down to an index of 1e-24 K, and `badal_sounding_cape_cin` where the parcel only just
  grazes its surroundings. An index of 7e-26 K was 5,581 ulp off (the series' last terms were 2⁻¹²⁰ of the temperature → 2⁻¹⁵⁰). CAPE and CIN
  of a stretch between two levels a few ulps apart are right to 1 ulp; they were up to 1e4 off.
- **stability**: a way that just touches its own saturation vapour pressure, or just misses it, is decided at the way's own temperature there:
  `badal_moist_adiabat_temperature(290, 1935.3993715691122, 387.07987431382247, …)` is refused and
  `(280, 993.08324381176249, 297.92497314352875, …)` is not. A sounding whose air comes to that pressure above some 3e7 K gives
  `BADAL_ERR_INVALID_PRESSURE`, as the pseudo-adiabat does. `badal_lifted_index` returns one NaN on every target.
- **stability**: `badal_cape_simple`, `badal_cin_simple` and `badal_moist_adiabatic_lapse_rate` work in an order that stays in range. They gave an
  infinity for some arguments past 1e150 whose answer fits an f64.
- **stability**: `badal_sounding_cape_cin` holds 1 ulp in a level a few f64s thick with a very steep inversion. Its line was drawn back to the foot
  of the parcel's piece, and there took the digits of a small lift. It is counted from the level's cooler end wherever that level begins. A
  crossing 1e-120 of the way from a level's end and less is found, where the energy came out negative.
- **radiation**: `badal_solar_zenith_angle` is within 1 ulp for a latitude past a pole (was up to 8.2 off) and for angles below 1e-150 (gave 0, or a
  number wrong in the sixth digit). `badal_solar_declination` no longer wraps for the last ten i64 days. `badal_longwave_emission` and
  `badal_atmospheric_longwave` no longer overflow by way of T⁴.
- **severe**: the derecho composites multiply in an order that stays in range. The comments credit the Significant Tornado Parameter to Thompson et
  al. (2012) and the Derecho Composite to the Storm Prediction Center, and say to halve a 0–3 km helicity before `badal_supercell_composite`.
- **moisture**: `badal_heat_index` chooses its formula at 80 °F by exact products. Some 1 in 800 of the exact ties went to the wrong one, up to
  1 °C off.
- **radiation**: `badal_equilibrium_temperature` is 0 for no light or an albedo of 1 or more, whatever the other argument is, as its comment says.
- **precipitation**: the NaNs of the table.
- **thermal**, **precipitation**, **mesoscale**: the residual of `badal_surface_energy_balance`, `badal_accumulation` and `badal_sea_land_breeze`
  return the library's one NaN. The first two gave other bits on aarch64 than on x86_64 for some arguments.
- **thermal**: `badal_penman_monteith_et0` was up to 709 ulp off, and not 0 where it is 0, when a radiation below 0 balances the wind's term (two
  terms cancel past 150 bits → the sum is worked again in wide arithmetic). `badal_latent_heat_flux` is within 1 ulp in very dry air with the
  surface near the dew point (was up to 28 off), and it, `badal_sensible_heat_flux` and `badal_penman_monteith_et0` multiply in an order that stays
  in range: the last was wrong in the ninth digit for 1e-259 Pa in a wind of 1e189 m/s. A NaN wind, also in air too cold for vapour, and an
  infinite Bowen ratio, as in the table.
- **coupling**: `badal_apply_coriolis` was past 1 ulp where the turn puts a wind on to an axis: 11 ulp and 721 after a day, 1.7e11 after 1e15 s (the same).
  `badal_apply_pressure_gradient` left up to 1e-47 m/s of no meaning where the push undoes the wind, instead of 0 or what is exactly left
  (dt/(2 ρ dx) was rounded before the subtraction → one quotient of an exact sum), and ran through the empty rows of a grid without columns.
- **json**: an f32 of a render record is the f32 nearest to the number as it is written. It was rounded to an f64 first, so 7.038531e-26, one f32's
  own shortest text, came back as its neighbour, 7.006492321624086e-46 as 0 and 3.4028235677973366e38 as an infinity.
- **error**: `badal_error_display` into the error's own message returns `BADAL_ERR_INVALID_PARAMETER` and leaves the message alone. It returned
  success with bytes of a freed block in it.
- **logging**: a warning given while memory is refused has its text, with the place holders in it. It was an empty line.
- **td**: ln(1 + x) and e^x − 1 are good to 2⁻¹⁴⁷ just above 2⁻²⁶ (2⁻¹³⁵ before), two values next to the middle of two f64s are ordered rightly, and
  a sine past the kernel's table is a NaN. No public answer was seen to change by these three.
- **oracle**: truths that were wrong themselves: the heat index at exactly 80 °F, the dew point at and below its pole, a NaN station pressure, the
  wind direction with a NaN component, the wind chill in an infinite wind, the latent heat between saturated air and a surface at its
  temperature, the lifted index near 0, and the condensation level above some 1e11 °C.
- **scripts**: gates that could not fail. `truth.sh` passed when aarch64's answers differed, and judged a runner older than its sources; `suites.sh`
  passed without a suite and when a suite's job died; the lock step did not look at ushma and pravash; `rust_tests.py` counted a test whose code
  was gone. `suites.sh` holds each suite to its number of assertions, `hygiene.sh` asks for `#must_use` on functions that name a class too, and
  `conflicts.py` lists calls with a NaN. `version-bump.sh` sets the tag in the README, the migration guide and state.md too, and puts every file back when a step fails.
- **release**: SHA256SUMS names the files as they are released, bundles included; a tag without a changelog section is refused.
- **migration guide**: the order it gave for the bridges, ushma before badal, does not compile, since ushma's hisab 3.4.1 displaces 3.6.0. It has the
  whole manifest now, with badal first. The README names all three things that logging takes.
- **the text of errors**: 2.0.0's entry and guide called the messages 1.1.1's. The kind is in 1.1.1's words, the reason after it often is not.
- **math.md**: five base pressures of the standard atmosphere's table were the 1976 standard's (32 km: 868.0187 → 868.0158 Pa). ISO 9613-1's accuracy is
  50 % under 0.005 % of water vapour, not 20 %. Stull's range leaves out air both cold and dry, where the fit can pass the temperature itself.
  WMO's reduction to sea level is for stations below 750 m. The Weather Service's altimeter formula is 0.25 to 0.30 hPa lower, by height. The
  bounds of the declination (1.08°), of the heat index chart and of Bolton's condensation level; Penman's wind is at 2 m; Oke's heat island is
  2.8 to 4.4 times the rule for a city of any size; thresholds of the supercell composite and the energy-helicity index that no source has.

### Performance
2.0.0 and 2.0.1 in turns on one machine, the least of four runs each. Over the 54 benches the geometric mean is 1.01 of 2.0.0's time.
- Slower, for more digits in the pseudo-adiabat's series: `stability/parcel_temperature_500` 2.16 → 3.29 ms (+52 %),
  `stability/sounding_cape_cin_41` 8.94 → 13.52 ms (+51 %), `stability/moist_adiabat_1000_500` 3.03 → 4.22 ms (+39 %).
- Slower, for a guard or an order of the factors: `radiation/longwave_emission` 311 → 382 ns (+23 %), `pressure/sea_level_correction`
  1.57 → 1.93 µs (+23 %), `pressure/barometric_pressure` 1.44 → 1.56 µs (+8 %), the two derecho composites +5 %.
- Faster: `moisture/wet_bulb_psychrometric` 33.4 → 30.1 µs (−10 %), `cloud/cloud_base_altitude` 138 → 124 ns (−10 %). The other 44 are within
  7 % either way, which is what one run differs from another by.

### Security
- **stability**, **error**, **coupling**: a call that did not return, a read of a freed block and a loop over some 2^62 empty rows, all under Fixed. The
  first and the last took arguments that no weather has.
- **soorat**: a grid read from JSON has the dimensions of its document, whatever the length of its list. The records' comments, the migration guide and
  [SECURITY.md](SECURITY.md) say to hold an index to `len`.
- **CI**: the toolchain is no longer installed by a script from a branch that can move; what runs is fixed by a checksum in this repository.

## [2.0.0] - 2026-12-23

badal in Cyrius, with every feature of the Rust crate 1.1.1. Every number is within 1 ulp of the exact value of its
formula and has the same bits on every target.

### Breaking
- **The language**: badal is a Cyrius library (6.7.24). The crate gets no more releases. Names are `badal_*`, `Badal*` and `BADAL_*`; a function
  that can fail returns a code and writes through a pointer. The [migration guide](docs/guides/migration-2.0.md) has every rule
  ([ADR 001](docs/adr/001-port-to-cyrius.md)).
- **Features**: `thermo` and `fluids` are the bundles `badal-thermo` and `badal-fluids`; `soorat-compat` is in the core; `logging` is
  `-D BADAL_LOGGING`.
- **coupling**: `badal_atmospheric_grid` has no state among its arguments, which 1.1.1 never read. `badal_apply_coriolis` returns a code.
- **MSRV, cargo features, `serde`, `thiserror` and `tracing`** are gone with Rust. The JSON and the messages are the same text.

### Added
- One error limit for every function, 1 ulp of the exact result ([ADR 002](docs/adr/002-one-error-limit.md)), and what holds it:
  `scripts/oracle/truth.sh` against 500-bit arithmetic (MPFR), `tests/truth.tcyr` without it, `tests/bits.tcyr` for arguments of any kind.
- `scripts/gates.sh`: the truth on x86_64, aarch64 and Windows, the suites on five builds, the bundles as a program takes them, hygiene,
  benches and fuzzing. CI runs it.
- [conflicts.md](docs/development/conflicts.md): where 1.1.1 and the exact values differ, with both.

### Changed
- **Every formula** is worked out in triple-double and rounded once ([ADR 004](docs/adr/004-triple-double-evaluation.md)). 95 of 1.1.1's 108
  sampled functions were past 1 ulp somewhere. Most differences are in the last digits; the largest are near an overhead sun, near sea level's
  pressure altitude, and in soundings.
- **cloud, moisture, stability, radiation**: roots, the pseudo-adiabat, CAPE, CIN and the day's insolation are solved to the last digit, not to
  a tolerance or a step. The condensation level at 30/20 °C and 1000 hPa is 86475.7399575812 Pa (was 86475.73995852144); a
  sounding's CAPE was right to 3 or 4 digits.
- **radiation**: σ is 2π⁵k⁴/(15h³c²), 5.6703744191844…e-8 (was 5.670374419e-8): 288.15 K emits 390.91850778172 W/m² (was 390.9185077690).
- **severe**: a knot is 1852/3600 m/s (was 0.514444).
- hisab gives the vectors and the noise; its f64 solvers cannot meet the limit and are not called
  ([ADR 005](docs/adr/005-hisab-as-the-math-layer.md)).

### Fixed
- **wind**: wind chill starts above 3 mph, 4.828 km/h, as the Weather Service defines it (was at 4.8 km/h).
- **cloud, stability**: a dew point at or below −243.5 °C is refused with a computation error, since that air has no vapour (was a condensation
  level at 1000 Pa).
- **stability**: a pseudo-adiabat that starts at or below the air's own saturation vapour pressure, or comes to it on the way, is refused, and the
  lapse rate there is its limit (a floor of 1 Pa under P − e_s gave numbers for both).
- **stability**: `badal_classify_stability` compares the exact difference with 0.3 °C/km: 6.3 °C/km in saturated air is unstable (was neutral).
- **moisture**: the psychrometric wet bulb is found in hot air at low pressure, where Newton's iteration did not settle; above 814 °C, where
  there may be several or none, it is refused.
- **pressure**: no pressure at one height is none at any other, also where the exponential overflows (was NaN: 0 × ∞).
- **atmosphere**: an infinite altitude gives the top layer's 186.946 K (was NaN).
- **math.md**: the ISA's base pressures are those of the R it states; the Weather Service's altimeter formula is 0.27 to 0.30 hPa lower, not
  within 0.03; the bounds of the Beaufort scale; the range of ISO 9613-1's ±10 %; the valley wind peaks at 15:00.

### Removed
- `hisab_error_converts` and the conversion it tested, which were Rust's `From`.

### Performance
- Slower, as accepted: `atmosphere/standard_pressure` 14 ns → 7.08 µs, `moisture/wet_bulb_psychrometric` 191 ns → 72.7 µs,
  `stability/moist_adiabat_1000_500` 4.62 µs → 6.48 ms. All 54 in [benchmarks-rust-v-cyrius.md](docs/benchmarks-rust-v-cyrius.md).

## [1.1.1] - 2026-12-14

P(-1) hardening pass: toolchain and dependency refresh, a review of every
module against its cited sources (NWS, SPC, WMO-No. 8, ICAO, ISO 9613,
FAO-56, US Standard Atmosphere 1976), and a fix for each confirmed finding.
badal is now actually built on hisab: through 1.1.0 it declared the
dependency and never called it. hisab's solvers, integrators, vectors and
noise now back the parcel thermodynamics, wet bulb, sounding CAPE/CIN, daily
insolation, wind vectors and procedural render fields (see **Added**).
Several fixes change numerical results — read **Behavior changes** before
upgrading. No public item was removed and no signature changed.

### Behavior changes (migration)
- **atmosphere**: the full seven-layer ISA / US Standard Atmosphere 1976 to
  84.852 km (geopotential), held isothermal above; same layer constants as
  pavan. 1.1.0 stayed at 216.65 K above 11 km, so at 30 / 40 / 50 km
  geometric its pressure was 3.4% / 15% / 36% low and its density 20% low at
  50 km (US76 at 30 km: 226.51 K, 1197.0 Pa). A NaN altitude now gives NaN
  (was 216.65 K). Altitudes are documented as geopotential.
- **atmosphere**: `pressure_altitude` inverts every layer (was two layers:
  273 m low at 1000 Pa, 2.4 km low at 100 Pa).
- **atmosphere**: `density_altitude` is the exact ISA altitude of the actual
  density (inverted per layer) instead of PA + 36.576 m/°C × (T − T_ISA):
  1013.25 hPa at 310 K is 754.5 m, was 799.2 m (+6%).
- **atmosphere**: `AtmosphericState::new` rejects NaN/infinite temperature,
  pressure and altitude (they passed before), and **deserialization now runs
  the same validation** (it bypassed it: `{"temperature_k": -5, …}` loaded).
- **moisture**: `heat_index` follows the NWS procedure, evaluated in °F:
  T ≤ 40 °F returns T, Steadman's simple formula below 80 °F, Rothfusz with
  the NWS adjustments above. The low-humidity adjustment was applied to °C
  values (40 °C / 5 %: subtracted 1.68 °C instead of 0.76 °C; HI 34.63 →
  35.55 °C), and the hard cut-off at 27 °C jumped from 26.99 to 32.92 °C at
  100 % RH (now 32.87 → 32.91). Between 4.4 and 26.7 °C the result is now
  Steadman's formula rather than T (20 °C / 50 %: 20.00 → 19.36 °C;
  25 °C / 90 %: 25.00 → 25.91 °C). Matches the NWS chart within 1 °F.
- **pressure**: `altimeter_setting` is the ICAO QNH — the ISA pressure at the
  station's pressure altitude minus the field elevation — and ignores its
  temperature argument (kept for compatibility). It was an isothermal
  reduction at that temperature: 950 hPa at 500 m gave 1009.76 hPa at 280 K,
  1017.18 at 250 K and 1003.82 at 310 K; QNH is 1008.41 hPa.
- **pressure**: `sea_level_correction` uses the column's mean temperature
  T + 0.0065·h/2 (WMO-No. 8 §3.7.2) instead of the station temperature:
  850 hPa at 1500 m and 10 °C reduces to 1015.52 hPa, was 1018.63 hPa.
- **severe**: `supercell_composite` uses SPC's shear term, EBWD / 20 m/s with
  0 below 10 m/s and 1 above 20 m/s (was shear / 40, uncapped): CAPE 2000,
  20 m/s, SRH 200 → 8.0, was 4.0.
- **severe**: `significant_tornado` is SPC's fixed-layer STP: BWD / 20 m/s
  (0 below 12.5, capped at 1.5 above 30 m/s; was BWD / 12) and an LCL term
  capped at 1 (was 2): CAPE 3000, BWD 20, SRH 300, LCL 800 → 4.0, was 8.0;
  CAPE 1500, BWD 20, SRH 150, LCL 500 → 1.0, was 2.5. The SRH argument is
  documented as 0–1 km SRH.
- **severe**: `derecho_composite` uses Evans & Doswell's normalizations in
  their units, shear / 20 kt and mean wind / 16 kt (10.29 and 8.23 m/s; was
  m/s / 18 and / 16), with CAPE as MUCAPE / 2000 and the DCAPE term taken as
  1 (was CAPE / 980): CAPE 2000, 25 m/s, 20 m/s → 5.90, was 3.54.
- **severe**: `classify_threat`'s thresholds are unchanged, but it is fed
  SPC-scaled SCP and STP now, so the same environment can classify
  differently (CAPE 1500, BWD 20, SRH 150, LCL 500: STP 2.5 → 1.0 moves an
  SCP-1.5 case from Moderate to Slight).
- **precipitation**: `classify_intensity` uses the WMO-No. 8 rain thresholds,
  moderate 2.5–10 and heavy 10–50 mm/hr (heavy began at 7.5, the AMS US
  value); NaN is `None` (was `Violent`).
- **precipitation**: `precipitation_type`'s `wet_bulb_c` is documented as the
  warmest wet-bulb temperature below cloud (the surface for an ordinary
  profile, the warm nose with an inversion). As a surface wet bulb it can
  never exceed the surface temperature, so `FreezingRain` was unreachable
  with consistent inputs. `Sleet` is documented as ice pellets or a rain–snow
  mix. The classification logic is unchanged.
- **wind**: `beaufort_scale` uses the WMO boundary 0.3 m/s for force 1 (calm
  extended to 0.5) and returns 0 for NaN (was 12).
- **wind**: `wind_direction` reports a northerly as 360° (was 0° or −0°),
  leaving 0° for calm, per WMO.
- **wind**: `EARTH_ANGULAR_VELOCITY` 7.292e-5 → 7.292115e-5 rad/s (IERS /
  WGS-84; f(45°) 1.03124e-4 → 1.03127e-4).
- **stability**: `moist_adiabatic_lapse_rate` uses Γ_d = g/cₚ = 9.758 K/km
  instead of the rounded `DRY_ADIABATIC_LAPSE` 9.8 K/km (−0.43%), so it is
  exactly consistent with the new pseudo-adiabat integration (0 °C /
  1000 hPa: 6.50 → 6.47 K/km).
- **stability**: `classify_stability`'s neutral band is ±0.3 °C/km around the
  reference; lapse rates just above the reference were `Unstable`
  (0.00995 °C/m unsaturated: Unstable → Neutral).
- **stability / mesoscale / wind**: g = 9.80665 (`atmosphere::G`) replaces the
  literal 9.81 in CAPE, CIN, Brunt-Väisälä, sea breeze, katabatic wind and
  thermal wind (−0.035%). `cape_simple` returns 0 for a negative depth.
- **mesoscale**: `urban_heat_island`'s wind factor is continuous at 0.5 m/s,
  1 / (1 + 0.3 (V − 0.5)) (it dropped 13% at the threshold); documented as a
  heuristic on Oke's population exponent, not Oke's equation.
- **bridge (goonj)**: `atmosphere_to_absorption_db_km` is the ISO 9613-1
  formula (oxygen and nitrogen relaxation). The old f²-only expression was
  6–30× too low (20 °C / 50 % / 1 kHz: 0.66 → 4.66 dB/km) and rose with
  humidity where real mid-frequency absorption falls. Matches ISO 9613-1
  Table 1 within 0.5% and ISO 9613-2 Table 2 to its rounding. A NaN or
  sub-absolute-zero temperature returns NaN.
- **bridge (prakash)**: `altitude_to_rayleigh_scale` is P_ISA(h)/P₀ (optical
  depth ∝ air column above), not exp(−h/8.5 km): 10 km 0.308 → 0.261, 20 km
  0.095 → 0.054.
- **bridge (prakash)**: `cloud_cover_to_radiation_split` fractions sum to 1
  (clear sky was 1.0 + 0.1): clear (0.909, 0.091), overcast (0.095, 0.905).
- **bridge (vanaspati)**: `frost_risk(NaN, _)` is 0 (was NaN).
- **coupling**: thermal buoyancy had the wrong sign and a spurious drive.
  `grid_config` set α = −0.01 on the absolute temperature, so warm air sank
  (pravash applies `vy += α (density − ambient) dt` with +y up), and the
  lapse-rate profile in the field set a column at rest moving (14.3 m/s after
  20 one-second steps). Now the density field carries the potential-
  temperature anomaly θ′, `atmospheric_grid` starts it at 0, and buoyancy is
  Boussinesq: α = g / θ_ref, ambient 0. A column at rest stays at rest; a
  +2 K thermal climbs more than 2 km in 10 minutes. The background is
  neutrally stratified (θ′ is conserved).
- **coupling**: `AtmoFlowConfig::default().vorticity_confinement` 0.3 → 0.0.
  Pravash's confinement force ε·dx·(N × ω) grows vortices at a rate of order
  ε per second; at 1 km cells and 1 s steps it reversed a rising thermal
  within ~9 s. Set it explicitly (≲ 0.05) for visual swirl.
- **coupling**: `apply_coriolis` rotates the velocity exactly by f·Δt (speed
  conserved); forward Euler grew it by √(1 + (f·Δt)²) per step (+6.6% per
  one-hour step at 45°N).
- **coupling**: the module documents two geometries — vertical slice (+y up:
  `atmospheric_grid`, `grid_config`) and horizontal plane (x east, y north:
  `apply_coriolis`, `apply_pressure_gradient`, wind extraction, floods).
- **coupling**: `add_rainfall` adds rain on top of the ground in a dry cell
  whose surface lay below it (it was lost).
- **thermal**: `penman_monteith_et0` computes γ = 0.665×10⁻³·P from the
  state's pressure (FAO-56 eq. 8; was 66.5 Pa/K, the 100 kPa value, at every
  elevation) and Δ from the Bolton curve the rest of badal uses (was Tetens).
- **thermal**: `surface_energy_balance` honours negative Bowen ratios above
  −1 (oasis effect; β = −0.5 with 450 W/m² available gives LE 900 and
  H −450, was 450 and 0).
- **soorat**: `CloudLayer::optical_depth` uses the clamped coverage (1.5
  gave 7.5); a negative layer thickness is 0; a negative `PrecipitationMap`
  rate is stored as 0.

### Added
- **hisab integration** — badal's math now runs on hisab, as the README
  always claimed (same pattern as pavan: `hisab::num` / `hisab::calc` calls,
  `HisabError` → `BadalError::ComputationError` via a new `From` impl):
  - **vectors (`hisab::DVec2`, re-exported as `badal::DVec2`)** —
    `wind::wind_vector(speed, direction)` (inverse of speed/direction),
    `wind::thermal_wind` (shear vector, k̂ × ∇T),
    `pressure::geostrophic_wind` (vector, k̂ × ∇P / ρf; Buys Ballot),
    `coupling::extract_wind_vectors`; `apply_coriolis` rotates with
    `DVec2::rotate`.
  - **exact LCL (`hisab::num::bisection`)** —
    `cloud::lifting_condensation_level_exact` → `cloud::Lcl` (pressure,
    temperature, height): dry-adiabatic ascent conserving the mixing ratio.
    Within 0.03 K of Bolton's T_LCL formula and 0.05 hPa of MetPy's `lcl`
    (1000 hPa, 30 / 20 °C → 864.8 hPa, 17.68 °C).
  - **parcel ascent (`hisab::num::rk4`)** —
    `stability::moist_adiabat_temperature` (pseudo-adiabat in ln P, step
    0.02, converged to 1e-8 K), `stability::parcel_temperature` (dry to the
    exact LCL, moist above) and `stability::lifted_index_from_surface`.
    Matches MetPy's `moist_lapse` test values within 0.01 K (293 K at
    1000 hPa → 284.64 / 272.81 / 264.42 / 252.91 K at 800–400 hPa);
    Normand's construction reproduces MetPy's wet bulb (18.343 °C) within
    0.02 K.
  - **psychrometric wet bulb (`hisab::num::newton_raphson`)** —
    `moisture::wet_bulb_temperature_psychrometric(T, RH, P)` solves the
    ASHRAE psychrometric balance: pressure-dependent, exact at 100 %, and
    on the psychrometric chart where Stull's fit is not (30 °C / 50 %:
    22.0 °C, Stull 22.3; 40 °C / 30 %: 25.1 °C, Stull 25.9).
  - **sounding CAPE/CIN (`rk4_trajectory`, `bisection`,
    `integral_gauss_legendre`)** — `stability::sounding_cape_cin` →
    `stability::CapeCin` (CAPE, CIN, LFC, EL) for a surface parcel over a
    pressure/temperature profile. Within 0.02% of the analytic CAPE and
    1.5% of the analytic CIN for offset soundings.
  - **daily insolation (`integral_gauss_legendre_5`)** —
    `radiation::extraterrestrial_radiation_daily` (FAO-56 R_a, eq. 21;
    example 8: 32.2 MJ m⁻² day⁻¹), `radiation::clear_sky_insolation_daily`
    (τ per air mass, integrated over the day; τ = 1 returns R_a to 1e-12)
    and `radiation::air_mass` (Kasten & Young).
  - **procedural render fields (`hisab::calc::fbm_2d`, `perlin_2d`,
    `hisab::num::Pcg32`)** — `integration::soorat::CloudCoverageMap::from_noise`
    (seeded cloud-cover map with a given mean; clear and overcast stay
    uniform) and `WindVectorField::add_turbulence` (seeded eddies scaled by
    the local speed), for kiran/joshua.
- **constants** — `atmosphere::CP_AIR` (1005 J/(kg·K)),
  `moisture::LATENT_HEAT_0C`, `moisture::R_VAPOR`, `moisture::EPSILON`, used
  where the values were inlined.
- **atmosphere** — `standard_density`, `geopotential_altitude`,
  `geometric_altitude` and `EARTH_RADIUS` (US76 r₀ = 6 356 766 m).
- **severe** — `derecho_composite_full(dcape, mucape, shear, mean_wind)`, the
  four-term Evans & Doswell DCP.
- **coupling** — `horizontal_grid_config`, the solver settings with
  buoyancy off, for horizontal-plane grids.
- **error** — `BadalError::InvalidParameter` for invalid non-thermodynamic
  arguments (the enum is `#[non_exhaustive]`).
- 100 net new unit tests (282 → 382, all features) and a crate-level doctest, most with
  reference values: US76 layer bases and 30/32/50 km values, pressure and
  density altitude inversion over every layer, ISO 9613-1 Table 1 and
  ISO 9613-2 Table 2 absorption, the NWS heat index chart, SPC SCP/STP and
  DCP normalizations, WMO Beaufort boundaries and rain intensity, ICAO QNH
  against the closed form and the NWS formula, FAO-56 γ, Bolton e_s and
  Stull wet bulb values, Coriolis at 30/45°, pravash runs (column at rest,
  warm bubble rises, cold bubble sinks, exact inertial rotation), and for the
  hisab-backed functions MetPy's LCL / moist-lapse / wet-bulb test values,
  Bolton's T_LCL and θ_e, the ASHRAE psychrometric relation, analytic
  sounding CAPE/CIN, FAO-56 example 8, Kasten-Young air mass, Buys Ballot
  geostrophic and thermal wind directions, and seeded-noise determinism,
  bounds and spatial correlation.
- 14 benchmarks: `atmosphere/standard_pressure_30km`,
  `atmosphere/pressure_altitude`, `atmosphere/density_altitude`,
  `atmosphere/standard_density`, `pressure/altimeter_setting`,
  `pressure/sea_level_correction`, `moisture/heat_index_low_rh`,
  `wind/wind_direction`, `stability/moist_adiabatic_lapse_rate`,
  `precipitation/classify_intensity`, `severe/derecho_composite_full`,
  `bridge/absorption_db_km_1khz`, `bridge/rayleigh_scale_10km`,
  `bridge/cloud_cover_radiation_split`; plus `coupling/apply_coriolis_64x64`
  (feature `fluids`) and `thermal/penman_monteith_et0` (feature `thermo`);
  for the hisab integration `wind/wind_vector`,
  `pressure/geostrophic_wind_vector`, `cloud/lcl_exact`,
  `stability/moist_adiabat_1000_500`, `stability/parcel_temperature_500`,
  `stability/sounding_cape_cin_41`, `moisture/wet_bulb_psychrometric`,
  `radiation/extraterrestrial_radiation_daily`,
  `radiation/clear_sky_insolation_daily`, and
  `soorat/cloud_coverage_noise_64x64`, `soorat/wind_turbulence_64x64`
  (feature `soorat-compat`). Feature benches run from one `bench_features`
  group instead of a `criterion_main!` per feature combination.

### Changed
- **toolchain**: MSRV 1.89 → 1.100 (edition 2024, latest stable); CI MSRV
  job and CLAUDE.md updated.
- **deps**: pravash 1.2.0 → 1.3.0 and ushma 1.3.0 → 1.4.0 (both need Rust
  1.99, so the old MSRV held them back), criterion 0.5.1 → 0.8.2
  (`std::hint::black_box`), hisab floor 1.4, serde 1.0.230, thiserror 2.0.21,
  tracing 0.1.45, tracing-subscriber 0.3.24, serde_json 1.0.157. pravash
  1.3's projection is now scaled by the cell size (1.2's removed ~10⁻⁶ of the
  divergence at 1 km cells) and its `ShallowWater::new` rejects dx ≤ 0;
  ushma 1.4's `radiation` rejects non-finite temperatures.
- **manifest**: redundant `homepage` removed; docs.rs builds with all
  features.
- **deny**: checks all features; dropped the deprecated `GPL-3.0` id and the
  unused BSD-2/BSD-3/ISC/Zlib/Unicode-DFS allowances.
- **scripts**: `bench-history.sh` stamps each run with date, commit and an
  optional label, and records only result lines.
- **stability**: `moist_adiabatic_lapse_rate` takes e_s from
  `moisture::saturation_vapor_pressure` (same Bolton values, no inlined copy).
- **docs**: architecture overview (module map, data flow, numerical methods,
  consumers, dependency stack), math reference (corrected and sourced
  formulas; R and the DTR mixing depth now match the code), SECURITY.md
  supported versions and scope, roadmap status.

### Fixed
- **atmosphere**: `AtmosphericState` validation bypass through serde, and
  NaN/∞ accepted by `new` (see Behavior changes).
- **moisture**: `saturation_vapor_pressure` returned huge values below the
  Bolton pole (−243.5 °C); now 0. `dew_point` returned `Some(NaN)` for a NaN
  humidity; now `None`.
- **coupling**: `apply_pressure_gradient` underflowed `ny - 1` on degenerate
  grids, accepted NaN density, and reported a bad density as
  `InvalidPressure` (now `InvalidParameter`); it also checks the velocity
  array lengths. `flood_from_rainfall` / `add_rainfall` accepted negative
  durations (negative water depths) and overflowed on `nx × ny`.
  `extract_wind_speed_direction` could index past a short `vy`.
- **thermal**: `latent_heat_flux` returned NaN for a zero-pressure state;
  `ground_heat_flux` flipped sign for a negative depth and returned
  `Ok(NaN)` for NaN temperatures (now errors).
- **soorat**: `WindVectorField::uniform_surface`,
  `PrecipitationMap::uniform` and `AtmosphericSection::isa_section` panicked
  (overflow) or aborted (allocation) on oversized requests; they now return
  an empty container and log a warning.
- **docs**: `PSYCHROMETRIC_GAMMA` is the 100 kPa value (was "standard
  pressure"); `air_thermal_diffusivity` and `atmospheric_htc` do not use
  ushma (Jürges' formula); BRN shear definition; wet bulb validity range.

### Performance
Pinned A/B: 1.1.0 (with the criterion 0.8 harness and the new benchmarks
added) against 1.1.1, both with all features, `taskset -c 15`, three
interleaved rounds of 2 s measurements, medians. The unpinned full-suite runs
are in `bench-history.csv` (baseline and post-review headers) and agree.
- coupling/apply_coriolis_64x64: 1418 → 1347 ns (−5%) — one `sin_cos` per
  call for the exact rotation
- mesoscale/urban_heat_island: 15 → 14 ns; katabatic_wind 11 → 10 ns
  (parity)
- atmosphere/standard_pressure (5 km): 13 → 14 ns (parity; layer search);
  density_altitude 16 → 16 ns (exact inversion at the cost of the rule of
  thumb); pressure_altitude 13 → 16 ns (+3 ns, searches all eight layers)
- atmosphere/standard_pressure_30km: 6 → 14 ns (+8 ns) — 1.1.0 extended the
  isothermal exponential past 20 km; the 20–32 km layer is a power law
- pressure/altimeter_setting: 5 → 37 ns (+32 ns) — the ISA pressure-altitude
  round trip (two power laws) replaces one exponential;
  sea_level_correction 5 → 6 ns
- moisture/heat_index: 3 → 5 ns; heat_index_low_rh 6 → 9 ns — °F evaluation
  and the Steadman gate; saturation_vapor_pressure 4 → 5 ns and dew_point
  6 → 7 ns (pole / NaN guards)
- wind/beaufort_scale: 1 → 2 ns (NaN guard); severe/derecho_composite 1 → 2 ns
- bridge/absorption_db_km_1khz: 3 → 63 ns (+60 ns) — ISO 9613-1 with seven
  transcendental calls replaces an f² polynomial that was 6–30× wrong.
  Rewriting its `powf` calls as `sqrt`/`cbrt`/`exp` identities measured no
  gain (63 ns), so the plain form was kept.
- bridge/rayleigh_scale_10km: 4 → 14 ns — ISA pressure replaces exp(−h/H)
- thermal/penman_monteith_et0: 13 → 14 ns (parity)
- Unchanged code within ±1 ns (wet bulb, wind chill, Coriolis parameter,
  solar zenith, irradiance, precipitation, SCP).
- New hisab-backed functions (pinned, all features): wind_vector 12 ns,
  geostrophic_wind_vector 1 ns, wet_bulb_psychrometric 190 ns (Newton,
  4–5 iterations), lcl_exact 1.1 µs (bisection), moist_adiabat_1000_500
  5.0 µs and parcel_temperature_500 5.3 µs (RK4, 35 steps),
  extraterrestrial_radiation_daily 70 ns, clear_sky_insolation_daily 6.3 µs
  (120 quadrature points), sounding_cape_cin_41 87 µs,
  cloud_coverage_noise_64x64 0.43 ms (105 ns per cell, 4 octaves),
  wind_turbulence_64x64 0.92 ms; apply_coriolis_64x64 with `DVec2::rotate`
  1333 ns (parity with the explicit rotation).

## [1.1.0]

### Added
- **bridge** — cross-crate primitive-value bridges for pavan (ISA atmosphere, viscosity, wind profile), goonj (speed of sound, absorption), prakash (Rayleigh scale, cloud cover to radiation split), vanaspati (growing conditions, frost risk)
- **integration/soorat** — feature-gated `soorat-compat` module with visualization data structures: `CloudField` (layers with altitude, coverage, type), `WindVectorField` (2D/3D velocity grid), `PrecipitationMap` (intensity grid with type), `AtmosphericSection` (ISA temperature/pressure cross-section)

### Updated
- hisab 1.1.0 -> 1.3.0, ushma 1.0.0 -> 1.2.0, pravash 1.1.0 -> 1.2.0, zerocopy 0.8.47 -> 0.8.48

## [1.0.0] - 2026-03-26

Stable release. All pre-1.0 milestones complete.

### Modules

| Module | Feature | Description |
|--------|---------|-------------|
| **atmosphere** | default | ISA model (0–20 km), AtmosphericState (validated), air density, virtual/potential temperature, pressure/density altitude |
| **pressure** | default | Barometric formula, pressure gradient force, geostrophic wind, sea level correction, altimeter setting |
| **moisture** | default | Saturation VP (Bolton 1980), dew point, mixing ratio, humidity, heat index (NWS), wet bulb (Stull) |
| **cloud** | default | 10 CloudType variants with Display, cloud base altitude, LCL, precipitation classification |
| **wind** | default | Coriolis, wind chill (NWS), Beaufort scale, thermal wind shear, wind direction/speed from u/v, log wind profile |
| **stability** | default | Dry/moist adiabatic lapse rates, CAPE, CIN, lifted index, K-index, Total Totals, Brunt-Väisälä, StabilityClass |
| **precipitation** | default | Rain rate (Cb/Ns/St + CAPE), 7 PrecipitationType variants, WMO intensity, accumulation, snow SLR, freezing level |
| **radiation** | default | Solar geometry (declination, zenith, hour angle), clear-sky + cloud irradiance (Kasten & Czeplak), longwave, net radiation, DTR, equilibrium temperature, day length, sunrise/sunset |
| **mesoscale** | default | Sea/land breeze, katabatic/anabatic winds, valley wind phase, UHI (Oke 1973), canyon SVF |
| **severe** | default | SCP (Thompson 2003), STP (Thompson 2012), DCP (Evans & Doswell), BRN, EHI, 6-tier ThreatLevel |
| **coupling** | `fluids` | Pravash integration: atmospheric grid, Coriolis/PGF forcing, flood from rainfall, wind field extraction |
| **thermal** | `thermo` | Ushma integration: surface energy balance, Penman-Monteith ET₀, sensible/latent/ground heat flux, radiative cooling |

### Science Accuracy (P-1 hardening)
- R_AIR corrected to ICAO precise value (287.052_87 J/(kg·K))
- Magnus-Tetens unified to Bolton (1980): a=17.67, b=243.5, e₀=611.2 Pa
- Heat index: full NWS Rothfusz regression with low/high humidity adjustments
- SCP/STP normalizations corrected to SPC conventions (Thompson et al.)
- Stability tolerance narrowed from 0.001 to 0.0003 °C/m
- DTR mixing layer corrected from 100m to 1000m
- Hail detection: surface wet-bulb guard removed (warm-season hail)
- Stratus added to precipitation-producing clouds
- ISA valid range documented (0–20 km)

### Stats
- 266 tests (259 unit + 7 integration), zero clippy warnings
- 27 Criterion benchmarks with CSV history
- 96.40% line coverage, 99.36% function coverage (cargo-llvm-cov)
- Zero unwrap/panic in library code
- API: `#[non_exhaustive]` on enums, `#[must_use]` on pure functions, `#[inline]` on hot paths

## [0.1.0] - 2026-03-25

Initial scaffold with real meteorology implementations.

### Modules
- **atmosphere** — ISA standard model, dew point, air density, AtmosphericState
- **pressure** — barometric formula, pressure gradient, geostrophic wind, sea level correction
- **moisture** — saturation VP (Magnus-Tetens), mixing ratio, humidity, heat index, wet bulb
- **cloud** — 10 CloudType variants, cloud base altitude, LCL
- **wind** — Coriolis, wind chill (NWS), Beaufort scale, thermal wind shear
- **stability** — lapse rates, CAPE, lifted index, K-index, StabilityClass
