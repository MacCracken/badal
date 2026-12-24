# Upstream gaps

What badal does itself because the library it belongs in cannot yet. Each is marked `UPSTREAM(Ln)` where it stands in `src/`. When a gap
closes, the stand-in goes, and the truth gate says whether the replacement is as good.

| | Library | What is missing | What badal does | Where | What would close it |
|---|---|---|---|---|---|
| L1 | hisab 3.6.0 | `num_newton` and `num_bisection` take a function of one f64, with no context to pass it, and stop at an f64's precision | Newton's method inside a bracket, in triple-double, for a function of a context | `_badal_td_root`, src/td.cyr | a root finder that takes a context pointer and works in two or three f64s |
| L2 | hisab 3.6.0 | `num_rk4_steps` and `ode_dopri45` work in f64s, to a dozen digits | a Taylor series whose length sets the step | src/adiabat.cyr | an integrator in extended precision with an error bound |
| L3 | hisab 3.6.0 | `calc_integral_gauss_legendre` takes a context but samples and sums f64s, on panels the caller counts | a 20-point rule in triple-double, halved until it settles | `_badal_sunlight_integral`, src/radiation.cyr | an adaptive rule in extended precision |
| L4 | hisab 3.6.0 | `pcg32_new` has one stream, and allocates | sets up the generator's two words itself, on the crate's stream, and steps it with hisab's `pcg32_next` | src/soorat.cyr | a constructor with a stream, into the caller's memory |
| L5 | hisab 3.6.0 | `perlin_2d` and `fbm_2d` take and give f64s | the same noise in triple-double, on hisab's `noise_perm` | `_badal_noise_td`, src/soorat.cyr | noise in extended precision |
| L6 | ushma 2.0.1 | `us_conduction` and `us_radiation` work in f64s, the second with σ to 10 digits (5.670374419e-8) | asks them whether they refuse the arguments, and works out the flux itself in triple-double | `badal_ground_heat_flux`, `badal_radiative_cooling`, src/thermal.cyr | results in extended precision, and σ from its expression |

None of these is a fault in hisab or in ushma. An f64 solver is what most callers want; badal's limit is what asks for more.
