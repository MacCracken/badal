# badal — Current State

> Refreshed every release. CLAUDE.md is preferences/process/procedures
> (durable); this file is **state** (volatile).

## Version

**2.0.0**, the port to Cyrius, dated 2026-12-23 in the changelog. The commit and the tag are the maintainer's; the tag starts the release, and
the manifests that take badal by `tag = "2.0.0"` resolve once it is pushed. The Rust crate ends at 1.1.1.

## Toolchain

- **Cyrius pin**: 6.7.24, in `cyrius.cyml`

## Source

- 22 modules in `src/`: 20 in `dist/badal.cyr`, one each in `dist/badal-thermo.cyr` and `dist/badal-fluids.cyr`
- `rust-old/`: the crate, 1.1.1, frozen

## Accuracy

- The limit is 1 ulp for every function ([ADR 002](../adr/002-one-error-limit.md)); no result of the last runs is past it
- 131 entries are judged: 108 functions, the triple-double operations, and rows drawn close to where a function is hard
- x86_64, aarch64 (under qemu) and Windows (under wine) give the same bits. No run was made on aarch64 or Windows hardware, or on macOS

## Tests

- 13 suites, 1,045 assertions, on x86_64, x86_64 with bounds checks, with logging compiled in, aarch64 and Windows
- 54 benches, one fuzzing harness
- Of the crate's 389 tests 388 are carried

## Dependencies

- hisab 3.6.0; ushma 2.0.1 (`badal-thermo`); pravash 2.0.1 (`badal-fluids`)
- stdlib: see `[deps]` in `cyrius.cyml`

## Consumers

kiran, joshua, bhava, pavan, goonj, prakash, vanaspati. None takes 2.0.0 yet.

## Next

[roadmap.md](roadmap.md).
