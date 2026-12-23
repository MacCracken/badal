# 001 — Port to Cyrius

**Status**: Accepted, 2026-12-22.

## Context

badal 1.1.1 is a Rust crate on hisab, pravash and ushma, all of which are now Cyrius libraries, and its consumers are moving too.

## Decision

badal is ported to Cyrius, pinned at 6.7.24, with every feature of 1.1.1.

- The Rust tree is frozen in `rust-old/`. It says which functions, fields, guards and messages there are, and it is run for one thing
  only: the crate's side of each conflict in [conflicts.md](../development/conflicts.md). It never says what a number should be
  ([ADR 003](003-accuracy-over-parity.md)).
- Names are `badal_*`, `Badal*` and `BADAL_*`. A function that can fail returns a `BADAL_ERR_*` code, writes its result through a pointer,
  leaves that as it was when it refuses, and explains itself in a `BadalError` when it is given one.
- `src/` files include nothing. `cyrius distlib` joins them into `dist/badal.cyr`, and the crate's features `thermo` and `fluids` become
  bundles of their own, `dist/badal-thermo.cyr` on ushma and `dist/badal-fluids.cyr` on pravash, so that a program without them vendors
  neither library. `soorat-compat` is in the core: it needs nothing more. `logging` is `-D BADAL_LOGGING`.
- Of the crate's 389 tests 388 have a counterpart, and so have its 54 benches; `scripts/rust_tests.py` checks the list. The one that is
  not carried, `hisab_error_converts`, is about Rust's `From`.

## Consequences

- **Positive**: one toolchain for badal and what it stands on, and bits that do not depend on a C library or a compiler's choice of
  instructions.
- **Negative**: the crate's users move by hand ([migration guide](../guides/migration-2.0.md)). It gets no more releases.

## Alternatives considered

- **Call the Rust crate from Cyrius.** It would keep two toolchains and the crate's errors.
- **One bundle for everything.** Every program would vendor ushma and pravash.
