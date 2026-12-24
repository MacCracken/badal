# Where 1.1.1 and the exact values differ

The Rust crate, badal 1.1.1, says which features the library has. Where its result and the accurate one differ, the accurate one
wins ([ADR 003](../adr/003-accuracy-over-parity.md)). This page lists each conflict with both values.

Of the 108 functions of the crate that the oracle samples, 9 were within 1 ulp of the exact value at every one of some 3,000 inputs
each, edges and NaNs among them, and 99 were not. The tables have at least one call for each of the 99. In most of them the difference is in the last places and matters to nobody; the
first four tables are the ones to read.

- **1.1.1** is what the crate returned, run from `rust-old/` on x86_64.
- **Exact** is the documented formula worked out in 500-bit arithmetic (MPFR) at those same f64 arguments, cut to 20 digits, or the
  answer that the cited source or the guard's own rule gives. The Cyrius library returns the f64 (or f32) nearest to it in every
  row: `tests/truth.tcyr` replays them all on each run of the tests.
- **ulps** is the crate's error in units in the last place. It is blank where an f64 holds the exact value and the crate missed it,
  and where the answers differ in kind.

A function that returns several values has a row for each one that differs.

<!-- tables: written by scripts/oracle/conflicts.py -->

### Another answer: a limit, a guard or a refusal

