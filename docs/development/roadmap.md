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
- [ ] bhava 1.5: weather conditions → agent mood/behavior modulation

### Cross-Crate Bridges

- [x] **`bridge.rs` module** — primitive-value conversions for cross-crate weather/atmospheric data
- [x] **pavan bridge**: altitude (m) → air density (kg/m³), temperature (K), pressure (Pa); wind profile → free-stream velocity
- [x] **goonj bridge**: temperature (°C), humidity (%) → speed of sound, air absorption coefficients (ISO 9613-1 since 1.1.1)
- [ ] **garjan bridge**: rain rate (mm/hr), wind speed (m/s) → already consumed by garjan's bridge (document the interface)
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
- [x] Reference-checked formulas: NWS heat index, SPC SCP/STP, Evans & Doswell DCP, WMO rain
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

### Watch List
| Item | Area |
|------|------|
| Stratified background for vertical-slice convection (dθ′/dt = −w ∂θ̄/∂z) | coupling |
| SPC CIN terms for SCP (−40/muCIN) and STP ((200 + CIN)/150) | severe |
| Humidity term (e_s·C_h) in the MSLP reduction | pressure |
| Calibrated Oke (1973) UHI option (P^0.27 / 4.04 ū^0.56) | mesoscale |
| `CloudType` / `PrecipitationType` ↔ soorat `u8` code helpers | integration |
| Equivalent potential temperature (theta-e) — the pseudo-adiabat is in place | atmosphere |
| Virtual-temperature correction and mixed-layer / most-unstable parcels in `sounding_cape_cin` | stability |
| Ice saturation / frost point | moisture |
| Foehn/chinook winds | mesoscale |
| SHIP (significant hail parameter) | severe |
| Equation of time (clock → solar time) | radiation |
| Spencer (1971) higher-accuracy declination | radiation |
