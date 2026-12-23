# From badal 1.x (Rust) to 2.0.0 (Cyrius)

2.0.0 has every feature of 1.1.1. The names carry over, the numbers are more accurate, and the calls take Cyrius's shape. The Rust crate gets
no more releases.

## Getting the library

```toml
[deps]
stdlib = ["alloc", "fmt", "string", "syscalls"]

[deps.badal]
git = "https://github.com/MacCracken/badal.git"
tag = "2.0.0"
modules = ["dist/badal.cyr"]
```

`cyrius deps` fetches it with hisab, and `cyrius build` puts both before your program, so it needs no `include`. It wants Cyrius 6.7.24. With
`dce = true` under `[build]` a program holds only what it calls.

| 1.1.1's feature | 2.0.0 |
|---|---|
| default | `dist/badal.cyr` |
| `soorat-compat` | in `dist/badal.cyr` |
| `thermo` | also list ushma 2.0.1's `dist/ushma.cyr`, then `dist/badal-thermo.cyr` |
| `fluids` | also list pravash 2.0.1's `dist/pravash.cyr`, then `dist/badal-fluids.cyr` |
| `logging` | build with `-D BADAL_LOGGING`, add `sakshi` to your stdlib list, and call `badal_log_init()` once |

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
| `serde_json::to_string(&x)`, `from_str` | `badal_…_to_json(&x, &buf)`, `badal_…_from_json(&x, p, n, &err)`. The text is what serde wrote |
| `Clone`, `Drop`, `PartialEq` of the render grids | `badal_…_clone`, `badal_…_drop`, `badal_…_eq` |

```rust
let lcl = badal::cloud::lifting_condensation_level_exact(30.0, 20.0, 100_000.0)?;
```

```cyrius
var lcl: BadalLcl;
var err: BadalError;
badal_error_init(&err, 0);
if (badal_lifting_condensation_level_exact(&lcl, 30.0, 20.0, 100000.0, &err) != BADAL_ERR_NONE) {
    # badal_error_display(&err, &buf) gives 1.1.1's message
}
```

**Memory.** Numbers and the plain structs own nothing. The render grids, `BadalBuf` and `BadalError` own a block each: `_init` them once, with
an allocator or 0 for the freelist, and `_drop` them when done. Running out of memory is `BADAL_ERR_OUT_OF_MEMORY`, never an abort.

## Results that change

Every result is within 1 ulp of the exact one. Nearly all differences from 1.1.1 are in the last few digits. These are more, and
[conflicts.md](../development/conflicts.md) has every kind with both values:

| Call | 1.1.1 | 2.0.0 |
|---|---|---|
| wind chill from 4.8 to 4.828 km/h | the formula: −12.8 °C at −10 °C | the temperature: the formula starts above 3 mph |
| LCL, parcel temperature or surface lifted index with a dew point at or below −243.5 °C | a number | `BADAL_ERR_COMPUTATION`: that air has no vapour |
| pseudo-adiabat that starts below the air's own vapour pressure, or comes to it | a number | `BADAL_ERR_INVALID_PRESSURE` |
| psychrometric wet bulb in hot air at low pressure | an error where the iteration did not settle | the wet bulb |
| psychrometric wet bulb above 814 °C | a number | `BADAL_ERR_INVALID_TEMPERATURE`: there may be several, or none |
| Coriolis over a time that turns the wind by 2⁴⁰ rad, 240 million years | a wind | `BADAL_ERR_INVALID_PARAMETER`, the grid as it was |
| σ | 5.670374419e-8 | 2π⁵k⁴/(15h³c²), 5.6703744191844…e-8 |
| a knot, in the derecho parameters | 0.514444 m/s | 1852/3600 m/s |
| sounding CAPE and CIN | to about 4 digits | to the last |

## Calls that change

- `atmospheric_grid(nx, ny, &state, &config)` is `badal_atmospheric_grid(&out, nx, ny, &config, &err)`: 1.1.1 never read the state.
- `apply_coriolis` returned nothing; `badal_apply_coriolis` returns a code.
- The functions are slower, most by a factor of some hundreds. [The benchmarks](../benchmarks-rust-v-cyrius.md) have both columns. A caller that
  needs a function for every pixel or particle should tabulate it.