| Call | 1.1.1 | Exact | ulps | Cause |
|---|---|---|---|---|
| `wind_chill(-10, 4.8)` | -12.804807301550348 | -10 |  | the National Weather Service, whose formula it is, defines it for winds above 3 mph, which is 4.828032 km/h; 1.1.1 starts at 4.8 |
| `lifting_condensation_level_exact(20, -243.5, 100000)` | 1000.0000000003517 | ComputationError |  | the dew point is at the pole of the vapour formula: no vapour, so no condensation level |
| `parcel_temperature(20, -250, 100000, 50000)` | 240.49623531224415 | ComputationError |  | the same: 1.1.1 lifts a parcel whose dew point is below the pole |
| `lifted_index_from_surface(20, -250, 100000, -20)` | 12.653764687755825 | ComputationError |  | the same |
| `moist_adiabat_temperature(303.15, 4000, 3000)` | 298.34871119401026 | InvalidPressure |  | the pressure is below the air's own saturation vapour pressure, 4,245 Pa; 1.1.1 goes on with a difference of 1 Pa in its place |
| `moist_adiabat_temperature(29.999999999999996, 7.647057827751704e-253, 79999.99999999996)` | 1.6018932218582425e+83 | InvalidPressure |  | the same, met on the way: the air comes to its own saturation vapour pressure at 36.78 K |
| `moist_adiabatic_lapse_rate(283.15, 1000)` | 0.001785042126058074 | 0.0017849800305157689704… | 2.86e+11 | the same guard: the exact answer is the limit for air that is all vapour |
| `moist_adiabatic_lapse_rate(303.15, 4000)` | 0.0019110804505628354 | 0.0019110602021926730222… | 9.34e+10 | the same |
| `barometric_pressure(-1000, 0, 0.01)` | NaN | 0 |  | there is no pressure to begin with; 1.1.1 works out 0 × inf |
| `sea_level_correction(0, 1000, -3.22)` | NaN | 0 |  | the same, through a column whose mean is 0.03 K |
| `wet_bulb_temperature_psychrometric(30, 97, 6800)` | ComputationError | 29.475770729584813 |  | 1.1.1's Newton iteration ends without settling |
| `apply_coriolis(0.785, 1e+18, 10, 2)`, u | 8.189118614806215 | 8.2042438689110863564… | 8.51e+12 | the time is 32 thousand million years: its last place is 128 s, a hundredth of a radian; 2.0.0 refused angles of 2^40 rad or more |
| `apply_coriolis(0.785, 1e+18, 10, 2)`, v | 6.0776916927921185 | 6.0572586653893895988… | 2.3e+13 | the time is 32 thousand million years: its last place is 128 s, a hundredth of a radian; 2.0.0 refused angles of 2^40 rad or more |
| `classify_stability(0.0063, 1)` | neutral | unstable |  | 0.0063 - 0.006 is not under 0.0003, which 1.1.1's subtraction rounds it to |
| `classify_stability(0.0095, 0)` | neutral | stable |  | the same on the other side |
| `standard_temperature(inf)` | NaN | 186.946 |  | above the last layer the temperature is the last layer's; 1.1.1 works out inf × 0 |
| `lifting_condensation_level_exact(50, 50, 5000)` | 5000 | InvalidPressure |  | saturated air whose own vapour pressure is above the pressure: it has no mixing ratio |
| `parcel_temperature(50, 50, 5000, 5000)` | 323.15 | InvalidPressure |  | the same air has no way up |
| `lifted_index_from_surface(50, 50, 5000, -10)` | -360.626352491916 | InvalidPressure |  | and no lifted index |
| `altimeter_setting(0, 0, 288)` | 101325 | 0 |  | no pressure is at an infinite altitude, so the setting is the limit, 0; 1.1.1 takes it for sea level's |
| `altimeter_setting(-5, 0, 288)` | 101325 | NaN |  | no altitude has a negative pressure; 1.1.1 gives sea level's setting |
| `pressure_altitude(0)` | 0 | inf |  | the limit: the standard's pressure comes to 0 only at an infinite height; 1.1.1 gives sea level's 0 m |
| `pressure_altitude(-5)` | 0 | NaN |  | no altitude has a negative pressure; 1.1.1 gives sea level's 0 m |
| `density_altitude(0, 288.15)` | 0 | inf |  | the limit, as for the pressure altitude |
| `density_altitude(-5, 288.15)` | 0 | NaN |  | no altitude has a negative density; 1.1.1 gives sea level's 0 m |
| `density_altitude(101325, -10)` | 0 | NaN |  | the same for a temperature below 0 K |
| `density_altitude(101325, 0)` | 0 | -inf |  | the limit: air at 0 K is without end in density, and the standard's grows without end downwards |
| `density_altitude(0, 0)` | 0 | NaN |  | no pressure and no temperature have no density |
| `potential_temperature(288, 0)` | 0 | inf |  | the limit: from no pressure to 1000 hPa the parcel warms without end |
| `sea_level_correction(95000, 500, -10)` | 95000 | NaN |  | no column has a mean temperature below 0 K; 1.1.1 gives the station's own pressure |
| `sea_level_correction(95000, 100000, -325)` | 95000 | NaN |  | the same at a mean of exactly 0 K |
| `mixing_ratio(101325, 101325)` | 0 | inf |  | the limit: all of the air is vapour; 1.1.1 gives dry air's 0 |
| `mixing_ratio(104771, 101325)` | 0 | NaN |  | no air has more vapour than pressure; 1.1.1 gives dry air's 0 |
| `mixing_ratio(0, 0)` | 0 | NaN |  | there is no air |
| `specific_humidity(100000, 37800)` | 0 | inf |  | the limit: P - 0.378 e is exactly 0; 1.1.1 gives dry air's 0 |
| `specific_humidity(100000, 37799.99999999999)` | 0 | NaN |  | one step below it there is no such air |
| `specific_humidity(200000, 75600)` | 0 | inf |  | the same |
| `specific_humidity(50200.58032870293, 18975.819364249706)` | 0 | inf |  | the same |
| `dew_point(-243.5, 50)`, dew point | NaN | -243.5 |  | the limit at the pole of the vapour formula; 1.1.1 works out -inf/inf |
| `dew_point(-250, 50)`, found | 1 | 0 |  | below the pole there is no vapour, and no dew point |
| `wind_speed(inf, nan)` | inf | NaN |  | a wind with a part that is not known has no speed |
| `wind_chill(1, inf)` | NaN | -inf |  | -inf, as (0.3965 T - 11.37) V^0.16 has it; 1.1.1 works out inf - inf |
| `rain_rate(7, nan)` | 1 | NaN |  | a CAPE that is not known is no CAPE of 0 |
| `rain_rate(3, nan)` | 0 | NaN |  | the same |
| `atmosphere_to_growing_conditions(288.15, 10, nan)`, °C | 15 | 14.999999999999977262… | 12.8 | a sun whose height is not known is no night |
| `atmosphere_to_growing_conditions(288.15, 10, nan)`, sun | 0 | NaN |  | a sun whose height is not known is no night |
| `snow_accumulation(10, nan)` | 8 | NaN |  | a temperature that is not known gives no ratio; 1.1.1 takes the one above -5 °C |
| `precipitation_type(7, 5, nan, 100)` | rain | none |  | the type turns on a wet bulb that is not known: none; 1.1.1 has rain |
| `precipitation_type(7, nan, 5, 100)` | rain | none |  | the same of the surface temperature |
| `wet_bulb_temperature_psychrometric(100, 10, 101325)` | InvalidPressure | 51.577798551121646 |  | hotter than boiling, with vapour far under the pressure: 1.1.1 refuses it |
| `wet_bulb_temperature_psychrometric(150, 5, 101325)` | InvalidPressure | 68.73727237982403 |  | the same |
| `wet_bulb_temperature_psychrometric(200, 1, 101325)` | InvalidPressure | 64.69521233608221 |  | the same |
| `wet_bulb_temperature_psychrometric(1076, 50, 10000000000)` | 1076.0743821002497 | InvalidTemperature |  | past 2501/2.326 °C the latent heat of ASHRAE's balance is negative |
| `extraterrestrial_radiation_daily(2, 1)` | -43.5753100082468 | NaN |  | the latitude, in radians, is past a pole, where there is no day; 1.1.1 works the formula out all the same |
| `clear_sky_insolation_daily(2, 172, 0.75)` | 0 | NaN |  | the same |
| `day_length(2, 0.4)` | 3.0011874776824077 | NaN |  | the same |
| `day_length(0.4, 2)` | 3.0011874776824077 | NaN |  | the same of a declination |
| `sunrise_sunset(-2, 0.4)`, sunrise | 1.5005937388412054 | NaN |  | the same of a latitude |
| `sunrise_sunset(-2, 0.4)`, sunset | 22.499406261158796 | NaN |  | the same of a latitude |
| `sensible_heat_flux(300, 288, nan, 1.225)` | 0 | NaN |  | a wind that is not known is no calm |
| `open_water_evaporation(298.15, 101325, 50, nan)` | 4.117658267043471 | NaN |  | the same |
| `latent_heat_flux(288.15, 101325, 50, 293.15, nan, 1)` | 0 | NaN |  | the same |
| `equilibrium_temperature(-1361, 2)` | 278.32139935840047 | 0 |  | an irradiance below 0 is no light; 1.1.1 multiplies it by 1 - albedo, which is below 0 too |
| `air_mass(5)` | 3.225455128433963 | 37.919608377836325302… | 4.88e+15 | a sun below the horizon is held to it; 1.1.1 holds the angle and takes the cosine of another |
| `air_mass(-1.5)` | 14.0794914149076 | 12.170913770908635731… | 1.07e+15 | the same on the zenith's other side |
| `add_rainfall(10, 44.35, nan, 0.0421)` | 0.48560000000000003 | NaN |  | a depth that is none is not dry ground |
| `penman_monteith_et0(298.15, 101325, 50, 15, 0, nan)` | 4.511815952715459 | NaN |  | a wind that is not known is no calm |

