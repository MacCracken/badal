# badal — Current State

> Refreshed every release. CLAUDE.md is preferences/process/procedures
> (durable); this file is **state** (volatile).

## Version

**2.2.0**, dated 2026-12-24 in the changelog: the library in Cyrius, with the bridges to the other AGNOS libraries ([guide](../guides/bridges.md)) and, since 2.2.0, better
models of moist air. A program takes it by `tag = "2.2.0"`, which a push of the maintainer's tag releases. The Rust crate ends at 1.1.1.

## Toolchain

- **Cyrius pin**: 6.7.24, in `cyrius.cyml`

## Source

- 26 modules in `src/`: 24 in `dist/badal.cyr`, one each in `dist/badal-thermo.cyr` and `dist/badal-fluids.cyr`
- `rust-old/`: the crate, 1.1.1, frozen

## Accuracy

- The limit is 1 ulp for every function ([ADR 002](../adr/002-one-error-limit.md) says where it holds); no result of the last runs is past it
- 176 entries are judged: every public function that gives a number, the triple-double operations, and rows drawn close to where a function is hard
- Not promised: a lifted index closer to 0 than 1e-24 K, and the CAPE of a layer that lifts by less
- x86_64, aarch64 (under qemu) and Windows (under wine) give the same bits. No run was made on aarch64 or Windows hardware, or on macOS

## Tests

- 19 suites, 2,393 assertions, on x86_64, x86_64 with bounds checks, with logging compiled in, aarch64 and Windows
- 71 benches, 54 of them the crate's, and one fuzzing harness
- Four examples, compared with what they have to print on three targets
- Of the crate's 389 tests 388 are carried

## Dependencies

- hisab 3.6.0; ushma 2.0.1 (`badal-thermo`); pravash 2.0.1 (`badal-fluids`)
- stdlib: see `[deps]` in `cyrius.cyml`

## Consumers

vanaspati and khanij take badal for a weather bundle of theirs. bhava, pavan, garjan, goonj and prakash take its numbers, and do not call it. kiran is still
Rust and has the crate 1.1 as an option.

The marketplace recipe is `marketplace/badal.cyml` in the zugot repository. It is still that of the Rust crate 1.1.0.

## Next

2.3.x, the upper air: the [roadmap](roadmap.md) has it and the themes after it.
