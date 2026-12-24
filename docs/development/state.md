# badal — Current State

> Refreshed every release. CLAUDE.md is preferences/process/procedures
> (durable); this file is **state** (volatile).

## Version

**2.0.1**, dated 2026-12-23 in the changelog: the library in Cyrius, with the repairs of [an audit](../audit/2026-12-23-audit.md). A program takes
it by `tag = "2.0.1"`, which a push of the maintainer's tag releases. The Rust crate ends at 1.1.1.

## Toolchain

- **Cyrius pin**: 6.7.24, in `cyrius.cyml`

## Source

- 23 modules in `src/`: 21 in `dist/badal.cyr`, one each in `dist/badal-thermo.cyr` and `dist/badal-fluids.cyr`
- `rust-old/`: the crate, 1.1.1, frozen

## Accuracy

- The limit is 1 ulp for every function ([ADR 002](../adr/002-one-error-limit.md) says where it holds); no result of the last runs is past it
- 152 entries are judged: every public function that gives a number, the triple-double operations, and rows drawn close to where a function is hard
- Not promised: a lifted index closer to 0 than 1e-24 K, and the CAPE of a layer that lifts by less
- x86_64, aarch64 (under qemu) and Windows (under wine) give the same bits. No run was made on aarch64 or Windows hardware, or on macOS

## Tests

- 16 suites, 1,705 assertions, on x86_64, x86_64 with bounds checks, with logging compiled in, aarch64 and Windows
- 54 benches, one fuzzing harness
- Of the crate's 389 tests 388 are carried

## Dependencies

- hisab 3.6.0; ushma 2.0.1 (`badal-thermo`); pravash 2.0.1 (`badal-fluids`)
- stdlib: see `[deps]` in `cyrius.cyml`

## Consumers

kiran, joshua, bhava, pavan, goonj, prakash, vanaspati. vanaspati takes badal for its weather bridge.

The marketplace recipe is `marketplace/badal.cyml` in the zugot repository. It is still that of the Rust crate 1.1.0.

## Next

[roadmap.md](roadmap.md).