### A constant that is rounded

| Call | 1.1.1 | Exact | ulps | Cause |
|---|---|---|---|---|
| `longwave_emission(1, 288.15)` | 390.9185077690065 | 390.91850778172116194… | 2.24e+05 | 1.1.1 has the Stefan-Boltzmann constant to 10 digits, 5.670374419e-8; it is exactly 2π⁵k⁴/(15h³c²) = 5.67037441918442945…e-8 |
| `equilibrium_temperature(1361, 0.3)` | 254.5781401165717 | 254.57814011450163887… | 7.28e+04 | the same |
| `radiative_cooling(300, 270, 0.9)` | 142.15804450039988 | 142.15804450502359709… | 1.63e+05 | the same, by way of ushma |
| `derecho_composite(3000, 30, 25)` | 13.283922443836317 | 13.283899491064472941… | 1.29e+10 | 1.1.1 has the knot as 0.514444 m/s; it is exactly 1852/3600 |
| `derecho_composite_full(1000, 2500, 20, 15)` | 4.518340967291264 | 4.5183331602260112045… | 8.79e+09 | the same, squared |

### A tolerance or a step

| Call | 1.1.1 | Exact | ulps | Cause |
|---|---|---|---|---|
| `sounding_cape_cin(13 levels from 1000 to 220 hPa, 295.9 K and a dew point of 286.7 K at the lowest)`, CAPE | 10.67613035469485 | 10.680207275581917760… | 2.3e+12 | 1.1.1 follows the parcel and looks for the crossings on a grid of 0.005 in ln P, straight between the grid's points |
| `sounding_cape_cin(13 levels from 1000 to 220 hPa, 295.9 K and a dew point of 286.7 K at the lowest)`, CIN | 218.4909097066016 | 218.48548933007049669… | 1.91e+11 | 1.1.1 follows the parcel and looks for the crossings on a grid of 0.005 in ln P, straight between the grid's points |
| `sounding_cape_cin(13 levels from 1000 to 220 hPa, 295.9 K and a dew point of 286.7 K at the lowest)`, LFC | 58584.93536710973 | 58585.756078276136487… | 1.13e+11 | 1.1.1 follows the parcel and looks for the crossings on a grid of 0.005 in ln P, straight between the grid's points |
| `sounding_cape_cin(13 levels from 1000 to 220 hPa, 295.9 K and a dew point of 286.7 K at the lowest)`, EL | 46331.18603971726 | 46330.852292086977429… | 4.59e+10 | 1.1.1 follows the parcel and looks for the crossings on a grid of 0.005 in ln P, straight between the grid's points |
| `sounding_cape_cin(13 levels from 1000 to 220 hPa, 292.4 K and a dew point of 285.4 K at the lowest)`, CAPE | 5.99219640919412 | 5.9952100598314326601… | 3.39e+12 | the same |
| `sounding_cape_cin(13 levels from 1000 to 220 hPa, 292.4 K and a dew point of 285.4 K at the lowest)`, CIN | 143.75366744398082 | 143.74983791948193036… | 1.35e+11 | the same |
| `sounding_cape_cin(13 levels from 1000 to 220 hPa, 292.4 K and a dew point of 285.4 K at the lowest)`, LFC | 65766.57507455317 | 65766.725331198091980… | 1.03e+10 | the same |
| `sounding_cape_cin(13 levels from 1000 to 220 hPa, 292.4 K and a dew point of 285.4 K at the lowest)`, EL | 54765.65084452229 | 54764.185945525157889… | 2.01e+11 | the same |
| `lifting_condensation_level_exact(30, 20, 100000)`, pressure | 86475.73995852144 | 86475.739957581200495… | 6.46e+04 | 1.1.1 stops looking within 1e-9 of the pressure |
| `lifting_condensation_level_exact(30, 20, 100000)`, temperature | 290.8258588331644 | 290.82585883226117917… | 1.59e+04 | 1.1.1 stops looking within 1e-9 of the pressure |
| `lifting_condensation_level_exact(30, 20, 100000)`, height | 1262.996219164524 | 1262.9962192570872754… | 4.07e+05 | 1.1.1 stops looking within 1e-9 of the pressure |
| `lifting_condensation_level_exact(20, 19.99, 100000)`, pressure | 99985.20674897009 | 99985.206747773769940… | 8.22e+04 | the same, on air close to saturation |
| `lifting_condensation_level_exact(20, 19.99, 100000)`, temperature | 293.13761282405153 | 293.13761282304971792… | 1.76e+04 | the same, on air close to saturation |
| `lifting_condensation_level_exact(20, 19.99, 100000)`, height | 1.269456116838016 | 1.2694562195075264251… | 4.62e+08 | the same, on air close to saturation |
| `lifting_condensation_level_exact(20, 19.999999999, 100000)`, pressure | 99999.99999711872 | 99999.999998520573936… | 9.63e+04 | the same, on air closer still |
| `lifting_condensation_level_exact(20, 19.999999999, 100000)`, temperature | 293.1499999975875 | 293.14999999876126332… | 2.06e+04 | the same, on air closer still |
| `lifting_condensation_level_exact(20, 19.999999999, 100000)`, height | 2.472357020563506e-07 | 1.2694756699873848420…e-07 | 4.54e+15 | the same, on air closer still |
| `moist_adiabat_temperature(293.15, 100000, 50000)` | 264.6841903194594 | 264.68419030792354496… | 2.03e+05 | 1.1.1 goes in Runge-Kutta steps of 0.02 in ln P |
| `moist_adiabat_temperature(45.96784405592458, 99999.99999999997, 6.784710177781264e+32)` | 3521691952.3997335 | 3521691952.9254501818… | 1.1e+06 | the same, on air that starts with almost no vapour |
| `moist_adiabat_temperature(303.15, 50000, 4000)` | 236.03582681723466 | 236.03582680191722852… | 5.39e+05 | the same, over more steps |
| `parcel_temperature(30, 20, 100000, 50000)` | 269.4036202962556 | 269.40362029049625816… | 1.01e+05 | both of these |
| `lifted_index_from_surface(16.6, 7.3, 98000, -22.2)` | 0.004419735232108479 | 0.0044197619701125891424… | 3.08e+10 | both of these, in a difference of two temperatures |
| `wet_bulb_temperature_psychrometric(30, 50, 101325)` | 22.012497255797303 | 22.012497255797297668… | 1.53 | 1.1.1 stops within 1e-12 °C |
| `clear_sky_insolation_daily(0.785, 172, 0.75)` | 26.959528679776174 | 26.959528679684160156… | 2.59e+04 | 1.1.1 adds up 24 pieces of a 5-point rule |

