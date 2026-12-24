# Getting started with badal

To use the library, see the [README](../../README.md); coming from the Rust crate, the [migration guide](migration-2.0.md). This page is for
work on badal itself.

## Build

```sh
cyrius deps                                                    # fills lib/ from the lock
cyrius test                                                    # the suites, on x86_64
cyrius build docs/examples/basic.cyr build/basic && ./build/basic
```

## Check

| Command | What it does | About |
|---|---|---|
| `bash scripts/suites.sh elf bounds logging aarch64 pe` | the suites on five builds, several at once | 2 min |
| `bash scripts/oracle/truth.sh --targets elf,aarch64,pe` | every function against MPFR, and the same bits on each target | 1 min |
| `bash scripts/oracle/truth.sh --wide 60` | the same with arguments from 1e-60 to 1e60 | 1 min |
| `cyrius fuzz --poison=ab --bounds` | damaged JSON | 10 s |
| `bash scripts/hygiene.sh` | format, lint, documentation, vet, `#must_use` | 10 s |
| `bash scripts/gates.sh` | all of that and the rest | 5 to 11 min |
| `bash scripts/gates.sh aarch64` | the part of one target, as a job of CI runs it: `elf`, `aarch64` or `pe` | 2 to 9 min |

After a change of the toolchain's pin, `bash scripts/toolchain.sh --pin` writes the new release's sum for CI.

## Layout

- `src/` — the library, in the order of `[lib] modules` in `cyrius.cyml`. `src/main.cyr` only makes `cyrius build` compile it.
- `dist/` — the bundles, written by `cyrius distlib --all`, which programs take.
- `tests/` — suites (`.tcyr`), benches (`.bcyr`), fuzzing (`.fcyr`); `functions.cyr` calls any function by name, for the oracle too.
- `scripts/oracle/` — the truth, the constants, and the crate's side of each conflict.
- `rust-old/` — the Rust crate, 1.1.1, frozen.

Adding a function: [CONTRIBUTING.md](../../CONTRIBUTING.md).
