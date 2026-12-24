# Contributing to badal

Thank you for considering a contribution! This document covers the development
workflow, coding standards, and review process.

## Development Setup

```bash
git clone https://github.com/MacCracken/badal.git
cd badal
cyrius deps            # fills lib/; the toolchain is pinned in cyrius.cyml
cyrius test
```

The gates also need `g++`, MPFR and GMP with their headers, Python 3, `qemu-aarch64` and `wine`.

## Pull Request Process

1. **Fork and branch** — create a feature branch from `main`.
2. **Keep commits focused** — one logical change per commit.
3. **Write tests** — new features require tests; bug fixes require a regression
   test.
4. **Run the gates locally** before pushing:
   ```bash
   bash scripts/gates.sh        # the truth, the bundles, the suites on five builds, hygiene, benches, fuzzing
   ```
5. **Open a PR** against `main` with a clear description of the change.
6. **Address review feedback** — maintainers may request changes before merging.

## A new function, or a changed one

1. Write its truth first: the formula in MPFR, from its source, in `scripts/oracle/truth_*.cpp`, with the ranges of its arguments
   and the places where it is likely to fail.
2. Write the function in triple-double, rounded once at the end ([ADR 004](docs/adr/004-triple-double-evaluation.md)). A new constant goes into
   `scripts/oracle/constants.py`, as its source prints it.
3. Give it a name in `tests/functions.cyr`. A full run of `truth.sh` refuses a public function without a name there or without a truth. Where its
   terms can cancel, or its formula changes, add a `tie` in `scripts/oracle/truth.cpp`, so that arguments are drawn there. Then run
   ```bash
   bash scripts/oracle/truth.sh --only badal_name --targets elf,aarch64,pe
   bash scripts/oracle/truth.sh --only badal_name --wide 60
   ```
   **No result may be more than 1 ulp from the exact one, and the limit is never raised**
   ([ADR 002](docs/adr/002-one-error-limit.md)). If it cannot be met, the function is not ready.
   One seed proves little: run several, and many rows. A row that was ever wrong goes into `scripts/oracle/cases.txt`, with
   its part after a `#`: `# - | why` for one that is no conflict with 1.1.1.
4. `bash scripts/oracle/truth.sh --golden write`, and put the digest that `tests/bits.tcyr` prints into it, when answers were meant to change.
   A new suite is named in `scripts/suites.sh` with its number of assertions; raise the number when a suite grows.
5. Put the formula and its source in [math.md](docs/architecture/math.md).
6. `cyrius distlib --all` writes the bundles. It exits 1, since the two bridges do not compile without the core.

## Code Style

- `cyrius fmt` and `cyrius lint`, with no warning; `bash scripts/hygiene.sh` checks all of it.
- Every function of `src/` has a comment that says what it gives, in which units, and when it refuses.
- `#must_use` on pure functions. Every f64 is typed: an untyped call in `*` or `+` is taken for an integer.
- Meteorological values must cite WMO/NWS standards or published references.
- No file of `src/` includes another; their order is in `cyrius.cyml`.

## Commit Messages

Use clear, imperative-mood commit messages:

```
add Penman-Monteith evapotranspiration

fix SCP normalization to match SPC conventions
```

## License

By contributing, you agree that your contributions will be licensed under the
same license as the project (see [LICENSE](LICENSE)).
