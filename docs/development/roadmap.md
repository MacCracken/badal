# Badal Roadmap

## V1.0.0 — Stable Release (2026-03-26)

### Modules
| Module | Feature | Description |
|--------|---------|-------------|
| atmosphere | default | ISA model, AtmosphericState, virtual/potential temp, pressure/density altitude |
| pressure | default | Barometric formula, PGF, geostrophic wind, sea level correction |
| moisture | default | Saturation VP, dew point, humidity, heat index (NWS), wet bulb (Stull) |
| cloud | default | 10 cloud types, cloud base, LCL, precipitation classification |
| wind | default | Coriolis, wind chill, Beaufort, thermal wind, wind direction, log profile |
| stability | default | CAPE, CIN, lapse rates, lifted/K/TT indices, Brunt-Väisälä |
| precipitation | default | Rain rate, 7 precip types, WMO intensity, snow SLR, freezing level |
| radiation | default | Solar geometry, irradiance, longwave, net radiation, DTR, day length |
| mesoscale | default | Sea/land breeze, katabatic/anabatic, valley wind, UHI, canyon SVF |
| severe | default | SCP, STP, DCP, BRN, EHI, ThreatLevel |
| coupling | `fluids` | Pravash atmospheric grid, Coriolis/PGF forcing, flood modeling |
| thermal | `thermo` | Ushma surface energy balance, ET₀, heat fluxes, radiative cooling |

### Stats
- 266 tests (259 unit + 7 integration)
- 27 Criterion benchmarks
- 96.40% line coverage
- Zero clippy warnings, cargo audit clean, cargo deny clean
- Consumer smoke tests for kiran, joshua, pavan, goonj

## 1.1.0 — Demand-gated extensions

### Integration
- [x] bhava: weather conditions → agent mood/behavior modulation (2.1.0)

### Cross-Crate Bridges

- [x] **`bridge.rs` module** — primitive-value conversions for cross-crate weather/atmospheric data
- [x] **pavan bridge**: altitude (m) → air density (kg/m³), temperature (K), pressure (Pa); wind profile → free-stream velocity
- [x] **goonj bridge**: temperature (°C), humidity (%) → speed of sound, air absorption coefficients (ISO 9613-1 since 1.1.1)
- [x] **garjan bridge**: rain rate (mm/hr), wind speed (m/s) → already consumed by garjan's bridge (documented in [bridges.md](../guides/bridges.md), 2.1.0)
- [x] **prakash bridge**: atmospheric density profile → Rayleigh scattering optical depth; cloud cover fraction → diffuse/direct light ratio
- [x] **vanaspati bridge**: temperature (°C), rainfall (mm), solar radiation (W/m²) → growing conditions parameters

### Soorat Integration (rendering visualization)

- [x] **`integration/soorat.rs` module** — feature-gated `soorat-compat`
- [x] **Cloud field visualization**: cloud type, coverage, altitude layers as volumetric data for cloud rendering
- [x] **Wind vector field**: 2D/3D wind velocity grid for arrow/streamline visualization
- [x] **Precipitation map**: rain/snow intensity grid for particle system rendering
- [x] **Temperature/pressure isobar map**: atmospheric cross-section data for contour rendering

## 1.1.1 — P(-1) hardening (2026-12-14)

- [x] Toolchain: MSRV 1.100 (edition 2024); pravash 1.3, ushma 1.4, criterion 0.8
- [x] Full ISA / US76 to 84.852 km; exact pressure and density altitude; geopotential ↔ geometric
- [x] Reference-checked formulas: NWS heat index, SPC SCP/STP/DCP, WMO rain
      intensity and Beaufort, ICAO QNH, WMO MSLP reduction, ISO 9613-1 absorption, FAO-56 γ
- [x] Coupling: correct-sign Boussinesq buoyancy on θ′, exact Coriolis rotation, documented
      vertical-slice vs horizontal-plane geometry
- [x] Validation: `AtmosphericState` rejects non-finite values (also when deserialized); NaN and
      overflow paths in classifiers, grids, and soorat containers
- [x] hisab integration (badal had declared hisab since 0.1 without calling it): DVec2 wind,
      geostrophic and thermal wind vectors; exact LCL (bisection); pseudo-adiabat and parcel
      ascent (RK4); psychrometric wet bulb (Newton); sounding CAPE/CIN (RK4, bisection,
      Gauss-Legendre); FAO-56 R_a and daily clear-sky insolation (Gauss-Legendre); seeded
      cloud-cover and turbulence fields (fBm, PCG32)

## 2.0.0 — the port to Cyrius (2026-12-23)

- [x] Every module and feature of 1.1.1, its tests, benches and example ([ADR 001](../adr/001-port-to-cyrius.md))
- [x] One error limit: every result within 1 ulp of the exact one, the same bits on x86_64, aarch64 and Windows
      ([ADR 002](../adr/002-one-error-limit.md))
- [x] Every kind of difference from 1.1.1 recorded with both values ([conflicts.md](conflicts.md))
- [x] Tagged and released, by the maintainer

## 2.0.1 — audit and repairs (2026-12-23)

