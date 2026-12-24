# From badal 1.x (Rust) to 2.0 (Cyrius)

2.0 has every feature of 1.1.1. The names carry over, the numbers are more accurate, and the calls take Cyrius's shape. The Rust crate gets
no more releases.

## Getting the library

```toml
[deps]
stdlib = ["alloc", "fmt", "string", "syscalls"]

[deps.badal]
git = "https://github.com/MacCracken/badal.git"
tag = "2.1.0"
modules = ["dist/badal.cyr"]
```

`cyrius deps` fetches it with hisab, and `cyrius build` puts both before your program, so it needs no `include`. It wants Cyrius 6.7.24. With
`dce = true` under `[build]` a program holds only what it calls.

| 1.1.1's feature | 2.0 |
|---|---|
| default | `dist/badal.cyr` |
| `soorat-compat` | in `dist/badal.cyr` |
| `thermo` | Evapotranspiration and the turbulent heat fluxes are in the core since 2.1.0. The rest: `dist/badal-thermo.cyr` after the core, and ushma: [the manifest](#with-heat-or-fluids) |
| `fluids` | `dist/badal-fluids.cyr` after the core, and pravash: [the manifest](#with-heat-or-fluids) |
| `logging` | build with `-D BADAL_LOGGING`, add `sakshi` to your stdlib list, and call `badal_log_init()` once |

### With heat or fluids

`badal-thermo` stands on ushma and `badal-fluids` on pravash. This is the whole manifest for both; for one of them leave out the other's bundle
and its library.

```toml
[package]
name = "weather"
version = "0.1.0"
language = "cyrius"
cyrius = "6.7.24"

[build]
entry = "src/main.cyr"
output = "build/weather"
dce = true

[deps]
stdlib = ["alloc", "fmt", "string", "syscalls"]

[deps.badal]
git = "https://github.com/MacCracken/badal.git"
tag = "2.1.0"
modules = ["dist/badal.cyr", "dist/badal-thermo.cyr", "dist/badal-fluids.cyr"]

[deps.ushma]
git = "https://github.com/MacCracken/ushma.git"
tag = "2.0.1"
modules = ["dist/ushma.cyr"]

[deps.pravash]
git = "https://github.com/MacCracken/pravash.git"
tag = "2.0.1"
modules = ["dist/pravash.cyr"]
```

**`[deps.badal]` comes before `[deps.ushma]`.** The two ask for different versions of hisab, and the first library in the manifest that asks
for one decides which it is. ushma 2.0.1 asks for 3.4.1, which has no `HVec2d`: with ushma first badal does not compile (`unknown type
'HVec2d'`). `cyrius deps` says which version it took. A program that uses hisab itself lists it first, at the version that
badal asks for:

```toml
[deps.hisab]
git = "https://github.com/MacCracken/hisab.git"
tag = "3.6.0"
modules = ["dist/hisab.cyr"]
```

Without `dce = true` the compiler warns of large static data in a program with `badal-fluids`.

## Names and calls

| Rust | Cyrius |
|---|---|
| `atmosphere::standard_pressure(h)` | `badal_standard_pressure(h)`: the module's name goes, `badal_` comes |
| `AtmosphericState`, `Lcl`, `CapeCin` | `BadalAtmosphericState`, `BadalLcl`, `BadalCapeCin` |
| `CloudType::Cumulonimbus`, `Intensity::Heavy` | `BADAL_CLOUD_CUMULONIMBUS`, `BADAL_INTENSITY_HEAVY`: integers in the crate's order |
| `format!("{x:?}")` of an enum | `badal_cloud_type_name(x)` and its like |
| a method, `state.density()` | `badal_atmospheric_state_density(&state)` |
| `-> Result<f64>` | `(…, out, err) -> code`: `BADAL_ERR_NONE` or the kind of error. `out` is written only on success; `err` may be 0 |
| `-> Result<Struct>`, `-> Struct` | the struct's address is the first argument |
| `dew_point(t, rh) -> Option<f64>` | `badal_dew_point(t, rh, &out)`: 1, or 0 with `out` as it was |
| `-> (f64, f64)` | the same: `var rise, set = badal_sunrise_sunset(lat, decl);` |
| `DVec2` | hisab's `HVec2d`, by address: `badal_geostrophic_wind(&out, &gradient, density, f)` |
| `&[f64]` | an address and a count |
| `bool` | 1 or 0 |
| `serde_json::to_string(&x)`, `from_str` | `badal_…_to_json(&x, &buf)`, `badal_…_from_json(&x, p, n, &err)`. The text is what serde wrote; [reading](#reading-json) differs in three things |
| `Clone`, `Drop`, `PartialEq` of the render grids | `badal_…_clone`, `badal_…_drop`, `badal_…_eq` |

```rust
let lcl = badal::cloud::lifting_condensation_level_exact(30.0, 20.0, 100_000.0)?;
```

```cyrius
var lcl: BadalLcl;
var err: BadalError;
badal_error_init(&err, 0);
if (badal_lifting_condensation_level_exact(&lcl, 30.0, 20.0, 100000.0, &err) != BADAL_ERR_NONE) {
    # badal_error_display(&err, &buf) gives its text: "invalid pressure: ", as in 1.1.1, and the reason
}
```

**Memory.** Numbers and the plain structs own nothing. The render grids, `BadalBuf` and `BadalError` own a block each: `_init` them once, with
an allocator or 0 for the freelist, and `_drop` them when done. Running out of memory is `BADAL_ERR_OUT_OF_MEMORY`, never an abort.

**Errors.** The code says which of 1.1.1's variants it is, and the text begins with that variant's words (`invalid pressure: `). The reason after
them is often another sentence than 1.1.1's: match the code, not the text.

### Reading JSON

What `badal_…_to_json` writes is serde's text, byte for byte. `badal_…_from_json` differs from `serde_json` in three things:

- A field that the type does not have must still be sound JSON. Half a surrogate pair such as `"\ud800"`, a byte that is not UTF-8, or 128 levels
  of nesting or more is `BADAL_ERR_DESERIALIZE`; serde_json passed over it.
- A dimension of 2⁶³ or more is refused.
- An f32 is the one nearest to the number as it is written. serde_json rounded to an f64 first and that to the f32.

A grid read from JSON has the dimensions that the document gives, and nothing holds them to the length of its list, as in 1.1.1. There
`map.coverage[y * nx + x]` panicked past the end; here nothing checks it. Hold an index to the list's `len`, not to the dimensions, whose
product may be past an i64.

## Results that change

Every result is within 1 ulp of the exact one. Nearly all differences from 1.1.1 are in the last few digits. These are more, and
[conflicts.md](../development/conflicts.md) has every kind with both values:

| Call | 1.1.1 | 2.0 |
|---|---|---|
| wind chill from 4.8 to 4.828 km/h | the formula: −12.8 °C at −10 °C | the temperature: the formula starts above 3 mph |
| LCL, parcel temperature, surface lifted index or sounding with a dew point at or below −243.5 °C | a number; a sounding of zeros | `BADAL_ERR_COMPUTATION`: that air has no vapour (saturated air, *) |
| pseudo-adiabat that starts below the air's own vapour pressure, or comes to it | a number | `BADAL_ERR_INVALID_PRESSURE` |
| LCL, parcel temperature, surface lifted index or sounding of saturated air whose own vapour pressure is not below the pressure, e.g. 50 °C at 50 hPa | a number: the start, for the LCL | `BADAL_ERR_INVALID_PRESSURE` * |
| psychrometric wet bulb in hot air at low pressure | an error where the iteration did not settle | the wet bulb |
| psychrometric wet bulb of air hotter than boiling, (100 °C, 10 %, 101325 Pa) | `InvalidPressure` | 51.58 °C * |
| psychrometric wet bulb above 1075 °C | a number | `BADAL_ERR_INVALID_TEMPERATURE`: there may be several, or none * |
| Coriolis for a latitude or a time that is not finite | NaN winds | `BADAL_ERR_INVALID_PARAMETER`, the grid as it was |
| pressure or density altitude at 0 Pa | 0 m | +∞ * |
| the same at a negative pressure, and the density altitude below 0 K | 0 m | NaN * |
| density altitude at 0 K, where the density has no end | 0 m | −∞ * |
| geopotential altitude of an infinite height | NaN | 6 356 766 m, the Earth's radius * |
| altimeter setting at a station pressure of 0, and below it | 101325 Pa at 0 m | 0, and NaN * |
| potential temperature at 0 Pa | 0 K | +∞ * |
| sea-level correction with a mean column at or below 0 K | the station's pressure | NaN * |
| mixing ratio at e = P, and past it | 0 | +∞, and NaN * |
| specific humidity where P − 0.378 e is 0, and below 0 | 0 | +∞, and NaN * |
| dew point below −243.5 °C | a number | none * |
| rain rate or snow depth from a NaN that it depends on | 0 or 1 mm/h; a ratio of 8 | NaN * |
| precipitation type that turns on a NaN | rain, drizzle or snow | none * |
| extraterrestrial radiation, day length, sunrise and sunset for a latitude past a pole, (2, 1) for the first | −43.6 MJ/m², or another place's day | NaN * |
| daily clear-sky insolation for a latitude past a pole | 0 | NaN |
| ET₀, open water evaporation, sensible and latent heat flux for a NaN wind | those of calm air | NaN * |
| light in the growing conditions for a NaN height of the sun | 0, night's | NaN * |
| urban heat island for a NaN wind, Supercell Composite and Significant Tornado Parameter for a NaN shear | that of calm air; a number, 8.0 for (2000, NaN, 200) | NaN |
| equilibrium temperature for an irradiance below 0 and an albedo above 1, (−1361, 2) | 278 K | 0 * |
| air mass of a sun below the horizon, 5 rad | 3.2 | 37.9, the horizon's * |
| σ | 5.670374419e-8 | 2π⁵k⁴/(15h³c²), 5.6703744191844…e-8 |
| a knot, in the derecho parameters | 0.514444 m/s | 1852/3600 m/s |
| sounding CAPE and CIN | to about 4 digits | to the last |

\* From 2.0.1. 2.0.0 answered as 1.1.1 did, but for three: it refused the psychrometric wet bulb above 814 °C, gave a specific humidity of 8.9e49
where P − 0.378 e is exactly 0, and already refused to lift a parcel on from saturated air at its own vapour pressure, in a sounding too.

A latitude in degrees, passed where radians are asked for, now shows itself in the day's functions: 45 is past a pole.

## Calls that change

- `atmospheric_grid(nx, ny, &state, &config)` is `badal_atmospheric_grid(&out, nx, ny, &config, &err)`: 1.1.1 never read the state.
- `apply_coriolis` returned nothing; `badal_apply_coriolis` returns a code.
- The functions are slower, most by a factor of some hundreds. [The benchmarks](../benchmarks-rust-v-cyrius.md) have both columns. A caller that
  needs a function for every pixel or particle should tabulate it.
