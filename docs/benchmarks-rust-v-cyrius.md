# What it costs: 1.1.1 in Rust and 2.1.0 in Cyrius

Accuracy was the goal and slower was accepted ([ADR 004](adr/004-triple-double-evaluation.md)). The crate works each formula once in f64s; the
library works it in triple-double and rounds it once, and where the crate stops an iteration at a tolerance the library goes on to the end.

- **1.1.1** is criterion's figure from the crate's last recorded run (`rust-old/bench-history.csv`, `2026-12-15T07:49:53Z b182849-dirty 1.1.1 hisab integration (default features)`).
- **2.1.0** is the least window of `tests/speed.bcyr` over the runs of its label in [bench-history.csv](bench-history.csv), x86_64 Linux, on a
  machine that was doing other work. `scripts/bench-history.sh X.Y.Z` adds a run of release X.Y.Z and writes the table;
  without a version it only adds its lines.

The inputs are the same. A dash is a bench that the crate's last run has no figure for: behind a feature that it left out, or of a function that is new in Cyrius. Speed is recorded, not gated.

| Bench | 1.1.1 | 2.1.0 |
|---|---:|---:|
| atmosphere/standard_temperature | < 1 ns | 317 ns |
| atmosphere/standard_pressure | 14 ns | 3.93 µs |
| atmosphere/standard_pressure_30km | 14 ns | 3.96 µs |
| atmosphere/standard_density | 15 ns | 4.59 µs |
| atmosphere/air_density | 1 ns | 439 ns |
| atmosphere/pressure_altitude | 16 ns | 4.09 µs |
| atmosphere/density_altitude | 16 ns | 4.59 µs |
| pressure/barometric_pressure | 5 ns | 1.94 µs |
| pressure/altimeter_setting | 38 ns | 8.04 µs |
| pressure/sea_level_correction | 6 ns | 2.42 µs |
| pressure/geostrophic_wind_vector | 1 ns | 761 ns |
| moisture/saturation_vapor_pressure | 5 ns | 1.89 µs |
| moisture/dew_point | 7 ns | 2.98 µs |
| moisture/heat_index | 5 ns | 3.24 µs |
| moisture/heat_index_low_rh | 9 ns | 4.28 µs |
| moisture/wet_bulb_temperature | 50 ns | 8.46 µs |
| moisture/wet_bulb_psychrometric | 191 ns | 37.8 µs |
| wind/coriolis_parameter | 8 ns | 2.11 µs |
| wind/wind_chill | 12 ns | 3.71 µs |
| wind/beaufort_scale | 2 ns | 19 ns |
| wind/wind_direction | 14 ns | 2.08 µs |
| wind/wind_vector | 13 ns | 2.4 µs |
| cloud/cloud_base_altitude | < 1 ns | 157 ns |
| cloud/lcl_exact | 1.18 µs | 24.8 µs |
| precipitation/rain_rate | 3 ns | 682 ns |
| precipitation/precipitation_type | 3 ns | 694 ns |
| precipitation/freezing_level | 1 ns | 354 ns |
| precipitation/classify_intensity | < 1 ns | 12 ns |
| stability/classify_stability | 1 ns | 98 ns |
| stability/cape_simple | 1 ns | 577 ns |
| stability/moist_adiabatic_lapse_rate | 12 ns | 3.48 µs |
| stability/moist_adiabat_1000_500 | 4.62 µs | 5.29 ms |
| stability/parcel_temperature_500 | 4.86 µs | 4.09 ms |
| stability/sounding_cape_cin_41 | 85.7 µs | 17 ms |
| radiation/solar_zenith_angle | 31 ns | 13.8 µs |
| radiation/clear_sky_irradiance | 7 ns | 2.08 µs |
| radiation/longwave_emission | < 1 ns | 471 ns |
| radiation/equilibrium_temperature | 13 ns | 1.11 µs |
| radiation/extraterrestrial_radiation_daily | 70 ns | 17.7 µs |
| radiation/clear_sky_insolation_daily | 6.34 µs | 4.38 ms |
| mesoscale/sea_land_breeze | 3 ns | 1.08 µs |
| mesoscale/katabatic_wind | 11 ns | 2.89 µs |
| mesoscale/urban_heat_island | 14 ns | 4.33 µs |
| severe/supercell_composite | 2 ns | 553 ns |
| severe/significant_tornado | 4 ns | 742 ns |
| severe/derecho_composite | 2 ns | 708 ns |
| severe/derecho_composite_full | 2 ns | 706 ns |
| bridge/absorption_db_km_1khz | 65 ns | 18.7 µs |
| bridge/rayleigh_scale_10km | 15 ns | 4.21 µs |
| bridge/cloud_cover_radiation_split | 1 ns | 1.07 µs |
| thermal/penman_monteith_et0 | — | 5.78 µs |
| radiation/sky_emissivity | — | 5.74 µs |
| thermal/ground_weather | — | 1.69 µs |
| moisture/moist_density | — | 3.3 µs |
| condition/weather_condition | — | 19 ns |
| bridge/illuminance | — | 10 ns |
| sun/at | — | 13.1 µs |
| sun/position | — | 19.8 µs |
| sun/irradiance | — | 15.4 µs |
| coupling/apply_coriolis_64x64 | — | 2.24 ms |
| coupling/flood_ground_64x64 | — | 170 µs |
| soorat/cloud_coverage_noise_64x64 | — | 6.15 ms |
| soorat/wind_turbulence_64x64 | — | 17.3 ms |
