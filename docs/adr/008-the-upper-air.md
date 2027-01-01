# 008 — The upper air: new functions by geometric height, beside the old ones

**Status**: Accepted, 2027-01-01. The maintainer chose between this, functions from 86 km on only, and the new air in the old functions.

## Context

falak needs the air of a low orbit, for its drag and for how long it lasts, and pavan has the same wish. badal's standard atmosphere ends at 84.852 km, but its functions answer above that, with the temperature of that
height held. At 200 km `badal_standard_density` gives 1.5e-14 kg/m³ where the U.S. Standard Atmosphere, 1976, has 2.5e-10, and at 400 km 5e-29 for 2.8e-12. Programs may have those numbers in them.

The old functions take geopotential metres. The standard's upper part is made for geometric ones.

## Decision

- **Four functions of their own**, `badal_us76_temperature`, `_pressure`, `_density` and `_composition`, for the whole standard by geometric height, from the ground to 1000 km. Below 86 km they are the old functions at the geopotential
  altitude, and from there on the standard's upper air. One call answers at any height, and no caller has to know where the border is.
- **The old functions keep every bit**, and the comments of `badal_standard_temperature`, `_pressure` and `_density` name the new ones.
- **Above 1000 km there is no answer**: a NaN, or `BADAL_ERR_INVALID_ALTITUDE` for the composition. The standard ends there.
- **The standard as its tables have it.** Where its text says two things, the tables decide ([math.md](../architecture/math.md#the-air-from-86-to-1000-km--us-standard-atmosphere-1976) has each case).
- **The differential equations are solved once**, by `scripts/oracle/constants.py`, to some 60 digits. The library reads the solution as Chebyshev polynomials: 2,700 f64s, some 22 KB.

## Consequences

- **Positive**: falak and pavan call one function with the height they have. A program changes nothing else.
- **Negative**: two functions for one question, and the old one stays wrong high up. At 86 km the new ones have the standard's own step, 0.08 K in the temperature and 2 parts in 100,000 in the density.
- **Neutral**: pressure and density altitude are the inverse of the old functions, and end where they do. Nobody has asked for the inverse of the new ones.

## Alternatives considered

- **New functions from 86 km on only, a NaN below.** Each caller would write the border and the change of height for itself, and one that forgets gets a NaN at launch.
- **The new air in the old functions.** One function for everything, but another answer from the same call, which ADR 003 and 006 rule out within 2.x, and the two inverse functions would have to follow.
- **Solving the equations at each call**, from stored heights by a Taylor series. It was built first: 1.9 ms a call, where the polynomials take 36 µs, both on a busy machine.
- **A model with the sun's activity**, such as NRLMSISE-00. falak's roadmap has it as an item of its own, and it needs the day's solar flux, which badal has not.