### Digits lost near a special point

| Call | 1.1.1 | Exact | ulps | Cause |
|---|---|---|---|---|
| `solar_zenith_angle(0.4, 0.3999, 0)` | 9.999999973779312e-05 | 0.00010000000000004449773… |  | the sun is almost overhead, where the arc cosine of a rounded cosine keeps half the digits |
| `solar_zenith_angle(0.4, -0.4, 3.1415)` | 3.1415073139826295 | 3.1415073139822851386… | 775 | the same almost underfoot |
| `sunrise_sunset(1.1616, 0.4091)`, sunrise | 0.0877525208888752 | 0.087752520888900334356… | 1.81e+03 | the sun barely sets, and the same goes for the hour angle's arc cosine |
| `sunrise_sunset(1.1616, 0.4091)`, sunset | 23.912247479111123 | 23.912247479111099665… | 6.58 | the sun barely sets, and the same goes for the hour angle's arc cosine |
| `day_length(1.1616, -0.4091)` | 0.17550504177775256 | 0.17550504177780066871… | 1.73e+03 | the sun barely rises |
| `pressure_altitude(101324.99999999997)` | 8.745141363201233e-12 | 2.4226650887674603630…e-12 | 1.57e+16 | one step of an f64 under sea level's pressure: a ratio near 1, less 1 |
| `radiative_cooling(300, 299.9999, 0.9)` | 0.0005511601178157025 | 0.00055116011782623858421… | 9.72e+04 | a difference of two fourth powers |
| `atmospheric_state_new(273.1, 26700, 61, 900)`, °C | -0.049999999999954525 | -0.049999999999977262632… | 3.28e+03 | the temperature in °C: 1.1.1 subtracts the f64 nearest 273.15 |
| `surface_energy_balance(220, 0.06, 2.8)`, residual | 7.105427357601002e-15 | 0 |  | the residual of a balance that closes: rounding is all it held |
| `open_water_evaporation(295.1, 88500, 100, 0.3)` | 1.3416823207990091e-15 | 0 |  | the air is saturated, so nothing evaporates |
| `atmosphere_to_growing_conditions(288.15, 10, 180)`, °C | 15 | 14.999999999999977262… | 12.8 | the sun at 180° gives no light; 1.1.1 has the sine of the f64 nearest π |
| `atmosphere_to_growing_conditions(288.15, 10, 180)`, sun | 1.1667210055476833e-13 | 0 |  | the sun at 180° gives no light; 1.1.1 has the sine of the f64 nearest π |
| `valley_wind_phase(9)` | -6.123233995736766e-17 | 0 |  | the turn of the wind, which is 0; the same |
| `wind_vector(10, 270)`, v | 1.8369701987210296e-15 | 0 |  | a west wind has no northward part; the same |
| `wind_vector_field_add_turbulence(-13500, 9000, 1200, 1.4, 13.4, 0, 0.4, 1500, 45)`, u, 1st | 0.00438976288 | 0.0043898028275504655782… | 85.8 | the gust undoes the wind, and 1.1.1 rounds the gust to an f32 first |
| `wind_vector_field_add_turbulence(-13500, 9000, 1200, 1.4, 13.4, 0, 0.4, 1500, 45)`, u, last | 0.145827293 | 0.14582724686940830786… | 3.12 | the gust undoes the wind, and 1.1.1 rounds the gust to an f32 first |
| `atmospheric_section_isa(57000, 24)`, temperature, top | 253.849991 | 253.85 | 0.6 | 1.1.1 rounds each level's height to an f32, and then works out the air there |
| `atmospheric_section_isa(57000, 24)`, pressure, top | 30.6272068 | 30.627223534411175889… | 8.77 | 1.1.1 rounds each level's height to an f32, and then works out the air there |
| `cloud_coverage_map_from_noise(1e+30, -30000, 50000, 0.6, 50, 42)`, cell 0 | 0.600034952 | 0.73279363678718549140… | 2.23e+06 | the map lies so far out that 1.1.1's position is off by whole patches |
| `cloud_coverage_map_from_noise(1e+30, -30000, 50000, 0.6, 50, 42)`, cell 1 | 0.600034952 | 0.28028194014284583869… | 1.07e+07 | the map lies so far out that 1.1.1's position is off by whole patches |
| `cloud_coverage_map_from_noise(1e+30, -30000, 50000, 0.6, 50, 42)`, cell 2 | 0.600034952 | 0.68303911284580843547… | 1.39e+06 | the map lies so far out that 1.1.1's position is off by whole patches |
| `cloud_coverage_map_from_noise(1e+30, -30000, 50000, 0.6, 50, 42)`, cell 3 | 0.599967003 | 0.82409942698906006682… | 3.76e+06 | the map lies so far out that 1.1.1's position is off by whole patches |
| `cloud_coverage_map_from_noise(1e+30, -30000, 50000, 0.6, 50, 42)`, cell 4 | 0.599967003 | 0.38953475013074569957… | 7.06e+06 | the map lies so far out that 1.1.1's position is off by whole patches |

