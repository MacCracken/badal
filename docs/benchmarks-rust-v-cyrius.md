# What it costs: 1.1.1 in Rust and 2.2.0 in Cyrius

Accuracy was the goal and slower was accepted ([ADR 004](adr/004-triple-double-evaluation.md)). The crate works each formula once in f64s; the
library works it in triple-double and rounds it once, and where the crate stops an iteration at a tolerance the library goes on to the end.

- **1.1.1** is criterion's figure from the crate's last recorded run (`rust-old/bench-history.csv`, `2026-12-15T07:49:53Z b182849-dirty 1.1.1 hisab integration (default features)`).
- **2.2.0** is the least window of `tests/speed.bcyr` over the runs of its label in [bench-history.csv](bench-history.csv), x86_64 Linux, on a
  machine that was doing other work. `scripts/bench-history.sh X.Y.Z` adds a run of release X.Y.Z and writes the table;
  without a version it only adds its lines.

The inputs are the same. A dash is a bench that the crate's last run has no figure for: behind a feature that it left out, or of a function that is new in Cyrius. Speed is recorded, not gated.

| Bench | 1.1.1 | 2.2.0 |
|---|---:|---:|
| atmosphere/standard_temperature | < 1 ns | 273 ns |
| atmosphere/standard_pressure | 14 ns | 3.37 µs |
| atmosphere/standard_pressure_30km | 14 ns | 3.4 µs |
| atmosphere/standard_density | 15 ns | 3.97 µs |
| atmosphere/air_density | 1 ns | 379 ns |
| atmosphere/pressure_altitude | 16 ns | 3.53 µs |
| atmosphere/density_altitude | 16 ns | 3.92 µs |
| atmosphere/moist_virtual_temperature | — | 723 ns |
| pressure/barometric_pressure | 5 ns | 1.68 µs |
| pressure/altimeter_setting | 38 ns | 6.95 µs |
| pressure/sea_level_correction | 6 ns | 2.09 µs |
| pressure/moist_sea_level_correction | — | 2.18 µs |
| pressure/geostrophic_wind_vector | 1 ns | 660 ns |
| moisture/saturation_vapor_pressure | 5 ns | 1.64 µs |
| moisture/over_water | — | 5.81 µs |
| moisture/over_ice | — | 3.37 µs |
| moisture/frost_point | — | 26.5 µs |
| moisture/dew_point | 7 ns | 2.57 µs |
| moisture/heat_index | 5 ns | 2.8 µs |
| moisture/heat_index_low_rh | 9 ns | 3.7 µs |
| moisture/wet_bulb_temperature | 50 ns | 7.29 µs |
| moisture/wet_bulb_psychrometric | 191 ns | 32.5 µs |
| wind/coriolis_parameter | 8 ns | 1.82 µs |
| wind/wind_chill | 12 ns | 3.21 µs |
| wind/beaufort_scale | 2 ns | 16 ns |
| wind/wind_direction | 14 ns | 1.79 µs |
| wind/wind_vector | 13 ns | 2.07 µs |
| cloud/cloud_base_altitude | < 1 ns | 135 ns |
| cloud/lcl_exact | 1.18 µs | 21.2 µs |
| cloud/moist_condensation_level | — | 22 µs |
| precipitation/rain_rate | 3 ns | 590 ns |
| precipitation/precipitation_type | 3 ns | 600 ns |
| precipitation/freezing_level | 1 ns | 306 ns |
| precipitation/classify_intensity | < 1 ns | 11 ns |
| stability/classify_stability | 1 ns | 83 ns |
| stability/cape_simple | 1 ns | 500 ns |
| stability/moist_adiabatic_lapse_rate | 12 ns | 3.01 µs |
| stability/moist_adiabat_1000_500 | 4.62 µs | 4.59 ms |
| stability/parcel_temperature_500 | 4.86 µs | 3.59 ms |
| stability/sounding_cape_cin_41 | 85.7 µs | 14.7 ms |
| radiation/solar_zenith_angle | 31 ns | 12 µs |
| radiation/clear_sky_irradiance | 7 ns | 1.81 µs |
| radiation/longwave_emission | < 1 ns | 411 ns |
| radiation/equilibrium_temperature | 13 ns | 960 ns |
| radiation/extraterrestrial_radiation_daily | 70 ns | 15.2 µs |
| radiation/clear_sky_insolation_daily | 6.34 µs | 3.76 ms |
| mesoscale/sea_land_breeze | 3 ns | 941 ns |
| mesoscale/katabatic_wind | 11 ns | 2.51 µs |
| mesoscale/urban_heat_island | 14 ns | 3.72 µs |
| severe/supercell_composite | 2 ns | 480 ns |
| severe/significant_tornado | 4 ns | 629 ns |
| severe/derecho_composite | 2 ns | 608 ns |
| severe/derecho_composite_full | 2 ns | 605 ns |
| bridge/absorption_db_km_1khz | 65 ns | 16.1 µs |
| bridge/rayleigh_scale_10km | 15 ns | 3.67 µs |
| bridge/cloud_cover_radiation_split | 1 ns | 924 ns |
| thermal/penman_monteith_et0 | — | 5.01 µs |
| radiation/sky_emissivity | — | 4.98 µs |
| thermal/ground_weather | — | 1.44 µs |
| moisture/moist_density | — | 2.85 µs |
| condition/weather_condition | — | 16 ns |
| bridge/illuminance | — | 8 ns |
| bridge/moist_speed_of_sound | — | 1.51 µs |
| sun/at | — | 11.2 µs |
| sun/position | — | 17 µs |
| sun/irradiance | — | 13.5 µs |
| coupling/apply_coriolis_64x64 | — | 1.93 ms |
| coupling/flood_ground_64x64 | — | 147 µs |
| soorat/cloud_coverage_noise_64x64 | — | 5.2 ms |
| soorat/wind_turbulence_64x64 | — | 14.8 ms |
