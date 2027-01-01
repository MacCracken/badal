# What it costs: 1.1.1 in Rust and 2.3.0 in Cyrius

Accuracy was the goal and slower was accepted ([ADR 004](adr/004-triple-double-evaluation.md)). The crate works each formula once in f64s; the
library works it in triple-double and rounds it once, and where the crate stops an iteration at a tolerance the library goes on to the end.

- **1.1.1** is criterion's figure from the crate's last recorded run (`rust-old/bench-history.csv`, `2026-12-15T07:49:53Z b182849-dirty 1.1.1 hisab integration (default features)`).
- **2.3.0** is the least window of `tests/speed.bcyr` over the runs of its label in [bench-history.csv](bench-history.csv), x86_64 Linux, on a
  machine that was doing other work. `scripts/bench-history.sh X.Y.Z` adds a run of release X.Y.Z and writes the table;
  without a version it only adds its lines.
- **No function has become slower since 2.2.0**, though its column had half of these figures: it was taken on a quieter day. These were taken with a load of 21 on 16
  threads, and in the same minutes 2.2.0 itself took 2.0 times its own column, and 2.3.0 1.9 times (the medians of the 69 benches above 10 ns that both have).

The inputs are the same. A dash is a bench that the crate's last run has no figure for: behind a feature that it left out, or of a function that is new in Cyrius. Speed is recorded, not gated.

| Bench | 1.1.1 | 2.3.0 |
|---|---:|---:|
| atmosphere/standard_temperature | < 1 ns | 490 ns |
| atmosphere/standard_pressure | 14 ns | 7.16 µs |
| atmosphere/standard_pressure_30km | 14 ns | 6.75 µs |
| atmosphere/standard_density | 15 ns | 8.33 µs |
| atmosphere/air_density | 1 ns | 691 ns |
| atmosphere/pressure_altitude | 16 ns | 7.44 µs |
| atmosphere/density_altitude | 16 ns | 7.92 µs |
| atmosphere/moist_virtual_temperature | — | 1.36 µs |
| pressure/barometric_pressure | 5 ns | 3.3 µs |
| pressure/altimeter_setting | 38 ns | 15.2 µs |
| pressure/sea_level_correction | 6 ns | 3.82 µs |
| pressure/moist_sea_level_correction | — | 4.13 µs |
| pressure/geostrophic_wind_vector | 1 ns | 1.24 µs |
| moisture/saturation_vapor_pressure | 5 ns | 3.42 µs |
| moisture/over_water | — | 12 µs |
| moisture/over_ice | — | 6.75 µs |
| moisture/frost_point | — | 49.1 µs |
| moisture/dew_point | 7 ns | 4.93 µs |
| moisture/heat_index | 5 ns | 4.93 µs |
| moisture/heat_index_low_rh | 9 ns | 6.8 µs |
| moisture/wet_bulb_temperature | 50 ns | 14.6 µs |
| moisture/wet_bulb_psychrometric | 191 ns | 61.1 µs |
| wind/coriolis_parameter | 8 ns | 3.91 µs |
| wind/wind_chill | 12 ns | 6.44 µs |
| wind/beaufort_scale | 2 ns | 36 ns |
| wind/wind_direction | 14 ns | 3.74 µs |
| wind/wind_vector | 13 ns | 4.24 µs |
| cloud/cloud_base_altitude | < 1 ns | 237 ns |
| cloud/lcl_exact | 1.18 µs | 42.4 µs |
| cloud/moist_condensation_level | — | 46.8 µs |
| precipitation/rain_rate | 3 ns | 1.16 µs |
| precipitation/precipitation_type | 3 ns | 1.08 µs |
| precipitation/freezing_level | 1 ns | 563 ns |
| precipitation/classify_intensity | < 1 ns | 24 ns |
| stability/classify_stability | 1 ns | 144 ns |
| stability/cape_simple | 1 ns | 882 ns |
| stability/moist_adiabatic_lapse_rate | 12 ns | 5.58 µs |
| stability/moist_adiabat_1000_500 | 4.62 µs | 6.63 ms |
| stability/parcel_temperature_500 | 4.86 µs | 5.11 ms |
| stability/sounding_cape_cin_41 | 85.7 µs | 21.7 ms |
| radiation/solar_zenith_angle | 31 ns | 23.4 µs |
| radiation/clear_sky_irradiance | 7 ns | 3.52 µs |
| radiation/longwave_emission | < 1 ns | 731 ns |
| radiation/equilibrium_temperature | 13 ns | 1.68 µs |
| radiation/extraterrestrial_radiation_daily | 70 ns | 29.9 µs |
| radiation/clear_sky_insolation_daily | 6.34 µs | 7.63 ms |
| mesoscale/sea_land_breeze | 3 ns | 1.63 µs |
| mesoscale/katabatic_wind | 11 ns | 4.51 µs |
| mesoscale/urban_heat_island | 14 ns | 7.59 µs |
| severe/supercell_composite | 2 ns | 866 ns |
| severe/significant_tornado | 4 ns | 1.19 µs |
| severe/derecho_composite | 2 ns | 1.18 µs |
| severe/derecho_composite_full | 2 ns | 1.17 µs |
| bridge/absorption_db_km_1khz | 65 ns | 30.9 µs |
| bridge/rayleigh_scale_10km | 15 ns | 7.85 µs |
| bridge/cloud_cover_radiation_split | 1 ns | 1.78 µs |
| thermal/penman_monteith_et0 | — | 9.88 µs |
| radiation/sky_emissivity | — | 10.3 µs |
| thermal/ground_weather | — | 2.83 µs |
| moisture/moist_density | — | 5.67 µs |
| condition/weather_condition | — | 38 ns |
| bridge/illuminance | — | 19 ns |
| bridge/moist_speed_of_sound | — | 2.9 µs |
| sun/at | — | 21.7 µs |
| sun/position | — | 21.6 µs |
| sun/irradiance | — | 28.7 µs |
| upper/temperature_200km | — | 4.3 µs |
| upper/density_100km | — | 33.9 µs |
| upper/density_200km | — | 38.8 µs |
| upper/density_400km | — | 39.3 µs |
| upper/density_600km | — | 32.1 µs |
| upper/pressure_400km | — | 36.3 µs |
| upper/composition_400km | — | 37.2 µs |
| cloud/profile | — | 561 ns |
| cloud/extinction | — | 2.08 µs |
| cloud/mean_extinction | — | 1.13 µs |
| cloud/optical_depth | — | 11.1 µs |
| coupling/apply_coriolis_64x64 | — | 3.37 ms |
| coupling/flood_ground_64x64 | — | 315 µs |
| soorat/cloud_coverage_noise_64x64 | — | 9.39 ms |
| soorat/cloud_cover_at | — | 6.53 µs |
| soorat/cloud_shadow_at | — | 18.8 µs |
| soorat/wind_turbulence_64x64 | — | 24.7 ms |
