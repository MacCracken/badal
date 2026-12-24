# 006 — Bridges: plain numbers in the core, a bundle where a partner's record changes

**Status**: Accepted, 2026-12-24. The maintainer chose the seven parts of 2.1.0.

## Context

badal stands between other AGNOS libraries: ushma heats a road, pravash moves water, bhava asks what the weather does to a mood, garjan plays
the rain. Up to 2.0.1 it had two bundles on a partner, `thermo` and `fluids`, a module of plain-number conversions, `src/bridge.cyr`, and no
rule about which belongs where. Three things followed:

- Seven of the nine functions of `badal-thermo` used nothing of ushma. A program that wanted the evapotranspiration of a field vendored a library
  of heat transfer for it.
- What a partner needs from the weather was missing, and programs made it up: a constant film coefficient for the ground, a fluid solver's settings by
  hand, a density without the water vapour.
- How the libraries fit together stood only in the guides of the others.

The siblings have settled how such bridges are built (falak's ADR 012, vanaspati's and pavan's 004) and who owns one (dravya's 004).

## Decision

- **Plain numbers belong in the core.** What a partner needs as a number is a function of `dist/badal.cyr`, which names no partner in its code. The
  comment says what the other side's number means where that is easily mistaken, and [the guide](../guides/bridges.md) has the recipe.
- **A bundle where a partner's record is read or changed**: `dist/badal-thermo.cyr` on ushma, `dist/badal-fluids.cyr` on pravash. The partner is an
  optional dependency at a released tag. The names are the features', and say the subject.
- **Of two libraries at most one depends on the other.** khanij and vanaspati have bundles on badal, so badal has none on them.
- **A bridge answers what neither library answers alone.** It offers no second version of a partner's function. Sound's absorption at another
  pressure is goonj's, the colour of the sky is prakash's, a Sun to the second of arc is jyotish's.
- **The one error limit** ([ADR 002](002-one-error-limit.md)) holds for a bridge as for the core, from the function's arguments and the numbers in the
  partner's record to the answer. What the partner makes of it is the partner's.
- **What 2.0.1 computes, 2.1.0 does to the bit.** A better answer comes beside the old one under a name of its own, and the old one's comment points
  to it.

| Part of 2.1.0 | Where | For |
|---|---|---|
| The Sun at an instant and a place | core, `src/sun.cyr` | whoever has a clock and a map; the ground |
| The weather on a surface: `badal_ground_weather` | `badal-thermo` | ushma's grid |
| The sky's emissivity | core | the ground at night |
| Ground under a flood: `badal_flood_ground` | `badal-fluids` | pravash's shallow water |
| Moist air's density | core | pavan |
| The weather in a word, daylight in lux | core, `src/condition.cyr` | bhava, kiran |
| The seven functions of `badal-thermo` that need no ushma | core, `src/surface.cyr` | whoever wants ET₀ |

### Choices within them

- **The film coefficient is an argument** of `badal_ground_weather`. The radiation is worked out there, and Jürges' 5.7 + 3.8 V may hold radiation already;
  the literature says "may". The library does not choose for the caller.
- **Thunder is an argument** of `badal_weather_condition`. No source was found that has every shower from a cumulonimbus thunder.
- **The Sun ends at 2,000 years** on either side of 2000. The Naval Observatory's formula is good to an arcminute for two centuries and gets
  worse slowly; past the range the answer is a NaN and not a guess.

## Consequences

- A program that uses no bridge changes only its tag. With `dce = true` on x86_64 it has no new code; on aarch64 and Windows, whose builds keep what is
  not called, it grows by the new functions of the core.
- A program that includes `badal-thermo` finds the seven functions as before, since that bundle never compiled without the core. One that wants only them can
  leave out the bundle and ushma.
- `cyrius distlib --all` ends with status 1: it compiles each bundle alone, and a bridge's needs the core's. `cyrius distlib --check` ends with 0.
- A partner's new release reaches badal when its tag is moved here.

## Alternatives considered

- **Bundles for bhava, garjan, goonj, prakash and jyotish.** Everything they exchange with badal is a number. A bundle would tie each release to a tag of
  theirs, and some bring a hisab on which badal does not compile.
- **Better settings in `badal_flood_from_rainfall`.** Right for new programs, and another answer for those that exist.
- **A function that gives the ground's temperature in one call.** The program has the grid, and may want a layer of snow or a day of another length.
- **Light on other planets, the reach of a sound, starlight through the air, one felt temperature.** Studied, and left out: no library or program asks for
  them, or a sibling has them.
