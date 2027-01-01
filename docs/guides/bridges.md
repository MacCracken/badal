# Bridges: badal beside the other libraries

What each AGNOS library takes from the weather, how to hand it over, and what is easily mistaken on the way. Why it is built like this:
[ADR 006](../adr/006-bridges.md). The formulas are in [math.md](../architecture/math.md).

| Library | Takes | With | Bundle |
|---|---|---|---|
| ushma | the weather on a surface | `badal_ground_weather`, `badal_ground_heat_flux`, `badal_radiative_cooling` | `dist/badal-thermo.cyr` |
| pravash | rain, ground, the Earth's turning | `badal_flood_from_rainfall`, `badal_flood_ground`, `badal_apply_coriolis` … | `dist/badal-fluids.cyr` |
| pavan | the air's density, the wind | `badal_atmospheric_state_moist_density`, `badal_wind_at_height` | the core |
| falak | the air of a low orbit | `badal_us76_density` | the core |
| kiran, soorat | clouds to see, and their shadows | `badal_cloud_extinction`, `badal_cloud_layer_optical_depth` | the core |
| bhava | nine numbers of the surroundings | `badal_weather_condition`, `badal_irradiance_to_illuminance` … | the core |
| garjan, goonj | rain, what falls, a threat, the air | `badal_classify_intensity`, `badal_classify_threat`, the state | the core |
| prakash | density, the air above, cloud cover | the state, `badal_altitude_to_rayleigh_scale`, `badal_cloud_cover_to_radiation_split` | the core |
| vanaspati, khanij | the climate, the state of the air | bundles of theirs, which read badal's state | the core |

**In every manifest `[deps.badal]` stands before the other libraries**, and behind hisab alone, at 3.6.0, in a program that uses hisab itself. The first library that asks for hisab decides its version, and badal needs 3.6.0; ushma 2.0.1 asks for
3.4.1, and garjan 2.8.0, naad and goonj 2.3.2 for 3.5.0. With one of these four before badal the build ends in `unknown type 'HVec2d'`. The
[migration guide](migration-2.0.md) has a whole manifest.

## Units

| Where | badal | The other side |
|---|---|---|
| Temperature | kelvins in a state, in fluxes and radiation; °C where the parameter says `celsius` or `_c` | ushma K; bhava, garjan and goonj °C |
| Pressure | Pa | bhava hPa **at sea level**; goonj's `pressure_to_atm` hPa |
| Vapour pressure | Pa: `badal_vapor_pressure_over_water(celsius) * percent / 100.0`, for the virtual temperature, the speed of sound and the sea-level pressure of moist air | |
| Wind | m/s; `badal_wind_chill` alone km/h | bhava, pavan m/s |
| Humidity | percent | percent in bhava, goonj and prakash; vanaspati's core takes a fraction, which its weather bundle makes |
| Lapse rate | above 0 where the air cools with height | goonj: the change with height, so below 0 |
| Longitude, azimuth | radians, east positive; from north through east | |
| Time of `badal_sun_*` | a Julian date of universal time, which begins at noon | |
| Time of `badal_hour_angle` | solar hours | |
| Rain | mm/h; durations in hours | pravash steps in seconds |

What a library returns without a type is a plain word: bind it with `var x: f64 = …` before you count with it.

## The sun over a place

```cyrius
var now: f64 = 2440587.5 + 1066419030.0 / 86400.0;                          # a Julian date, from the seconds of Unix time
var declination, equation, distance = badal_sun_at(now);                    # rad, minutes, au
var zenith, azimuth = badal_sun_position(now, latitude, longitude);         # rad; 0 is overhead, and north
var light: f64 = badal_sun_irradiance(now, latitude, longitude, 0.75);      # W/m² on level ground under a clear sky
```

[sun.cyr](../examples/sun.cyr) prints all that for a place in Colorado, with sunrise and sunset by the clock:

