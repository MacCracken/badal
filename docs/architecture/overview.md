# Badal Architecture

## Module Map

```
badal
├── error.rs          — BadalError (6 variants), Result, From<HisabError>
├── atmosphere.rs     — 7-layer ISA / US76 to 84.852 km, AtmosphericState (validated, also on deserialize),
│                       standard density, pressure/density altitude (exact inverses), geopotential ↔ geometric
├── pressure.rs       — barometric formula, PGF, geostrophic wind (speed and DVec2 vector), MSLP reduction, QNH (ICAO)
├── moisture.rs       — saturation VP (Bolton), dew point, mixing ratio, humidity, heat index (NWS),
│                       wet bulb (Stull fit; ASHRAE psychrometric via hisab Newton)
├── cloud.rs          — 10 CloudType variants, cloud base, LCL (Espy rule; exact via hisab bisection)
├── wind.rs           — Coriolis (IERS Ω), wind chill, Beaufort (WMO), thermal wind (scalar, DVec2), wind vector,
│                       direction, log profile
├── stability.rs      — lapse rates, symmetric neutral band, pseudo-adiabat + parcel ascent (hisab RK4),
│                       sounding CAPE/CIN (hisab RK4/bisection/Gauss-Legendre), LI, K-index, TT, N²
├── precipitation.rs  — rain rate, 7 precip types (warm-layer wet bulb), WMO intensity, snow SLR, freezing level
├── radiation.rs      — solar geometry, irradiance, Kasten-Czeplak clouds, longwave, net radiation, DTR, day length,
│                       FAO-56 R_a, daily clear-sky insolation (hisab Gauss-Legendre), air mass
├── mesoscale.rs      — sea/land breeze, katabatic/anabatic, valley wind, UHI heuristic, canyon SVF
├── severe.rs         — SCP, STP (SPC), DCP (Evans & Doswell, single-CAPE and full), BRN, EHI, ThreatLevel
├── bridge.rs         — primitive-value bridges for pavan, goonj (ISO 9613-1 absorption), prakash, vanaspati
├── integration/
│   └── soorat.rs     — visualization data, seeded cloud-cover and turbulence fields via hisab fBm
│                       (feature: soorat-compat)
├── coupling.rs       — pravash vertical-slice convection and horizontal-plane forcing, floods (feature: fluids)
├── thermal.rs        — ushma surface energy balance, FAO-56 ET₀, heat fluxes (feature: thermo)
└── logging.rs        — tracing init via BADAL_LOG (feature: logging)
```

## Data Flow

```
altitude ──> atmosphere ──> T, P, ρ ──> AtmosphericState ──> moisture / stability / thermal
T, RH ──> moisture ──> Td, Tw, HI ──> cloud (base, LCL) ──> precipitation (type, rate, intensity)
lat, day, hour ──> radiation ──> irradiance, net radiation ──> mesoscale / thermal
CAPE, shear, SRH, LCL ──> severe ──> SCP, STP, DCP ──> ThreatLevel
badal state ──> bridge ──> pavan / goonj / prakash / vanaspati primitives
badal state ──> coupling ──> pravash FluidGrid / ShallowWater ──> wind fields, flood depth
badal fields ──> integration::soorat ──> render-ready grids
```

## Numerical Methods

- **Atmosphere** — piecewise-linear temperature per layer; hydrostatic pressure from
  precomputed layer-base pressures (gradient layers: power law; isothermal: exponential).
  R = 287.05287 J/(kg·K), g₀ = 9.80665 m/s², matching pavan. Altitudes are geopotential;
  convert with h = r₀·z/(r₀ + z), r₀ = 6 356 766 m. Pressure and density altitude invert
  the layer formulas in closed form (density is monotone in altitude in every layer).
- **QNH / MSLP** — QNH is the ISA pressure at (pressure altitude − field elevation); the
  sea-level reduction is hypsometric at the column's mean temperature T + 0.0065·h/2.
- **Heat index** — the NWS procedure in °F: T ≤ 40 °F passthrough, Steadman simple formula
  below 80 °F, Rothfusz regression with the low/high humidity adjustments above.
- **Sound absorption** — ISO 9613-1 closed form (O₂ and N₂ relaxation), at 101.325 kPa.
- **Coupling, vertical slice** — the pravash density field carries the potential-temperature
  anomaly θ′; Boussinesq buoyancy g·θ′/θ_ref along +y. The background is not stored, so a
  column at rest stays at rest; θ′ is conserved, so the background is neutral.
- **Coupling, horizontal plane** — Coriolis applied as an exact rotation by f·Δt (speed
  conserved at any Δt); pressure-gradient forcing by central differences on interior cells.
- **Penman-Monteith** — FAO-56 eq. 6 with γ = 0.665×10⁻³·P from the state's pressure and Δ
  from the Bolton saturation curve.
- **Parcel thermodynamics (hisab)** — exact LCL by bisection on T(P) = T_d(P) along the dry
  adiabat; the pseudo-adiabat dT/dlnP by RK4 (step 0.02); sounding CAPE/CIN from one
  `rk4_trajectory` parcel profile, bisection-refined LFC/EL, and Gauss-Legendre areas.
- **Psychrometric wet bulb (hisab)** — Newton-Raphson on the ASHRAE energy balance.
- **Daily insolation (hisab)** — FAO-56 R_a in closed form; clear-sky τ^m(z) cos z integrated
  over the hour angle with composite 5-point Gauss-Legendre.
- **Vectors and noise (hisab)** — wind, geostrophic and thermal wind as `DVec2`; render fields
  from `fbm_2d(perlin_2d)` with PCG32-seeded offsets.

See [math.md](math.md) for every formula, coefficient, and source.

## Consumers

- **kiran/joshua** — game weather, environmental effects
- **bhava 1.5** — planetary conditions → personality modulation
- **pavan** — atmospheric state feeds aerodynamics
- **goonj** — temperature, humidity → speed of sound, air absorption
- **prakash** — Rayleigh scale, direct/diffuse split
- **vanaspati** — growing conditions, frost risk

## Dependency Stack

- **hisab** — `DVec2`; root finding (bisection, Newton-Raphson); RK4; Gauss-Legendre quadrature;
  Perlin fBm; PCG32
- **pravash** (optional, `fluids`) — grid Navier-Stokes and shallow water
- **ushma** (optional, `thermo`) — conduction and radiation transfer
- **serde / thiserror / tracing** — serialization, errors, diagnostics
- **tracing-subscriber** (optional, `logging`)
