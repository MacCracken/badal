# 002 — One error limit: 1 ulp of the exact result

**Status**: Accepted, 2026-12-22. Fixed before any function was ported or measured. It is never raised.

## Context

The goal of the library is accuracy, and the port was asked for one error limit that holds for every function. The Rust crate
had none: each function rounded wherever its formula happened to, an iteration stopped at a tolerance (1e-9 for the condensation
level, 1e-12 for the wet bulb), and an integration at a step ("converged to 1e-8 K").

The sibling ports hold a function to 16 ulp plus an allowance for how far half an ulp of input moves the result. That
allowance excuses a formula that loses digits where the question is sensitive, so a caller cannot tell from the limit alone how good
a number is.

## Decision

**Every f64 that a badal function computes is within 1 ulp of the exact result.** In full:

- *The exact result* is the documented formula in real arithmetic, at exactly the f64 inputs given, with each constant at
  exactly the decimal (or the expression) its source prints. An integral, a root and the solution of a differential equation are the
  mathematical ones, not those of a step or a tolerance.
- *1 ulp* is the distance between the two f64s around the exact result. So a result is always one of those two, and is the exact
  result itself where an f64 holds it.
- There is no allowance for sensitive inputs, for a root, for an integral, or for a function that is hard. A function that cannot
  meet the limit is not shipped.
- An f32 field of a render record is held to the same limit in its own format: within 1 ulp of f32.
- A decision (a class, a guard, which layer) is the one the exact value gives. A printed limit that an argument is compared with
  as it was given is the f64 nearest to it, so that a caller who writes 0.3 m/s gets the force that starts at 0.3 m/s; a value that
  is worked out first is compared with the limit's exact decimal.
- The same bits come out on every target.

The limit is about arithmetic. It says nothing of how well a model describes the air: a formula documented as simplified is computed
to 1 ulp and is as simplified as it was.

**Where it holds.** Every input for which the exact result and each quantity on the way to it lie between 1e-270 and 1e270 in
magnitude, or are 0. Past that a result is the IEEE one of the same formula: an infinity, a zero or a NaN where that is what is left, never a
silent wrong number of ordinary size.

Two functions refuse arguments of a size at which their question has no single answer, or none that an f64 can ask for:
`badal_wet_bulb_temperature_psychrometric` above 814 °C, and `badal_apply_coriolis` for a time that turns the wind by 2⁴⁰ rad or more.

**How it is checked.** `scripts/oracle/truth.cpp` works out each function in MPFR from the formula, shares no code with the
library, and measures the port's own output against it. The gate fails at the first result past 1 ulp. It draws arguments from the
ranges that weather has, and again with half of them from 1e-60 to 1e60, in 4,000-bit arithmetic. `tests/bits.tcyr` gives every
function arguments of any size and kind, infinities and NaNs among them, and holds the answers to one digest on every target.

## Consequences

- Formulas run in triple-double arithmetic (about 150 bits) and round once at the end ([ADR 004](004-triple-double-evaluation.md)).
  It costs microseconds where the crate took nanoseconds. Slower was accepted.
- Constants are kept to 150 bits, not as f64s.
- Iterations end at the root, and integrations carry their own error bound far below the last place of an f64.
- A caller needs one sentence to know how good any number is.

## Alternatives considered

- **16 ulp plus the input's spread**, the siblings' form. Rejected: looser, and the spread is unbounded where a result passes zero.
- **Correct rounding (½ ulp) of every function.** Rejected as a promise: for a formula of several inputs nobody can prove how close to a
  midpoint an exact result may come. It is what nearly every result is in practice, since the arithmetic errs by some 2⁻⁹⁰ of an ulp.