```
declination  -9.3155 °
sundial less clock  14.63 min
distance  0.99654 au
height  39.873 °
azimuth  194.336 °
clear sky  659.0 W/m²
half covered  612.1 W/m²
sunrise  6.29 h, UT-7
sunset  17.25 h, UT-7
```

- **The date is a Julian date of universal time**, not of the place's clock, and begins at noon: midnight UT ends in .5. Seconds or a year in its place give NaNs, not a
  wrong sun.
- **Angles are in radians, longitudes positive east.** A latitude in degrees is past a pole and gives a NaN, but within 1.57° of the equator it
  gives a wrong answer without a sign of it. So does a longitude in degrees everywhere, since any longitude is taken.
- **The azimuth is from north through east**: south is π. Some solar formulas count from the south.
- **Solar time is not the clock's.** `badal_sunrise_sunset` gives solar hours; the clock's is less the equation of time, and less 4 minutes for each degree east of
  the zone's meridian, as the example has it. `badal_sun_position` counts all that itself.
- **`badal_sun_irradiance` has the transmissivity and the distance in it.** Clouds: `badal_cloud_attenuated_irradiance(light, cover)`.
- **There is no refraction**, which lifts a sun on the horizon by some 34′. An almanac's sunrise is that of the sun's upper edge with refraction, some minutes earlier.
- It is good to about an arcminute from 1800 to 2200, enough for light and shadow. For an eclipse or a star's place take jyotish.

## The ground under the weather (ushma)

`badal_ground_weather` puts the weather on the left end of an ushma `UsGrid1D`: the surface of the ground, of a road or of a wall. Make that end
convective, with the material's own conductivity, and call the function before each step, since what a surface radiates depends on its temperature now.
[ground.cyr](../examples/ground.cyr) has a concrete road under two clear days of June at 45° N. Each step:

```cyrius
var light: f64 = badal_sun_irradiance(now, LATITUDE, 0.0, BADAL_CLEAR_SKY_TRANSMISSIVITY);
var sky: f64 = badal_atmospheric_longwave(badal_sky_emissivity(&air, 0.0), air.temperature_k);
if (badal_ground_weather(grid, &air, film, light, 0.3, 0.9, sky, 0.0, 0) != BADAL_ERR_NONE) { return 3; }
var stepped, refused = us_grid1d_step_crank_nicolson(grid, STEP);
```

Of its second day (°C):

```
day hour      air  surface    0.1 m
  2    0     15.8     19.4     24.7
  2    4     14.2     16.0     20.8
  2    8     18.4     28.0     22.1
  2   12     24.2     43.1     30.5
  2   14     25.8     45.4     34.1
  2   16     25.8     43.0     35.9
  2   20     21.6     27.7     32.3
```

- **Longwave down, not net.** Give what the sky sends. The surface's own ε σ T⁴ is in the function. A net flux below 0 is refused; one above 0 cannot be told from a
  sky's.
- **Shortwave is what falls on the surface.** The function takes the albedo off.
- **The film is the wind's part alone**: 2.8 + 3.0 V, V in m/s. `badal_atmospheric_htc`'s 5.7 + 3.8 V may hold radiation already, which would then count twice.
- **On wet ground take the pair that belongs together**: `badal_latent_heat_flux(&air, surface, V, wetness)` for the evaporation and
  `3.015 * density * V` for the film. Work the first out anew before each step. It is above 0 where water evaporates, and 0 where dew would fall: a program that
  wants dew gives a number below 0 of its own.
- **Wet ground in a wind also needs the slope of its evaporation.** The evaporation is held for the step, so the function does not know that a warmer surface
  evaporates more. In steps longer than some ρ c Δx/s the surface swings. The road of ground.cyr, wholly wet, with nodes of 1 cm in 5 m/s: at four in the
  afternoon of the second day steps of ten minutes had 35.6 °C where steps of one had 22.7, and steps of an hour ended below 0 K. Add the slope s on both sides,
  and ten minutes come within 0.1 K there and within 0.2 K all that day:

  ```cyrius
  var s: f64 = badal_latent_heat_flux(&air, skin + 0.5, V, wetness) - badal_latent_heat_flux(&air, skin - 0.5, V, wetness);     # W/m² a kelvin
  film = film + s;
  latent = latent + s * (air.temperature_k - skin);                          # skin = us_grid1d_node(grid, 0), in kelvins
  ```