### Rounding at each step

| Call | 1.1.1 | Exact | ulps |
|---|---|---|---|
| `air_density(34300, 266.1)` | 0.44904240178522276 | 0.44904240178522266385… | 1.65 |
| `air_mass(1.55)` | 24.708807700979456 | 24.708807700979479544… | 6.63 |
| `air_thermal_diffusivity(1.15)` | 2.2496214579277523e-05 | 2.2496214579277527153…e-05 | 1.21 |
| `altimeter_setting(97200, 0, 286)` | 97200.00000000001 | 97200 |  |
| `altitude_to_isa(66500)`, temperature | 227.24999999999997 | 227.25 |  |
| `altitude_to_rayleigh_scale(24000)` | 0.02892163691995749 | 0.028921636919957399190… | 26 |
| `altitude_to_viscosity(67000)` | 1.4716526359452912e-05 | 1.4716526359452917952…e-05 | 3.54 |
| `apply_coriolis(-0.67, 2773, 7.6, 29.8)`, u | -0.04395024411410109 | -0.043950244114100317156… | 111 |
| `apply_pressure_gradient(91300, 97300, 97200, 93600, 1, 600, 3.7, 12.6, 20.3)`, u | -5.9 | -5.9000000000000012434… |  |
| `atmosphere_to_absorption_db_km(-23.3, 59, 1300)` | 7.937500898024089 | 7.9375008980241691203… | 90.4 |
| `atmosphere_to_speed_of_sound(3.2, 93)` | 334.39240000000007 | 334.39240000000000010… | 1.16 |
| `atmospheric_htc(6, 21.9)` | 28.499999999999996 | 28.5 |  |
| `barometric_pressure(8900, 90700, 293.3)` | 32165.564003540858 | 32165.564003540868116… | 2.83 |
| `brunt_vaisala_squared(244.2, 0.003)` | 0.00012047481572481571 | 0.00012047481572481573293… | 1.68 |
| `bulk_richardson_number(4100, 32.6)` | 7.715758967217434 | 7.7157589672174331787… | 1.22 |
| `canyon_temperature_excess(7, 0.9)` | 7.700000000000001 | 7.6999999999999998445… | 1.38 |
| `cape_simple(261.1, 256.1, 5100)` | 976.452850449043 | 976.45285044904325575… | 2.14 |
| `cin_simple(242.5, 250, 200)` | 58.839899999999986 | 58.8399 | 1.99 |
| `clear_sky_irradiance(0.28, 0.76)` | 994.0773031711288 | 994.07730317112904169… | 1.71 |
| `cloud_base_altitude(33.3, 0.7)` | 4074.999999999999 | 4074.9999999999996502… | 1.23 |
| `cloud_cover_to_radiation_split(0.36)`, diffuse | 0.3752310536044363 | 0.37523105360443621850… | 1.75 |
| `coriolis_parameter(0.77)` | 0.00010152596431246254 | 0.00010152596431246255276… | 1.11 |
| `day_length(0.9, -0.38)` | 7.970652359066205 | 7.9706523590662029334… | 1.9 |
| `density_altitude(86000, 244.6)` | 1.3428735708377926 | 1.3428735708305460350… | 3.26e+04 |
| `dew_point(29.6, 100)`, dew point | 29.599999999999998 | 29.600000000000001421… |  |
| `diurnal_temperature_range(580, 0.6)` | 7.12324093816631 | 7.1232409381663114136… | 1.61 |
| `extraterrestrial_radiation_daily(-1.07, 210)` | 3.8202057140448726 | 3.8202057140448664146… | 14 |
| `frost_risk(-1.9, 137)` | 0.061250000000000006 | 0.061249999999999998889… |  |
| `geostrophic_wind(0.0077, -0, 0.96, 0.00013)`, v | 61.69871794871795 | 61.698717948717958385… | 1.33 |
| `geostrophic_wind_speed(0.0039, 0.91, 7e-05)` | 61.22448979591836 | 61.224489795918367808… | 1.25 |
| `grid_config(310.2, 87400)` | 0.030420972947445765 | 0.030420972947445772940… | 2.23 |
| `ground_heat_flux(285.9, 230.4, 2.5, 2.5)` | 55.49999999999998 | 55.499999999999971578… |  |
| `heat_index(34, 96)` | 62.58740645377821 | 62.587406453777777777… | 60.5 |
| `hour_angle(1.3)` | -2.8012534494508983 | -2.8012534494508989593… | 1.55 |
| `k_index(14.9, -20.5, 12.4, 8, -17.5)` | 22.299999999999997 | 22.300000000000000710… |  |
| `katabatic_wind(0.09, 800, 8.3, 300.6)` | 6.24011960506405 | 6.2401196050640518803… | 1.68 |
| `latent_heat_flux(242.8, 103300, 59, 237.4, 28.7, 0.7)` | 0.11312786601041681 | 0.11312786601040944586… | 531 |
| `log_wind_profile(4.8, 10, 140, 0.08)` | 7.423581621112895 | 7.4235816211128967084… | 2.06 |
| `mixing_ratio(3900, 90100)` | 0.028141531322505804 | 0.028141531322505800464… | 1.07 |
| `moist_adiabatic_lapse_rate(280.9, 38300)` | 0.003763184662165293 | 0.0037631846621652975815… | 11 |
| `net_radiation(160, 0.31, 215, 320)` | 5.399999999999977 | 5.4000000000000003552… |  |
| `penman_monteith_et0(233.7, 97600, 86, 24.1, 2.4, 5.1)` | 0.12224624671123975 | 0.12224624671123946302… | 20.7 |
| `potential_temperature(234.8, 91500)` | 240.83365834082198 | 240.83365834082194236… | 1.46 |
| `pressure_altitude(101300)` | 2.0812613797890944 | 2.0812613797922418889… | 7.09e+03 |
| `relative_humidity(550, 2000)` | 27.500000000000004 | 27.5 |  |
| `saturation_vapor_pressure(39.4)` | 7160.659966455797 | 7160.6599664557919573… | 5.63 |
| `sea_breeze_penetration_km(8.2, 4.3)` | 63.468 | 63.467999999999991878… | 1.64 |
| `sea_land_breeze(298.4, 283.3, 1900)` | 31.102197716041662 | 31.102197716041667738… | 1.66 |
| `sea_level_correction(101400, 1700, 245.8)` | 127760.60350759258 | 127760.60350759255599… | 1.35 |
| `sensible_heat_flux(289.6, 241.3, 20.9, 1.19)` | 3621.8269395000016 | 3621.8269395000004440… | 2.48 |
| `significant_tornado(4500, 12.5, 440, 300)` | 5.499999999999999 | 5.5 |  |
| `snow_accumulation(10.3, -17)` | 15.45 | 15.450000000000001065… |  |
| `solar_declination(264)` | -0.001760599794980055 | -0.0017605997949801849898… | 600 |
| `solar_zenith_angle(0.19, 0.28, 0.01)` | 0.09052349715045525 | 0.090523497150454357859… | 64.6 |
| `specific_humidity(2200, 89400)` | 0.015450205716711607 | 0.015450205716711603687… | 1.66 |
| `standard_density(22500)` | 0.05880891586745546 | 0.058808915867455688934… | 33.3 |
| `standard_pressure(47000)` | 110.90577336731036 | 110.90577336730986426… | 34.9 |
| `standard_temperature(7100)` | 241.99999999999997 | 242 |  |
| `sunrise_sunset(1, 0.38)`, sunrise | 3.4356080997555427 | 3.4356080997555445082… | 4.05 |
| `supercell_composite(4400, 12.1, 110)` | 5.856400000000001 | 5.8563999999999998280… |  |
| `thermal_wind(-1e-06, -1.5e-05, 8e-05, 232.2)`, u | 7.918806524547801 | 7.9188065245478035581… | 3.15 |
| `thermal_wind_shear(1.8e-05, 8e-05)` | 7.880343749999998 | 7.8803437499999995550… | 1.77 |
| `total_totals(12, -20.7, 9)` | 62.400000000000006 | 62.399999999999998578… |  |
| `urban_heat_island(2660000, 7.1, 0.6)` | 0.9697990442976892 | 0.96979904429768868401… | 4.2 |
| `virtual_temperature(235.1, 0.002)` | 235.38588160000003 | 235.38588159999999431… | 1.37 |
| `wet_bulb_temperature(3.6, 56)` | -0.004361577965521057 | -0.0043615779655202640436… | 915 |
| `wet_bulb_temperature_psychrometric(10.1, 15, 88600)` | 1.4442881680184894 | 1.4442881680180786475… | 1.85e+03 |
| `wind_chill(7, 84)` | 0.00804493064169165 | 0.0080449306416898013677… | 1.07e+03 |
| `wind_direction(-15, 11.2)` | 126.74747095286394 | 126.74747095286391439… | 1.46 |
| `wind_vector(4, 60)`, v | -2.0000000000000004 | -2 |  |
| `add_rainfall(85.8610137095719, 1, -0.1, -0.7122456483465226)` | -0.014138986290428104 | -0.014138986290428098735… | 3.26 |
| `cloud_attenuated_irradiance(1000, 0.9224012203848421)` | 430.11291152145594 | 430.11291152145588014… | 1.09 |
| `energy_helicity_index(1500, 201.00471983988356)` | 1.8844192484989086 | 1.8844192484989084057… |  |
| `flood_from_rainfall(5, 8.040876799012597)` | 0.04020438399506298 | 0.040204383995062986656… |  |
| `geometric_altitude(1597.336921574908)` | 1597.7384034829884 | 1597.7384034829885904… | 1.01 |
| `geopotential_altitude(13999.6)` | 13968.836224895798 | 13968.836224895796245… | 1.13 |

