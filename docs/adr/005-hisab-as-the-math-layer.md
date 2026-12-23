# 005 — hisab as the math layer, and where the limit stops it

**Status**: Accepted, 2026-12-22.

## Context

badal stands on hisab for its mathematics, and is to go on doing so. The crate uses hisab's vectors and noise, and also its bisection, its
Newton iteration, its Runge-Kutta steps and its Gauss-Legendre rules.

hisab 3.6.0's solvers take and give f64s, so what they return can be no better than f64 evaluations of the function being solved, stopped
at a tolerance. [ADR 002](002-one-error-limit.md) allows 1 ulp after everything. The two do not fit: 1.1.1's height of a condensation level,
found with hisab, is 1262.996219164524 m, and the exact one is 1262.9962192570873 m.

## Decision

- **hisab is badal's vectors and its noise**: `HVec2d` in the public interface, Perlin's permutation and slopes, and PCG32.
- **Roots, the adiabat and the integrals are badal's own**, in triple-double ([ADR 004](004-triple-double-evaluation.md)), until hisab has
  solvers that work past f64s. Each is marked `UPSTREAM(Ln)` in the source, with a row in the [ledger](../development/upstream-gaps.md) that
  says what hisab would need.

## Consequences

- badal keeps some 450 lines that belong in hisab. When a gap closes there, the stand-in goes.
- The dependency is never dropped because less of it is used for now.

## Alternatives considered

- **Use hisab's solvers and exempt what they return.** The limit is for every function; an exemption would raise it.
- **Refine hisab's f64 root afterwards.** The refining is the part that needs the precision, so hisab's call would be there for show.
- **Leave hisab out.** It is the layer every AGNOS library shares.
