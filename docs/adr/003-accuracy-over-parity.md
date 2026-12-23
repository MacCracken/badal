# 003 — Accuracy over parity

**Status**: Accepted, 2026-12-22.

## Context

A port is usually checked against what it was ported from. The purpose of this one is accuracy, and the crate is out by more than 1 ulp in 95
of the 108 functions that the oracle samples. A test that replays the crate's numbers would hold the port to its errors.

## Decision

- **The crate says what there is; exact mathematics and cited sources say what is right.** Where they differ, accuracy wins, and the
  difference is written down with both values.
- **Truth is worked out, never copied from an implementation.** `scripts/oracle/truth.cpp` evaluates each documented formula in 500-bit
  arithmetic (MPFR). It shares no code with the library, and its methods differ where a method matters: the pseudo-adiabat is a Taylor
  series here and an extrapolated midpoint rule there, and the condensation level is found by Newton here and by bisection and secants there.
- **A constant is the decimal, or the expression, that its source prints**, not an f64 near it. σ is 2π⁵k⁴/(15h³c²) with the SI's exact h, c
  and k; a knot is 1852/3600 m/s.
- **A guard decides as the exact value would.**
- **A model documented as simplified is ported as it is.** 1.1.1's rain rates, its 0.608, its two fixed lapse rates and the like are not
  errors but choices, and they stay. Better ones are listed in the [roadmap](../development/roadmap.md), to be added beside them.

## Consequences

- Results differ from 1.1.1's, nearly always in the last places. The [register](../development/conflicts.md) has each kind, both values, and
  the few that are more.
- The crate's tests are carried with their own tolerances. All of them hold.
- A difference between the port and the crate is never by itself a reason to change the port.

## Alternatives considered

- **Bit parity with the crate**, as an option. It would mean shipping known errors under a flag, and keeping them right.
- **Replace the simplified models now.** It would mix two changes: a user could not tell a better number from a different model.
