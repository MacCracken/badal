# What it costs: 1.1.1 in Rust and 2.0.0 in Cyrius

Accuracy was the goal and slower was accepted ([ADR 004](adr/004-triple-double-evaluation.md)). The crate works each formula once in f64s; the
library works it in triple-double and rounds it once, and where the crate stops an iteration at a tolerance the library goes on to the end.

- **1.1.1** is criterion's figure from the crate's last recorded run (`rust-old/bench-history.csv`, `2026-12-15T07:49:53Z b182849-dirty 1.1.1 hisab integration (default features)`).
- **2.0.0** is the least window of `tests/speed.bcyr` over the runs of its label in [bench-history.csv](bench-history.csv), x86_64 Linux, on a
  machine that was doing other work. `scripts/bench-history.sh` adds a run and writes the table.

The inputs are the same. A dash is a bench behind a feature that the crate's last run left out. Speed is recorded, not gated.

| Bench | 1.1.1 | 2.0.0 |
|---|---:|---:|
| atmosphere/standard_temperature | < 1 ns | 558 ns |
| atmosphere/standard_pressure | 14 ns | 7.08 µs |
| atmosphere/standard_pressure_30km | 14 ns | 7.44 µs |
| atmosphere/standard_density | 15 ns | 8.56 µs |
| atmosphere/air_density | 1 ns | 742 ns |
| atmosphere/pressure_altitude | 16 ns | 7.68 µs |
| atmosphere/density_altitude | 16 ns | 8.02 µs |
| pressure/barometric_pressure | 5 ns | 3.36 µs |
| pressure/altimeter_setting | 38 ns | 15.4 µs |
| pressure/sea_level_correction | 6 ns | 3.65 µs |
| pressure/geostrophic_wind_vector | 1 ns | 1.32 µs |
| moisture/saturation_vapor_pressure | 5 ns | 3.55 µs |
| moisture/dew_point | 7 ns | 5.6 µs |
| moisture/heat_index | 5 ns | 5.51 µs |
| moisture/heat_index_low_rh | 9 ns | 7.41 µs |
| moisture/wet_bulb_temperature | 50 ns | 15.6 µs |
| moisture/wet_bulb_psychrometric | 191 ns | 72.7 µs |
| wind/coriolis_parameter | 8 ns | 4.05 µs |
| wind/wind_chill | 12 ns | 7.01 µs |
| wind/beaufort_scale | 2 ns | 36 ns |
| wind/wind_direction | 14 ns | 3.83 µs |
| wind/wind_vector | 13 ns | 4.08 µs |
| cloud/cloud_base_altitude | < 1 ns | 270 ns |
| cloud/lcl_exact | 1.18 µs | 41.6 µs |
| precipitation/rain_rate | 3 ns | 1.13 µs |
| precipitation/precipitation_type | 3 ns | 987 ns |
| precipitation/freezing_level | 1 ns | 497 ns |
| precipitation/classify_intensity | < 1 ns | 19 ns |
| stability/classify_stability | 1 ns | 150 ns |
| stability/cape_simple | 1 ns | 851 ns |
| stability/moist_adiabatic_lapse_rate | 12 ns | 5.23 µs |
| stability/moist_adiabat_1000_500 | 4.62 µs | 6.48 ms |
| stability/parcel_temperature_500 | 4.86 µs | 5 ms |
| stability/sounding_cape_cin_41 | 85.7 µs | 21.4 ms |
| radiation/solar_zenith_angle | 31 ns | 26.3 µs |
| radiation/clear_sky_irradiance | 7 ns | 4.09 µs |
| radiation/longwave_emission | < 1 ns | 691 ns |
| radiation/equilibrium_temperature | 13 ns | 2 µs |
| radiation/extraterrestrial_radiation_daily | 70 ns | 33.7 µs |
| radiation/clear_sky_insolation_daily | 6.34 µs | 8.39 ms |
| mesoscale/sea_land_breeze | 3 ns | 1.98 µs |
| mesoscale/katabatic_wind | 11 ns | 5.5 µs |
| mesoscale/urban_heat_island | 14 ns | 8.1 µs |
| severe/supercell_composite | 2 ns | 986 ns |
| severe/significant_tornado | 4 ns | 1.32 µs |
| severe/derecho_composite | 2 ns | 1.17 µs |
| severe/derecho_composite_full | 2 ns | 1.17 µs |
| bridge/absorption_db_km_1khz | 65 ns | 34.1 µs |
| bridge/rayleigh_scale_10km | 15 ns | 8.11 µs |
| bridge/cloud_cover_radiation_split | 1 ns | 1.92 µs |
| thermal/penman_monteith_et0 | — | 10.1 µs |
| coupling/apply_coriolis_64x64 | — | 3.96 ms |
| soorat/cloud_coverage_noise_64x64 | — | 10.5 ms |
| soorat/wind_turbulence_64x64 | — | 31.5 ms |