<!-- end of the tables -->

## Not in the tables

**A NaN argument.** The crate takes some for an ordinary number. The first table has a call of most of these; this is where it does:

| Call | 1.1.1 | badal |
|---|---|---|
| `open_water_evaporation`, `penman_monteith_et0`, `sensible_heat_flux`, `latent_heat_flux` with a NaN wind | calm air: 4.12 mm for 25 °C, 1013.25 hPa and 50 %; 3.01 mm for the same and 10 MJ/m²; 0 and 0 W/m² | NaN |
| `rain_rate` of a cumulonimbus, or of a nimbostratus, with a NaN CAPE | 0, or 1 mm/h | NaN |
| `snow_liquid_ratio` and `snow_accumulation` for a NaN temperature | a ratio of 8 | NaN |
| `precipitation_type` where the answer turns on a NaN | rain, drizzle or snow | none |
| `atmosphere_to_growing_conditions` for a NaN height of the sun | no light | NaN |
| `urban_heat_island` for a NaN wind | calm air's | NaN |
| `supercell_composite`, `significant_tornado` for a NaN shear | that of the strongest | NaN |
| `wind_speed` of an infinite component and a NaN | +∞ | NaN |

**Reading JSON.** serde_json rounds a number to an f64 and that to the f32 of a render record; badal takes the f32 nearest to the number.
`7.038531e-26`, the shortest text of the f32 0x15AE43FD, is read by 1.1.1 as 0x15AE43FE; `7.006492321624086e-46` as 0 and not 1e-45;
`3.4028235677973366e38` as an infinity and not 3.4028235e38. A document whose unknown field has half a surrogate pair, a byte that is not UTF-8
or 128 levels of nesting is read by 1.1.1 and refused by badal, whose parser is bayan's.