- **The end's `t_fluid` is no air's temperature.** The surface's is `us_grid1d_node(grid, 0)`.
- **A fixed or an insulated left end is refused.** `us_boundary_convective` makes one. Its h and t_fluid may be 0 and 293.15, say: ushma
  refuses a NaN and an h below 0, and the first call replaces both.
- **ushma's explicit step has a longest time that shrinks as h grows.** Take `us_grid1d_step_crank_nicolson` or `us_grid1d_step_adaptive`.

## A cloudburst on a slope (pravash)

[flood.cyr](../examples/flood.cyr) lets 60 mm of rain run for ten seconds over ground that falls 2 cm a metre:

```cyrius
if (badal_flood_from_rainfall(&water, WIDE, LONG, 1.0, &rain, 310, 0.5, 0) != BADAL_ERR_NONE) { return 1; }   # cells of 1 m, mm/h, half an hour
if (badal_flood_ground(&water, &ground, 310, 0.03, 0) != BADAL_ERR_NONE) { return 1; }                        # heights in m, Manning's n
var stepped, why = water.step(0.1);                                                                           # a hundred times
```

```
0.66 m/s half way down
8.0 mm at the top
173.0 mm at the foot
```

Manning's formula, h^(2/3) S^(1/2)/n, has 0.72 m/s for 60 mm.

- **Lay the ground after the rain**, with heights of 0 for level ground too. Without `badal_flood_ground` pravash's own damping takes 63 % of the water's speed each
  second, and it hardly runs.
- `height` of the state is the water's level. `depth_at(x, y)` gives the depth.
- The outer ring of cells is the wall: it copies the level of the cells inside it and their speed along the wall, and has none across it. It does not copy
  their ground, so its depth on a slope means nothing, and `interior_volume()` leaves it out.
