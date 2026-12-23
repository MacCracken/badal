# Changelog

## [Unreleased]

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
