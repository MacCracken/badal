# What it costs: 1.1.1 in Rust and 2.0.1 in Cyrius

Accuracy was the goal and slower was accepted ([ADR 004](adr/004-triple-double-evaluation.md)). The crate works each formula once in f64s; the
library works it in triple-double and rounds it once, and where the crate stops an iteration at a tolerance the library goes on to the end.

- **1.1.1** is criterion's figure from the crate's last recorded run (`rust-old/bench-history.csv`, `2026-12-15T07:49:53Z b182849-dirty 1.1.1 hisab integration (default features)`).
- **2.0.1** is the least window of `tests/speed.bcyr` over the runs of its label in [bench-history.csv](bench-history.csv), x86_64 Linux, on a
  machine that was doing other work. `scripts/bench-history.sh X.Y.Z` adds a run of release X.Y.Z and writes the table;
  without a version it only adds its lines.

The inputs are the same. A dash is a bench behind a feature that the crate's last run left out. Speed is recorded, not gated.

| Bench | 1.1.1 | 2.0.1 |
|---|---:|---:|
| atmosphere/standard_temperature | < 1 ns | 258 ns |
| atmosphere/standard_pressure | 14 ns | 3.15 µs |
| atmosphere/standard_pressure_30km | 14 ns | 3.17 µs |
| atmosphere/standard_density | 15 ns | 3.68 µs |
| atmosphere/air_density | 1 ns | 351 ns |
| atmosphere/pressure_altitude | 16 ns | 3.28 µs |
| atmosphere/density_altitude | 16 ns | 3.67 µs |
| pressure/barometric_pressure | 5 ns | 1.56 µs |
| pressure/altimeter_setting | 38 ns | 6.46 µs |
| pressure/sea_level_correction | 6 ns | 1.93 µs |
| pressure/geostrophic_wind_vector | 1 ns | 605 ns |
| moisture/saturation_vapor_pressure | 5 ns | 1.52 µs |
| moisture/dew_point | 7 ns | 2.39 µs |
| moisture/heat_index | 5 ns | 2.59 µs |
| moisture/heat_index_low_rh | 9 ns | 3.42 µs |
| moisture/wet_bulb_temperature | 50 ns | 6.74 µs |
| moisture/wet_bulb_psychrometric | 191 ns | 30.1 µs |
| wind/coriolis_parameter | 8 ns | 1.7 µs |
| wind/wind_chill | 12 ns | 2.97 µs |
| wind/beaufort_scale | 2 ns | 15 ns |
| wind/wind_direction | 14 ns | 1.67 µs |
| wind/wind_vector | 13 ns | 1.92 µs |
| cloud/cloud_base_altitude | < 1 ns | 124 ns |
| cloud/lcl_exact | 1.18 µs | 19.7 µs |
| precipitation/rain_rate | 3 ns | 544 ns |
| precipitation/precipitation_type | 3 ns | 553 ns |
| precipitation/freezing_level | 1 ns | 282 ns |
| precipitation/classify_intensity | < 1 ns | 10 ns |
| stability/classify_stability | 1 ns | 77 ns |
| stability/cape_simple | 1 ns | 465 ns |
| stability/moist_adiabatic_lapse_rate | 12 ns | 2.81 µs |
| stability/moist_adiabat_1000_500 | 4.62 µs | 4.22 ms |
| stability/parcel_temperature_500 | 4.86 µs | 3.29 ms |
| stability/sounding_cape_cin_41 | 85.7 µs | 13.5 ms |
| radiation/solar_zenith_angle | 31 ns | 11.1 µs |
| radiation/clear_sky_irradiance | 7 ns | 1.68 µs |
| radiation/longwave_emission | < 1 ns | 382 ns |
| radiation/equilibrium_temperature | 13 ns | 887 ns |
| radiation/extraterrestrial_radiation_daily | 70 ns | 14.4 µs |
| radiation/clear_sky_insolation_daily | 6.34 µs | 3.5 ms |
| mesoscale/sea_land_breeze | 3 ns | 865 ns |
| mesoscale/katabatic_wind | 11 ns | 2.33 µs |
| mesoscale/urban_heat_island | 14 ns | 3.47 µs |
| severe/supercell_composite | 2 ns | 442 ns |
| severe/significant_tornado | 4 ns | 581 ns |
| severe/derecho_composite | 2 ns | 564 ns |
| severe/derecho_composite_full | 2 ns | 562 ns |
| bridge/absorption_db_km_1khz | 65 ns | 14.9 µs |
| bridge/rayleigh_scale_10km | 15 ns | 3.4 µs |
| bridge/cloud_cover_radiation_split | 1 ns | 859 ns |
| thermal/penman_monteith_et0 | — | 4.63 µs |
| coupling/apply_coriolis_64x64 | — | 1.78 ms |
| soorat/cloud_coverage_noise_64x64 | — | 4.87 ms |
| soorat/wind_turbulence_64x64 | — | 13.8 ms |