- [x] P(-1) audit of 2.0.0: 123 findings ([report](../audit/2026-12-23-audit.md)), repaired but for one that is another repository's
- [x] 1 ulp where a sum cancels past 150 bits: Coriolis, pressure gradient, Penman-Monteith (`src/wide.cyr`)
- [x] A limit, a NaN or an error at each edge, never a number that would pass for a measurement
- [x] Every call ends; every public function has a truth; the gates fail when what they check is missing
- [x] Tagged and released, by the maintainer

## 2.1.0 — the bridges (2026-12-24)

- [x] The rules ([ADR 006](../adr/006-bridges.md)) and a recipe for each library ([bridges.md](../guides/bridges.md))
- [x] The sun by date and place, `badal_sun_*`
- [x] The weather on ushma's grid of the ground, `badal_ground_weather`, and the sky's emissivity
- [x] Ground under a flood, `badal_flood_ground`
- [x] The density of moist air
- [x] The weather in a word, and daylight in lux
- [x] ET₀ and six other functions in the core, without ushma
- [ ] Tagged and released, by the maintainer

## Better models

1.1.1 documents these as simplified, and 2.0.0 has them as they were ([ADR 003](../adr/003-accuracy-over-parity.md)). Each better one
would come beside the old, under a name of its own, and be held to the same limit. What a source says is to be read there before it is used:
these are leads, not citations.

| Now | Better | Module |
|---|---|---|
| Speed of sound: 331.3 + 0.606 T + 0.0124 RH | √(γ R T) of moist air as an ideal gas; Cramer (1993) to compare with | bridge |
| Condensation level: 125 m a degree (Espy) | `badal_lifting_condensation_level_exact` is there; Romps (2017) has a closed form with the heat capacities of moist air | cloud |
| Vapour pressure: Bolton (1980), over water only | Wexler/Hardy or IAPWS over water, Murphy & Koop (2005) over ice, and with it a frost point | moisture |
| Virtual temperature: 1 + 0.608 q | the ratio of the gas constants in full | atmosphere |
| Moist lapse of 6 °C/km in the stability class | the lapse of the air's own temperature and pressure, `badal_moist_adiabatic_lapse_rate` | stability |
| CAPE and CIN of one layer | `badal_sounding_cape_cin` is there; with virtual temperature, and mixed-layer and most-unstable parcels | stability |
| Pseudo-adiabat with constant L and cp | L(T), and the heat of the vapour | stability |
| Thermal wind at a reference 280 K | `badal_thermal_wind` takes the layer's mean temperature | wind |
| Wind chill stops at 3 mph | Environment Canada's second equation for lighter winds; its limits are to be checked at the source | wind |
| Rain rate from CAPE and the kind of cloud | a scheme on moisture flux or precipitable water | precipitation |
| Snow ratio in three steps of temperature | one with humidity and the profile (Roebber et al., 2003) | precipitation |
| Freezing level at 6.5 °C/km | from a sounding | precipitation |
| Declination: a cosine of the day | `badal_sun_at` is there, for a date; jyotish has a Sun to the arcsecond | radiation |
| Clear sky: S τ cos z | `badal_sun_irradiance` counts the Sun's distance; Bird & Hulstrom (1981) or Ineichen & Perez (2002) | radiation |
| Diurnal range: one mixed layer over six hours | a surface energy balance through the day | radiation |
| Sea breeze as a gravity current, slope wind without friction | scalings with friction and entrainment (Steyn 2003; Prandtl's slope flow) | mesoscale |
| Heat island: Oke's exponent on a scale of its own | Oke (1973), P^0.27/(4.04 ū^0.56) | mesoscale |
| SCP and STP without the CIN terms | SPC's current forms, −40/muCIN and (200 + CIN)/150 | severe |
| Direct and diffuse light by cloud cover alone | Erbs et al. (1982), by the clearness index | bridge |
| Frost risk as a heuristic | radiative cooling with the dew point and the wind | bridge |
| Bulk transfer with a fixed 0.003; Jürges's h = 5.7 + 3.8 V | coefficients from the roughness and the stability (Monin-Obukhov) | surface |

## hisab

The first five gaps of [upstream-gaps.md](upstream-gaps.md): solvers, an integrator, quadrature and noise past f64 precision, and a PCG32
constructor with a stream. As each closes there, badal's stand-in goes.

## Watch List
| Item | Area |
|------|------|
| Stratified background for vertical-slice convection (dθ′/dt = −w ∂θ̄/∂z) | coupling |
| The wind of a pressure map, put into a grid's cells (`badal_geostrophic_wind` gives one) | coupling |
| Visibility from fog, rain and snow | condition |
| Other stars and planets: which functions take another sun's light, in the guide | docs |
| Humidity term (e_s·C_h) in the MSLP reduction | pressure |
| `BADAL_CLOUD_*` / `BADAL_PRECIPITATION_*` to the codes of the render grids | soorat |
| Equivalent potential temperature (theta-e) — the pseudo-adiabat is in place | atmosphere |
| Foehn/chinook winds | mesoscale |
| SHIP (significant hail parameter) | severe |
