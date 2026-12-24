# Badal Roadmap

What is left to do, by release. What is done is in the [changelog](../../CHANGELOG.md), and how things stand in [state.md](state.md).

- **A minor release has one theme.** The numbers are an order, not a promise: whoever needs a later theme first can have it first, once what it stands on is there.
  A theme may take several releases.
- **A better model comes beside the old one, under a name of its own** ([ADR 003](../adr/003-accuracy-over-parity.md)). Within 2.x no name and no argument is taken away.
- **Every function keeps the one limit**, 1 ulp and the same bits on every target ([ADR 002](../adr/002-one-error-limit.md)), and comes with a truth, tests and a bench.
- **Sources come first.** The names and years below are leads, not citations: each source is read before a number of it is used.

| Release | Theme | Stands on |
|---|---|---|
| [2.2.x](#22x--moist-air) | Moist air | |
| [2.3.x](#23x--the-upper-air) | The upper air, to 1000 km | |
| [2.4.x](#24x--soundings-and-storms) | Soundings and storms | 2.2.x |
| [2.5.x](#25x--rain-snow-and-fog) | Rain, snow and fog | 2.2.x, 2.4.x |
| [2.6.x](#26x--the-sun-and-the-sky) | The sun and the sky | |
| [2.7.x](#27x--the-ground-and-the-winds-it-makes) | The ground and the winds it makes | 2.2.x, 2.6.x |
| [2.8.x](#28x--weather-in-pravashs-grids) | Weather in pravash's grids | |
| [2.x.x](#2xx--with-any-release) | With any release | |

## 2.2.x — Moist air

First, since three of the later themes stand on it: 2.4.x, 2.5.x and 2.7.x.

| Today | Better | Module |
|---|---|---|
| Vapour pressure: Bolton (1980), over water only | Wexler/Hardy or IAPWS over water, Murphy & Koop (2005) over ice, and with it a frost point | moisture |
| Virtual temperature: 1 + 0.608 q | The ratio of the gas constants in full | atmosphere |
| Speed of sound: 331.3 + 0.606 T + 0.0124 RH | √(γ R T) of moist air as an ideal gas; Cramer (1993) to compare with | bridge |
| Sea-level pressure without WMO's humidity term, e_s·C_h | With it | pressure |
| Condensation level: Espy's 125 m a degree, or `badal_lifting_condensation_level_exact` with dry air's heat capacity | Romps (2017), a closed form with the heat capacities of moist air | cloud |

## 2.3.x — The upper air

- [ ] US76's upper atmosphere, from 86 to 1000 km: temperature, density, pressure and composition (atmosphere)

falak's roadmap waits for it, for the drag on a low orbit and how long the orbit lasts, and pavan's has the same item. badal keeps the temperature of 84.852 km above that
height, which gives 1.5e-14 kg/m³ at 200 km and 5e-29 at 400: no orbit would feel it. How the new functions join `badal_standard_density` and its neighbours, which have
an answer up there today, is to be decided first.

## 2.4.x — Soundings and storms

| Today | Better | Module |
|---|---|---|
| Pseudo-adiabat with constant L and cp | L(T), and the heat of the vapour | stability |
| `badal_sounding_cape_cin`: the parcel at the ground, temperatures not virtual | Virtual temperatures, and mixed-layer and most-unstable parcels | stability |
| Stability class of saturated air by a fixed 6 °C/km | By `badal_moist_adiabatic_lapse_rate` at the air's own temperature and pressure | stability |
| Freezing level at 6.5 °C/km from the ground | From a sounding | precipitation |
| SCP and STP without the CIN terms | The Storm Prediction Center's current forms, −40/muCIN and (200 + CIN)/150 | severe |

- [ ] Equivalent potential temperature, θ_e: the pseudo-adiabat it needs is there (atmosphere)
- [ ] SHIP, the significant hail parameter, on the most-unstable parcel (severe)

## 2.5.x — Rain, snow and fog

| Today | Better | Module |
|---|---|---|
| Rain rate from CAPE and the kind of cloud | A scheme on moisture flux or precipitable water | precipitation |
| Snow ratio in three steps of temperature | One with humidity and the profile (Roebber et al., 2003) | precipitation |

- [ ] Visibility from fog, rain and snow, for `badal_weather_condition` (condition)
- [ ] `BADAL_PRECIPITATION_*` to the codes of the rain map, 0 rain, 1 snow, 2 sleet and 3 hail (soorat)

## 2.6.x — The sun and the sky

| Today | Better | Module |
|---|---|---|
| Clear sky: S τ cos z, with one τ for every height of the sun; the day's sum, `badal_clear_sky_insolation_daily`, has the direct beam alone | Direct and diffuse light by the air's path: Bird & Hulstrom (1981) or Ineichen & Perez (2002) | radiation |
| Direct and diffuse shares by cloud cover alone | Erbs et al. (1982), by the clearness index | bridge |

- [ ] In the guide: which functions take the light of another star, or serve another planet (docs)

## 2.7.x — The ground and the winds it makes

The transfer coefficients come first: the day's range and the frost stand on them.

| Today | Better | Module |
|---|---|---|
| Heat and vapour carried by a fixed 0.003, or by Jürges's 5.7 + 3.8 V | Coefficients from the roughness and the stability (Monin-Obukhov) | surface |
| Day's range of temperature: one mixed layer over six hours | A surface energy balance through the day, as [ground.cyr](../examples/ground.cyr) has it on ushma's grid | radiation |
| Frost risk by a rough rule that counts the days of a northern year | Radiative cooling, with the frost point and the wind | bridge |
| Sea breeze as a gravity current, slope wind without friction | Scalings with friction and entrainment (Steyn 2003; Prandtl's slope flow) | mesoscale |
| Heat island: Oke's exponent on a scale of its own | Oke (1973), P^0.27/(4.04 ū^0.56) | mesoscale |

- [ ] Foehn and chinook winds (mesoscale)

## 2.8.x — Weather in pravash's grids

- [ ] The wind of a pressure map, put into a grid's cells: `badal_geostrophic_wind` gives one, and pravash's step takes that of `badal_apply_pressure_gradient` out
  again (coupling)
- [ ] A stratified background for convection in a vertical slice, dθ′/dt = −w ∂θ̄/∂z (coupling)

## 2.x.x — With any release

Small, and standing on nothing above:

- [ ] Wind chill in winds up to 3 mph, by Environment Canada's second equation; its limits are to be checked at the source (wind)
- [ ] A run on aarch64 and Windows hardware, and on macOS: so far qemu and wine have stood in for the first two
- [ ] What the [audit](../audit/2026-12-23-audit.md) of 2.0.0 left open: planted faults as a test of the gates themselves, and the sources that could not be opened

When another library moves:

- **hisab and ushma**: the six gaps of [upstream-gaps.md](upstream-gaps.md). As one closes, badal's stand-in goes, if the truth gate finds the replacement as good.
- **pravash**: four reports of 2026-12-24, on its damping, thin water, steep beds and draining edges. As they close, `badal_flood_ground` and the
  [guide](../guides/bridges.md)'s traps are looked at again.
- **goonj, garjan and prakash**: seven reports of the same day. A trap of the guide that one of them explains goes with it.
- **ushma, garjan, naad and goonj** ask for a hisab before 3.6.0. Once they all ask for 3.6.0, badal need not stand first in a manifest.
