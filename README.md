# Badal

> **Badal** (Hindi/Urdu: बादल — cloud) — weather and atmospheric modeling engine for [AGNOS](https://github.com/MacCracken/agnosticos)

Complete meteorology library in [Cyrius](https://github.com/MacCracken/cyrius): ISA atmosphere, pressure systems, moisture/humidity, cloud classification, wind dynamics, atmospheric stability, precipitation, radiation budget, mesoscale phenomena, severe weather indices, and integration with [pravash](https://github.com/MacCracken/pravash) (fluid dynamics) and [ushma](https://github.com/MacCracken/ushma) (thermodynamics). Built on [hisab](https://github.com/MacCracken/hisab) for math.

**Every number is within 1 ulp of the exact value of its formula, and has the same bits on every target.** The limit is one for all functions. It holds where the arguments, the result and every quantity on the way are 0 or between 1e-270 and 1e270, on a thread that rounds to nearest, as threads do by default; [ADR 002](docs/adr/002-one-error-limit.md) says it in full, with the one difference that it leaves out, a lifted index closer to 0 than 1e-24 K. It is checked against 500-bit arithmetic on x86_64, aarch64 and Windows. The limit is about arithmetic: a model documented as simplified is computed to 1 ulp and is as simplified as it was.

## Features

| Module | Bundle | What it has |
|--------|--------|-------------|
| `atmosphere` | `badal` | 7-layer ISA / US76 to 84.852 km, `BadalAtmosphericState`, virtual (two ways) and potential temp, exact pressure/density altitude |
| `upper` | `badal` | US76 by geometric height, from the ground to 1000 km: temperature, pressure, density, and N₂, O, O₂, Ar, He and H |
| `pressure` | `badal` | Barometric formula, PGF, geostrophic wind, MSLP reduction (dry; with WMO's humidity term), QNH (ICAO) |
| `moisture` | `badal` | Saturation VP (Bolton; over water and over ice by Murphy & Koop), dew point, frost point, humidity, the density of moist air, heat index (NWS), wet bulb (Stull; psychrometric) |
| `cloud` | `badal` | 10 cloud types, cloud base, LCL (rule of thumb; exact; Romps's with moist air's heat capacities); clouds as bodies: thickness, profile, density at a point, the depth that sunlight passes |
| `condition` | `badal` | The weather in a word: thunderstorm, what falls, fog, or the sky by eighths |
| `wind` | `badal` | Coriolis, wind chill, Beaufort (WMO), thermal wind, direction, log profile |
| `stability` | `badal` | Parcel ascent (pseudo-adiabat), sounding CAPE/CIN, lapse rates, lifted/K/TT indices, Brunt-Väisälä |
| `precipitation` | `badal` | Rain rate, 7 precip types, WMO intensity, snow SLR, freezing level |
| `radiation` | `badal` | Solar geometry, irradiance, FAO-56 R_a, daily clear-sky insolation, longwave, sky emissivity, net radiation, DTR, day length |
| `sun` | `badal` | The sun at a date: declination, equation of time, distance; its zenith and azimuth over a place, its light on level ground |
| `surface` | `badal` | Surface energy balance, FAO-56 ET₀, open-water evaporation, sensible and latent heat |
| `mesoscale` | `badal` | Sea/land breeze, katabatic/anabatic, valley wind, UHI, canyon |
| `severe` | `badal` | SCP, STP, DCP (SPC), BRN, EHI, threat level |
| `bridge` | `badal` | Primitive values for pavan, goonj, prakash, vanaspati and bhava |
| `soorat` | `badal` | Render-ready cloud, wind, precipitation and ISA cross-section grids; seeded cloud-cover and turbulence fields; the cover and the shadow over a place, in the wind |
| `thermal` | `badal-thermo` | The weather on ushma's grid of the ground, heat into ushma's materials, radiative cooling ([manifest](docs/guides/migration-2.0.md#with-heat-or-fluids)) |
| `coupling` | `badal-fluids` | Pravash coupling: buoyant convection (vertical slice), Coriolis/PGF forcing (horizontal plane), floods and the ground under them ([manifest](docs/guides/migration-2.0.md#with-heat-or-fluids)) |
| `logging` | `badal` | Warnings through sakshi, at the level of `BADAL_LOG`. It takes three things: `-D BADAL_LOGGING`, `sakshi` in your stdlib list, and one call of `badal_log_init()` |

## Quick Start

```toml
[deps]
stdlib = ["alloc", "fmt", "string", "syscalls"]

[deps.badal]
git = "https://github.com/MacCracken/badal.git"
tag = "2.3.0"
modules = ["dist/badal.cyr"]
```

```cyrius
fn main(): i64 {
    alloc_init();
    var state: BadalAtmosphericState;
    badal_atmospheric_state_at_altitude(&state, 3000.0);
    fmt_float(state.temperature_k, 2);                                                       # 268.65 K

    var dew: f64 = 0.0;
    if (badal_dew_point(25.0, 60.0, &dew) == 0) { return 1; }                                # 16.71 °C
    var rate: f64 = badal_rain_rate(BADAL_CLOUD_CUMULONIMBUS, 2000.0);                       # 8.94 mm/h
    var day: f64 = badal_day_length(0.7853981633974483, badal_solar_declination(172));       # 15.43 h
    var force = badal_beaufort_scale(15.0);                                                  # 7
    return 0;
}

var status = main();
sys_exit_group(status);
```

Programs to run: [basic.cyr](docs/examples/basic.cyr), [sun.cyr](docs/examples/sun.cyr), the sun over a place at a date, [ground.cyr](docs/examples/ground.cyr), a road under two days of sun,
[flood.cyr](docs/examples/flood.cyr), a cloudburst on a slope, and [clouds.cyr](docs/examples/clouds.cyr), cumulus that drift over a solar panel. Beside the other AGNOS libraries: [bridges](docs/guides/bridges.md). Coming from the Rust crate:
[migration guide](docs/guides/migration-2.0.md).

## Building

```sh
cyrius deps                    # fills lib/
cyrius test                    # 21 suites, 2,848 assertions
cyrius bench                   # 84 benches, 54 of them the crate's
bash scripts/gates.sh          # everything: the truth on three targets, the suites on five builds, fuzzing; needs g++, MPFR, qemu and wine
```

Cyrius 6.7.24, pinned in `cyrius.cyml`.

## Documents

- [Mathematical reference](docs/architecture/math.md): every formula, coefficient and source
- [Where 1.1.1 and the exact values differ](docs/development/conflicts.md), with both values
- [What it costs](docs/benchmarks-rust-v-cyrius.md): the crate's times and these
- [Architecture](docs/architecture/overview.md), [decisions](docs/adr/README.md), [state](docs/development/state.md), [roadmap](docs/development/roadmap.md)
- [Audit of 2.0.0](docs/audit/2026-12-23-audit.md): what was found and repaired

## Consumers

- **kiran/joshua** — game weather, environmental effects, the shadows of clouds
- **bhava** — the surroundings → energy, stress and mood
- **pavan** — the air's density and the wind → aerodynamics
- **falak** — the air up to 1000 km → the drag on a low orbit
- **garjan, goonj** — rain, thunder and the air → sound
- **prakash** — density and cloud cover → light
- **vanaspati, khanij** — the climate → plants, soil and rock

[A recipe for each](docs/guides/bridges.md).

## License

GPL-3.0-only: version 3 of the GNU General Public License and no other. Its text is in [LICENSE](LICENSE).
