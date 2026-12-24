# 002 — One error limit: 1 ulp of the exact result

**Status**: Accepted, 2026-12-22. Fixed before any function was ported or measured. It is never raised. Amended 2026-12-23, with 2.0.1:
where it holds, and what stands at an edge.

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
  meet the limit is not shipped. The one place where a difference is not promised to it is named under *Where it holds*.
- An f32 field of a render record is held to the same limit in its own format: within 1 ulp of f32.
- A decision (a class, a guard, which layer) is the one the exact value gives. A printed limit that an argument is compared with
  as it was given is the f64 nearest to it, so that a caller who writes 0.3 m/s gets the force that starts at 0.3 m/s; a value that
  is worked out first is compared with the limit's exact decimal.
- The same bits come out on every target.

**At an edge.** Where the formula has a value or a limit at an argument, that is the answer: a pressure altitude at 0 Pa is +∞. A NaN that the
answer depends on gives a NaN, except from the functions that name a class, which have a "none" for it, and where a comment says otherwise (a
NaN rain rate is no rain). Where the formula has no value, 1.x's documented 0 stays and the comment names it, unless that number would pass
for a measurement (0 m, a QNH of 101325 Pa, the station's own pressure, dry air): then the answer is a NaN.

The limit is about arithmetic. It says nothing of how well a model describes the air: a formula documented as simplified is computed
to 1 ulp and is as simplified as it was.

**Where it holds.** Every input for which the exact result and each quantity on the way to it lie between 1e-270 and 1e270 in
magnitude, or are 0. The quantities on the way are the library's: it may multiply two factors before it divides. Past that range nothing is
promised. A result may be an infinity, a zero or a NaN, and where a product on the way is below 1e-270 it may be a number of ordinary size
whose last digits are wrong, or 0: `badal_bulk_richardson_number(4.1e-240, 1.7e-150)` is 0 and exactly 2.8e60, since the square of its wind is
2.9e-300. No weather comes near that range.

*A difference between a parcel's temperature and its surroundings'* holds where it is 0 or more than 1e-24 K. The parcel's temperature is the
solution of a differential equation, worked out to 2⁻¹⁴⁴ of itself for air under 1000 °C, and no fixed precision settles the last digit of an
arbitrarily small rest. This concerns `badal_lifted_index_from_surface` for an index closer to 0 than that, and `badal_sounding_cape_cin`
where the greatest lift of a buoyant layer is smaller. The 2⁻¹⁴⁴ is the worst that was measured, in 5,434 rows, not a proof.

*The caller's thread* has to round to nearest, as every thread does that nobody has told otherwise. In another rounding mode the triple-doubles
do not hold their digits, and some functions may not end. A thread that flushes subnormal numbers to zero, as games and audio programs
do, gets the same bits for all arguments and results in the range above; a subnormal argument or f32 result counts as 0 there. A grid's
wind of 1e-39 m/s is 0 as an f32 then.

One function refuses arguments of a size at which its question has no single answer: `badal_wet_bulb_temperature_psychrometric` above
1075 °C, where the latent heat of ASHRAE's balance ends.

**How it is checked.** `scripts/oracle/truth.cpp` works out each function in MPFR from the formula, shares no code with the
library, and measures the port's own output against it. The gate fails at the first result past 1 ulp. It also fails at the first that is more
than 0.500001 ulp off: one rounding of a triple-double cannot be, so such a result has lost digits on the way, long before it is past the limit.
It draws arguments from the ranges that weather has, and again, in 4,000-bit arithmetic, with half of them from 1e-60 to 1e60, and from 1e-270 to
1e270. One row in eight of
the functions whose terms can cancel is drawn where they do, and about one in 128 has a NaN in one place. A public function without a truth fails
the gate. `tests/bits.tcyr` gives every function arguments of any size and kind, infinities and NaNs among them, and holds the answers to one
digest on every target. `tests/flush.tcyr` asks for the golden rows' bits with subnormals flushed to zero.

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