- **Manning's n** is 0.03 for a clean straight channel or a floodplain with short grass ([HEC-RAS](https://www.hec.usace.army.mil/confluence/rasdocs/ras1dtechref/6.5/basic-data-requirements/geometric-data/energy-loss-coefficients)'s
  table, its normal values). Under a thin sheet of water it is 0.011 for a smooth surface, 0.15 for short prairie grass and 0.24 for dense grasses
  ([TR-55](https://www.hydrocad.net/pdf/TR-55%20Manual.pdf), table 3-1). One n goes to all cells; where it differs, change `manning_n` of the state afterwards.
- **Thin water needs small cells.** Where the ground falls by more than the depth from one cell to the next, pravash's water is too slow: a tenth of
  Manning's speed for 10 mm on 5 % in cells of 10 m.
- **On ground steeper than 1 in 2** set `breaking_threshold` to 0, or pravash slows the water as a breaking wave.
- `cfl_dt(0.4)` of the state gives a step that suits the depth.
- **A pressure map makes no wind** through `badal_apply_pressure_gradient` and pravash's step, which takes that wind out again. Put
  `badal_geostrophic_wind`'s into the cells.

## The air for flight (pavan 2.1.1)

pavan takes plain numbers, and where it takes an altitude it has the standard atmosphere's air. Its functions "in air" take a density (kg/m³) instead: give them
`badal_atmospheric_state_moist_density(&air)`. `badal_atmospheric_state_density` is dry air's, 2 % more at 35 °C in saturated air. The wind at another height is
`badal_wind_at_height`'s. [pavan's own guide](https://github.com/MacCracken/pavan/blob/main/docs/guides/bridges.md) has the rest.

- The altitudes of `badal_standard_*` are geopotential. `badal_geopotential_altitude` turns a surveyed height above sea level into one: 10,000 m is 9,984.3.
- `badal_standard_*` go on above 84,852 m with that height's temperature, which is far too little air for a flight up there. `badal_us76_*` are the same
  atmosphere by plain geometric height, and have the upper air up to 1000 km: [below](#the-air-for-a-low-orbit-falak).

## The air for a low orbit (falak)

```cyrius
var rho: f64 = badal_us76_density(height_m);                                 # kg/m³, up to 1000 km; 2.541e-10 at 200 km, 2.803e-12 at 400
var air: BadalUs76Composition;                                               # how many of each gas in a cubic metre
if (badal_us76_composition(&air, height_m, 0) != BADAL_ERR_NONE) { return 1; }
```

- **The height is the geometric one** over the standard's sea level, in metres: the distance from the Earth's centre less a radius, not a geopotential altitude. It may be
  any height from the ground up: below 86 km the answer is the standard atmosphere's.
- **Above 1000 km it is a NaN.** The standard ends there. A program that follows an orbit past it asks first, and takes the drag for nothing.
- It is the air of a moderate solar activity, in a steady state. Under an active sun a low orbit ends sooner, under a quiet one later.
- A call took 32 to 39 µs on a busy machine, and the temperature alone 4.

## Clouds in the sky and on the ground (kiran, soorat)

A cloud is the same for the picture and for the game: [one formula](../architecture/math.md#clouds-as-bodies-density-and-shadow) says how dense it is at a point, and a shader that draws
badal's clouds works it out the same way. [clouds.cyr](../examples/clouds.cyr) has an hour of cumulus over a solar panel:

```cyrius
var gone: f64 = 6.0 * seconds;                                               # how far the wind has taken the clouds along x (m)
var depth: f64 = badal_cloud_layer_optical_depth(&layer, &map, x, altitude, z, gone, 0.0, sun_x, sun_up, sun_z);
var direct: f64 = light * ganita_f64_exp_cr(-depth);                         # Beer-Lambert
```

| For | Ask |
|---|---|
| how high the top is over the base | `badal_cloud_type_typical_thickness_range` |
| the cover over a place, with the wind | `badal_cloud_coverage_map_at` |
| the density where a ray of the picture passes | `badal_cloud_extinction(type, cover, height_share, noise)`, or the same in the shader |
| how thick the cloud is around a place, without a noise | `badal_cloud_mean_extinction` |
| the sun that gets to a place | `badal_cloud_layer_optical_depth`, or `badal_cloud_optical_depth` without a map |

- **The map is not built anew when the wind blows.** Add up the wind's way in metres and hand it in. A map has no edge: past it the sky is its mirror image, so the clouds come
  back after twice the map's width. A new map that starts elsewhere with the same seed continues the same sky, for a program that wants no repetition.
- **Without a noise the game has the mean of the picture**: under 60 % of cover 40 % of the sun arrives, all the time. In the picture the place is now in the shade and now not. A game that wants that,
  too, adds up `badal_cloud_extinction` along the ray with the picture's own noise.
- **The noise is from 0 to 1, and its values spread evenly**, or there is more or less cloud than the cover says. Most noises crowd in the middle.
- **Only the direct light goes by e^−depth.** What the clouds scatter comes down as the diffuse part; `badal_cloud_cover_to_radiation_split` and `badal_cloud_attenuated_irradiance` know the cover
  alone, not the kind of cloud. Take one way or the other for a place, not both.
- The `optical_depth` in a layer of `badal_cloud_field_single_layer` is 5 times the cover, for every type. A program that hands the layer on may put `badal_cloud_optical_depth`'s there.

## The weather for a character (bhava 3.1.3)

bhava makes energy, stress and mood of nine fields. badal knows seven of them:

| bhava's field | Unit | From badal |
|---|---|---|
| `temperature_c` | °C | `badal_atmospheric_state_temperature_celsius(&air)` |
| `humidity_pct` | % | `air.humidity_percent` |
| `pressure_hpa` | hPa, **at sea level** | `badal_sea_level_correction(P, altitude, T) / 100.0`, or `badal_moist_sea_level_correction` with the vapour's pressure: 0.8 hPa less on a humid day at 700 m |
| `light_lux` | lux | `badal_irradiance_to_illuminance(irradiance)` |
| `noise_db` | dB | nothing: bhava's default, 30, or the game's own |
| `wind_speed_ms` | m/s | the wind as badal has it |
| `air_quality_aqi` | 0 to 500 | nothing: bhava's default, 20 |
| `altitude_m` | m | `air.altitude_m` |
| `weather` | `BHV_WEATHER_CONDITION_*` | `badal_weather_condition`, by a map of twelve to six |

The manifest has `[deps.badal]` with `dist/badal.cyr` and `[deps.bhava]`, tag 3.1.3, with `dist/bhava.cyr`; the stdlib's `alloc`, `fmt`, `string` and `syscalls`.

<details><summary>The whole program: three scenes</summary>

```cyrius
# main.cyr — the weather as a character feels it: badal's air, wind, clouds and light as bhava's environment.

# badal's weather as one of bhava's six. A mostly cloudy sky, 5/8 or more, is overcast; sleet is rain, since bhava's
# snow cheers; hail is a storm, since badal has it from thunderclouds alone. A sky with less cloud, or one that is not
# known, is clear, bhava's own default.
fn weather_for_bhava(weather): i64 {
    match weather {
        BADAL_WEATHER_MOSTLY_CLOUDY => { return BHV_WEATHER_CONDITION_OVERCAST; }
        BADAL_WEATHER_OVERCAST => { return BHV_WEATHER_CONDITION_OVERCAST; }
        BADAL_WEATHER_FOG => { return BHV_WEATHER_CONDITION_FOG; }
        BADAL_WEATHER_RAIN => { return BHV_WEATHER_CONDITION_RAIN; }
        BADAL_WEATHER_SLEET => { return BHV_WEATHER_CONDITION_RAIN; }
        BADAL_WEATHER_SNOW => { return BHV_WEATHER_CONDITION_SNOW; }
        BADAL_WEATHER_HAIL => { return BHV_WEATHER_CONDITION_STORM; }
        BADAL_WEATHER_THUNDERSTORM => { return BHV_WEATHER_CONDITION_STORM; }
        _ => { return bhv_weather_condition_default(); }
    }
    return bhv_weather_condition_default();
}

# The daylight on level ground (W/m²) at 45° N on a day of the year, at a solar time (h), under a cloud cover.
fn daylight(day, hour: f64, cover: f64): f64 {
    var z: f64 = badal_solar_zenith_angle(0.7853981633974483, badal_solar_declination(day), badal_hour_angle(hour));
    return badal_cloud_attenuated_irradiance(badal_clear_sky_irradiance(z, BADAL_CLEAR_SKY_TRANSMISSIVITY), cover);
}

# Fills bhava's environment from the air, the wind (m/s), the cloud cover (0 to 1), what falls (a
# BADAL_PRECIPITATION_*), the visibility (m), whether it thunders, and the daylight (W/m²).
fn environment_from_weather(env: *BhvEnvironment, air: *BadalAtmosphericState, wind: f64, cover: f64, falls,
  sight: f64, thunder, light: f64): i64 {
    bhv_environment_default(env);                        # the noise and the air quality stay: badal has neither
    var sea: f64 = badal_sea_level_correction(air.pressure_pa, air.altitude_m, air.temperature_k);
    env.temperature_c = f32_from(badal_atmospheric_state_temperature_celsius(air));
    env.humidity_pct = f32_from(air.humidity_percent);
    env.pressure_hpa = f32_from(sea / 100.0);
    env.light_lux = f32_from(badal_irradiance_to_illuminance(light));
    env.wind_speed_ms = f32_from(wind);
    env.altitude_m = f32_from(air.altitude_m);
    env.weather = weather_for_bhava(badal_weather_condition(cover, falls, sight, thunder));
    return 0;
}

# Prints the first n of the f32s at p, with `places` decimals.
fn row(p, n, places): i64 {
    var k = 0;
    while (k < n) {
        print(" ", 1);
        fmt_float(f32_to(load32(p + 4 * k)), places);
        k = k + 1;
    }
    return 0;
}

# Prints a scene: the nine fields of its environment, and the nine numbers that bhava makes of them.
fn scene(name: cstring, env: *BhvEnvironment): i64 {
    var felt: BhvEnvironmentalEffect;
    bhv_environmental_modifiers(&felt, env, 0);          # 0 is an average character; or give a *BhvPersonalityProfile
    println(name);
    row(env, 8, 1);
    var weather: cstring = bhv_weather_condition_str(env.weather);
    print(" ", 1);
    println(weather);
    row(&felt, 9, 3);
    return println("");
}

fn main(): i64 {
    alloc_init();
    var env: BhvEnvironment;
    var air: BadalAtmosphericState;
    println("temperature, humidity, pressure, light, noise, wind, air quality, altitude, weather");
    println("drain, recovery, stress, alertness, flow disruption, joy, arousal, trust, salience range");

    if (badal_atmospheric_state_new(&air, 295.15, 101325.0, 50.0, 0.0, 0) != BADAL_ERR_NONE) { return 1; }
    environment_from_weather(&env, &air, 3.0, 0.2, BADAL_PRECIPITATION_NONE, 20000.0, 0, daylight(172, 12.0, 0.2));
    scene("a June noon", &env);

    # A cumulonimbus with 1500 J/kg. badal says that it rains, and the threat of the storm stands for the thunder.
    var falls = badal_precipitation_type(BADAL_CLOUD_CUMULONIMBUS, 19.0, 17.0, 1500.0);
    var threat = badal_classify_threat(badal_supercell_composite(1500.0, 18.0, 120.0), 0.0);
    if (badal_atmospheric_state_new(&air, 292.15, 97500.0, 90.0, 100.0, 0) != BADAL_ERR_NONE) { return 1; }
    environment_from_weather(&env, &air, 14.0, 1.0, falls, 3000.0, threat >= BADAL_THREAT_SLIGHT,
      daylight(172, 18.5, 1.0));
    scene("a storm in the evening", &env);

    if (badal_atmospheric_state_new(&air, 265.15, 73500.0, 85.0, 2600.0, 0) != BADAL_ERR_NONE) { return 1; }
    environment_from_weather(&env, &air, 9.0, 1.0, BADAL_PRECIPITATION_SNOW, 800.0, 0, daylight(15, 10.0, 1.0));
    scene("January snow at 2600 m", &env);
    return 0;
}

var status = main();
sys_exit_group(status);
```

</details>

It prints:

```
temperature, humidity, pressure, light, noise, wind, air quality, altitude, weather
drain, recovery, stress, alertness, flow disruption, joy, arousal, trust, salience range
a June noon
 22.0 50.0 1013.2 104096.7 30.0 3.0 20.0 0.0 Clear
 1.000 1.000 1.000 0.150 1.000 0.050 0.000 0.000 1.000
a storm in the evening
 19.0 90.0 986.5 5518.4 30.0 14.0 20.0 100.0 Storm
 1.040 1.000 1.376 0.000 1.400 0.000 0.188 -0.138 0.600
January snow at 2600 m
 -8.0 85.0 1016.9 8804.2 30.0 9.0 20.0 2600.0 Snow
 1.450 0.997 1.258 0.000 1.000 0.020 0.000 0.000 0.800
```

- **The pressure is the one at sea level, in hPa**, since bhava counts the altitude in a field of its own. At 2,600 m in the standard atmosphere the station's
  737.5 hPa reads as a deep storm: a stress of 1.229 in place of 1.028. A pressure left in Pa is taken without a word.
- **The reduction believes your temperature.** With the standard pressure of 2,600 m and 30 °C it gives 980.7 hPa, a low. Where the pressure is
  `badal_atmospheric_state_at_altitude`'s and only the temperature is yours, take `badal_altimeter_setting(P, altitude, T) / 100.0`, which is 1013.25 hPa
  for any standard pressure.
- **Give the air's temperature**, not the wind chill or the heat index. bhava works out how it feels, and the wind would count twice.
- **The light is that of the open sky.** Indoors use the lamps' lux, or bhava's default of 500. At dusk badal's sunlight is 0 while the sky is still bright, and at 0 lux
  bhava takes 0.2 off the alertness; a game may give twilight a floor of its own.
- **Thunder raises no noise.** `noise_db` stays 30 unless the game sets it; bhava's own storm has 75.
- **The f64 tier**, `dist/bhava-f64.cyr` in place of the other: `bhv64_` and `Bhv64` for the names, but `bhv_weather_condition_*` stay. Its fields are f64s, so each
  `f32_from(…)` goes, and `row` reads `load64(p + 8 * k)`.

## The weather to be heard (garjan 2.8.0, goonj 2.3.2)

`[deps.badal]` first, then `[deps.garjan]`, which brings goonj and naad.

```cyrius
# What falls as garjan has it, a PRECIP_*, or -1 for nothing. Sleet's ice pellets are its hail, of small stones.
fn falls_for_garjan(kind): i64 {
    match kind {
        BADAL_PRECIPITATION_DRIZZLE => { return PRECIP_SURFACE_RAIN; }
        BADAL_PRECIPITATION_RAIN => { return PRECIP_SURFACE_RAIN; }
        BADAL_PRECIPITATION_FREEZING_RAIN => { return PRECIP_SURFACE_RAIN; }
        BADAL_PRECIPITATION_SNOW => { return PRECIP_SNOW; }
        BADAL_PRECIPITATION_SLEET => { return PRECIP_HAIL; }
        BADAL_PRECIPITATION_HAIL => { return PRECIP_HAIL; }
        _ => { return -1; }
    }
    return -1;
}

# In a function, with celsius, humidity (%) and pascals as f64s:
    var rate: f64 = badal_rain_rate(BADAL_CLOUD_CUMULONIMBUS, 1500.0);                 # 7.75 mm/h
    var heavy = badal_classify_intensity(rate) - 1;      # garjan's RAIN_INTENSITY_*, and -1, its BRIDGE_NO_RAIN

    var metres: f64 = 0.0;
    var wind: f64 = 0.0;
    var none = 0;
    var threat = badal_classify_threat(badal_supercell_composite(1500.0, 18.0, 120.0), 0.0);
    bridge_weather_from_threat_level(threat, &metres, &wind, &none);                   # enhanced: thunder at 1500 m

    var atm: f64 = pressure_to_atm(pascals / 100.0);                                   # hPa
    var loss: f64 = atmospheric_absorption(4000.0, humidity, celsius, atm);            # dB/m
    var air = temperature_profile_new(celsius, -BADAL_LAPSE_RATE);                     # below 0: it cools with height
```

- **Rain.** `BADAL_INTENSITY_*` starts at none = 0 and garjan's `RAIN_INTENSITY_*` at light = 0, so take 1 off; −1 is garjan's "no rain", for which no synth is
  made. garjan's own `bridge_rain_intensity_from_rate` calls it heavy from 7.5 mm/h where badal does from 10. Use one of them throughout. It also
  makes a NaN rate torrential, where badal's class is none.
- **What falls.** Never hand a `BADAL_PRECIPITATION_*` to garjan: badal's none is 0, which is garjan's hail, and badal's drizzle is its snow. The rain
  maps of `badal_precipitation_map_uniform` have a third code, 0 rain, 1 snow, 2 sleet, 3 hail.
- **The threat level** goes over as it is: both count from 0 to 5. Up to marginal there is no thunder, and the distance is garjan's largest number: make
  no `thunder_new` for it.
- **Thunder waits its distance / 343 s**, whatever the temperature. `bridge_thunder_distance_from_flash(5.0, 0.0)` is 1656.5 m, heard after 4.83 s. For a wait of exactly t
  seconds give `thunder_new` t × 343.
- **goonj's gradient has the other sign**: `-BADAL_LAPSE_RATE`. At 1000 m over ground at 0 °C sound travels at 327.36 m/s; with badal's sign, 335.24.
- **The speed of sound**: `badal_moist_speed_of_sound(kelvin, vapour, pascals)`, with the vapour's pressure (Pa) as under [Units](#units). At 40 °C and saturation it has
  359.0 m/s where `badal_atmosphere_to_speed_of_sound`, a line through everyday temperatures, has 356.8, and at −40 °C 306.1 where that has 308.3.
- **Absorption**: goonj's is in dB/m and takes frequency, humidity, temperature, atmospheres. badal's is in dB/km and takes temperature, humidity, frequency, always at
  sea-level pressure. At 4 kHz, 0 °C, 80 % and 1 atm both say 49.185 dB/km; at 950 hPa goonj says 48.434.

## Light through the air (prakash 2.15.3)

- **For the air at a place** give prakash's `br_density_to_rayleigh_scale` the density there. **For the depth of the air above a place** the share is the
  pressure's, P/101325, and `badal_altitude_to_rayleigh_scale` has it for the standard atmosphere. They differ: at 5,000 m the first is 0.601 and the second 0.533.
- **Visibility** goes by two definitions: 3.912/b for a contrast of 2 %, and 2.996/b for the 5 % of a weather station's. prakash's `br_visibility_to_extinction` has the
  first. It takes **kilometres** and gives 1/m, where badal's visibilities are in metres.

## Wind chill or heat index

The National Weather Service takes one or the other by the temperature. On the [apparent temperature](https://www.weather.gov/gis/NDFD_metadata.html): "When the temperature
at a particular grid point falls to 50 F or less, wind chill will be used for that point for the Apparent Temperature. When the temperature at a grid point rises above 80 F,
the heat index will be used for Apparent Temperature. Between 51 and 80 F, the Apparent Temperature will be the ambient air temperature."

```cyrius
# How warm the air feels (°C), for its temperature (°C), its humidity (%) and the wind at 10 m (m/s): the wind chill up
# to 50 °F, the heat index above 80 °F, and the temperature itself between them.
fn feels_like(celsius: f64, humidity: f64, wind: f64): f64 {
    if (celsius <= 10.0) { return badal_wind_chill(celsius, wind * 3.6); }               # it takes km/h
    if (celsius > 26.666666666666667) { return badal_heat_index(celsius, humidity); }
    return celsius;
}
```

In 9 m/s: −5 °C feels like −13.28, 22 °C at 60 % like 22, 35 °C at 60 % like 45.05.

- **`badal_wind_chill` takes km/h.** With 9 in place of 32.4 it says −8.97 °C, which looks right and is not.
- It wants the wind at 10 m: `badal_log_wind_profile(speed, height, 10.0, roughness)`.
- It keeps its own limits: above 10 °C, or up to 3 mph, it gives the temperature back. `badal_heat_index` has none: 22 °C at 60 % is 21.82. So ask for it
  above 80 °F only.

## Two that look alike

- `badal_atmospheric_htc` (5.7 + 3.8 V) and the transfer in `badal_sensible_heat_flux` (3.015 ρ V) are two film coefficients: 17.1 and 11.1 W/(m² K) at 3 m/s and
  1.225 kg/m³. Do not mix them in one balance.
- `badal_saturation_vapor_pressure` is Bolton's, and so are the dew point, the wet bulb and all that is built on them. `badal_vapor_pressure_over_water` and
  `badal_vapor_pressure_over_ice` are Murphy and Koop's, with the frost point: 0.1 % more at 20 °C, and a NaN outside their range. In one sum take one of them throughout.
- `badal_lifting_condensation_level_exact` takes a dew point, `badal_moist_condensation_level` a relative humidity (%): 100 times the vapour pressure at the dew point
  over that at the temperature. Neither can tell that it was given the other.
- `badal_solar_declination` takes a day of the year and is mostly within 1°, at most 1.5° off in 1950 to 2050. `badal_sun_at` takes a date and is good to about 1′.
- `badal_frost_risk` counts the days of a northern year.