**The text of an error.** The kind is in 1.1.1's words, the reason after it often is not. 30 °C over a dew point of 20 °C at 1000 Pa: "invalid
pressure: 1000 Pa is below the vapor pressure 2336.947123406443 Pa" in 1.1.1, "invalid pressure: 1000 Pa is not above the vapor pressure
2336.9471234064426 Pa" here.

## hisab and the limit

The crate solves its roots, its adiabat and its integrals with hisab. hisab 3.6.0 works in f64 and stops at an f64 tolerance, so no
result that passes through one of its solvers can be held to 1 ulp: the crate's 1.262996219164524 km against 1.262996219257087… km
for a condensation level is that. The two rules, "use hisab" and "one limit for every function", conflict there, and the limit
won. hisab keeps the vectors and the noise. What it would need to take the solvers back is in
[upstream-gaps.md](upstream-gaps.md), and the reasoning in [ADR 005](../adr/005-hisab-as-the-math-layer.md).

## Conflicts in the crate's documents

These are statements, not results. The Cyrius library's documents have the right-hand column.

| Where | 1.1.1 says | What holds |
|---|---|---|
| math.md, table of the ISA's layers | base pressures of 22 632.06, 5 474.889, 868.0187, 110.9063, 66.93887, 3.956420 and 0.3733836 Pa with R = 287.05287 | with that R they are 22 632.040, 5 474.877, 868.0158, 110.9058, 66.93853, 3.956392 and 0.3733803 Pa. The printed ones are the same chain with the US Standard Atmosphere 1976's R*/M₀ = 8314.32/28.9644 = 287.05307; that standard's tables have five digits, 226.32 and 54.748 mb for the first two |
| math.md, altimeter setting | agrees with the Weather Service's formula within 0.03 hPa | the formula as printed first takes 0.3 hPa off the station's pressure, and is then lower: at a QNH of 1013.25 hPa by 0.30 hPa at sea level, 0.27 at 1700 m and 0.25 at 3000 to 4000 m |
| math.md, Beaufort | the bounds are 0.836 (B + ½)^1.5 rounded to 0.1 | that rounded up, and with force B's own bound at B − ½: force 2 starts at 1.6 m/s, where the formula gives 1.536. The bounds used are those printed in WMO-No. 8, table 5.1 |
| bridge.rs, absorption of sound | ISO 9613-1 is good to ±10 % from 10 to 100 % relative humidity | the standard gives ±10 % for a molar concentration of water vapour of 0.05 to 5 %, whatever the relative humidity, ±20 % for 0.005 to 0.05 % and over 5 %, and ±50 % for less |
| math.md, solar declination | good to ±1° | up to 1.08° at noon UT in 2021 to 2028 |
| math.md, supercell composite and energy-helicity index | SCP > 4: significant supercells; EHI > 2: significant tornado likely | no source says so. In Thompson et al. (2003) SCP over 1 favors supercells, and 4 is a mean, of another scaling; the Weather Service has supercell tornadoes more likely from an EHI of 2.5, and strong ones possible from 3 |
| math.md, heat index | within 1 °F of the Weather Service's chart | but for three cells at 80 and 82 °F and 95 to 100 %, where the chart leaves out the adjustment for damp air |
| math.md, exact condensation level | within 0.03 K of Bolton's T_L | for a spread of up to 20 °C from 0 °C up; 0.17 K at −35/−75 °C |
| moisture.rs, heat index | the 40 °F cut-off is on the Weather Prediction Center's page of the equation | it is in the script of the Center's calculator; the page has none. The cut-off is kept: Steadman's formula is not meant for the cold |
