# Mathematical Reference

Formulas and coefficients used in badal, with sources. Every result is within 1 ulp of the exact value of its formula here, with each constant
exactly the decimal printed, unless an expression is given; [ADR 002](../adr/002-one-error-limit.md) says for which arguments. A NaN argument
gives a NaN, unless a section or the function's comment says otherwise.

## Atmosphere

### ISA / US Standard Atmosphere 1976 (0–84.852 km)

Altitudes are **geopotential** metres h. Seven layers, each with a constant
temperature gradient L = dT/dh:

| Base h (m) | T_b (K) | L (K/km) | P_b (Pa) |
|-----------:|--------:|---------:|---------:|
| 0          | 288.15  | −6.5     | 101 325  |
| 11 000     | 216.65  | 0.0      | 22 632.040 |
| 20 000     | 216.65  | +1.0     | 5 474.877 |
| 32 000     | 228.65  | +2.8     | 868.0158 |
| 47 000     | 270.65  | 0.0      | 110.9058 |
| 51 000     | 270.65  | −2.8     | 66.93853 |
| 71 000     | 214.65  | −2.0     | 3.956392 |
| 84 852     | 186.946 | 0 (held) | 0.3733803 |

```
T(h) = T_b + L (h − h_b)
P(h) = P_b × (T / T_b)^(−g / (L × R))        (L ≠ 0)
P(h) = P_b × exp(−g (h − h_b) / (R × T_b))   (L = 0)
ρ(h) = P / (R × T)
```
R = 287.05287 J/(kg·K) (ICAO), g = 9.80665 m/s². Layer-base pressures are
integrated with these constants. With the 1976 standard's own
R*/M₀ = 8314.32/28.9644 = 287.05307 they are 22 632.06, 5 474.889, 868.0187,
110.9063, 66.93887, 3.956420 and 0.3733836 Pa, at most 9×10⁻⁶ of the value higher.
Its tables print five digits: 226.32 and 54.748 mb at 11 and 20 km.
Below sea level the troposphere is extended; above 84.852 km the top layer is
held isothermal.

Geometric ↔ geopotential: h = r₀ z / (r₀ + z), r₀ = 6 356 766 m.

Source: ICAO Doc 7488/3; U.S. Standard Atmosphere, 1976 (NOAA/NASA/USAF).

### Pressure Altitude
Exact inverse of P(h) in the layer whose base pressure brackets P:
```
h = h_b + (T_b (P/P_b)^(−L R / g) − T_b) / L    (L ≠ 0)
h = h_b − (R T_b / g) ln(P / P_b)              (L = 0)
```
P = 0 is at +∞, the limit; a negative P has no altitude (NaN).

### Density Altitude
The ISA altitude whose density equals ρ = P / (R T) of the actual (dry) air,
inverted exactly per layer (ρ is monotone in h):
```
ρ/ρ_b = (T/T_b)^(n − 1), n = −g/(L R)   →  T = T_b (ρ/ρ_b)^(1/(n − 1))   (L ≠ 0)
ρ/ρ_b = exp(−g (h − h_b)/(R T_b))                                         (L = 0)
```
+∞ for P = 0; −∞ at T = 0 K; a NaN for P < 0 or T < 0 K.
(The pilot rule DA ≈ PA + 36.6 m/°C × (T − T_ISA) is 6% high at 1013 hPa / 37 °C.)

### Air Density (Ideal Gas Law)
```
ρ = P / (R × T)   [kg/m³]
```

## Moisture

### Saturation Vapor Pressure — Magnus-Tetens (Bolton 1980)
```
e_s(T) = 611.2 × exp(17.67 × T / (T + 243.5))   [Pa]
```
T in °C. Coefficients: a = 17.67, b = 243.5, e_s0 = 611.2 Pa. Within 0.1% of
Wexler over −30…35 °C. Returns 0 at and below the pole T = −243.5 °C.
Slope (used by Penman-Monteith): de_s/dT = e_s × a b / (T + b)².

Source: Bolton, D. (1980). "The Computation of Equivalent Potential Temperature." *Monthly Weather Review*, 108(7), 1046–1053.

### Dew Point (inverse Magnus-Tetens)
```
γ = a × T / (b + T) + ln(RH / 100)
T_d = b × γ / (a - γ) = b (x + a T) / (a b - x),   x = ln(RH/100) (T + b)   [°C]
```
Uses same Bolton coefficients as saturation VP for consistency. Below −243.5 °C,
where e_s is 0, there is none; at −243.5 °C it is −243.5 °C, the limit for any RH.

### Mixing Ratio
```
w = 0.622 × e / (P - e)   [kg/kg]
```
+∞ at e = P, air that is all vapour; a NaN for e > P, or without air (e = P = 0).

### Specific Humidity
```
q = 0.622 × e / (P - 0.378 × e)   [kg/kg]
```
+∞ where P − 0.378 e = 0; a NaN where that is below 0, or without air. Both ratios are
worked out as 311 e/(500 P − 500 e) and 311 e/(500 P − 189 e), whose denominators are
exact.

### Heat Index — NWS Algorithm
Evaluated in °F (T) and % (RH), then converted to °C:

1. T ≤ 40 °F → HI = T. This cut-off is in the script of the WPC's calculator, not on
   its page of the equation; Steadman's formula is not meant for the cold.
2. Steadman simple formula (already averaged with T):
   ```
   HI_s = 0.5 × (T + 61 + 1.2 (T − 68) + 0.094 RH)
   ```
   HI_s < 80 °F → HI = HI_s.
3. Otherwise the Rothfusz regression:
   ```
   HI = −42.379 + 2.04901523T + 10.14333127RH − 0.22475541T·RH
        − 6.83783×10⁻³T² − 5.481717×10⁻²RH² + 1.22874×10⁻³T²RH
        + 8.5282×10⁻⁴T·RH² − 1.99×10⁻⁶T²RH²
   ```
   minus ((13 − RH)/4) √((17 − |T − 95|)/17) if RH < 13 % and 80 ≤ T ≤ 112 °F;
   plus ((RH − 85)/10) ((87 − T)/5) if RH > 85 % and 80 ≤ T ≤ 87 °F.

Matches the [NWS heat index chart](https://www.weather.gov/images/safety/heatindexchart-650-2024.jpg)
within 1 °F in 132 of its 135 cells (regression error ±1.3 °F). In the other three the
chart is lower, by 1.8 °F at 80 °F / 95 %, 2.3 °F at 80 °F / 100 % and 1.04 °F at
82 °F / 100 %: it leaves out the adjustment for RH > 85 %.

Source: NOAA/NWS WPC, "The Heat Index Equation"; Rothfusz, L.P. (1990), NWS
Southern Region Technical Attachment SR 90-23.

### Wet Bulb Temperature — Psychrometric (ASHRAE)
Solve for t* (°C) at pressure P:
```
W = ((2501 − 2.326 t*) W_s(t*) − 1.006 (t − t*)) / (2501 + 1.86 t − 4.186 t*)
W_s(t*) = 0.621945 e_s(t*) / (P − e_s(t*)),   W = 0.621945 e / (P − e)
```
The root itself, by Newton's method inside a bracket. Exact at 100 % RH;
30 °C / 50 % / 1013 hPa → 22.0 °C; 100 °C / 10 % / 1013 hPa, a sauna → 51.6 °C. The
air may be hotter than water boils at P, as long as its own vapour pressure e is
below P.

For t < t₀ = 2501/2.326 = 1075.2 °C, RH < 100 % and P > e the balance has exactly one
root below t₀, and it is below t: the bulb. Let
```
H(x) = (2501 − 2.326 x) (W_s(x) − W) + (1.006 + 1.86 W) (x − t),
```
which is 0 at the bulb. H is below 0 at −243.5 °C, and above 0 at t, or just under the
point where water boils if that is lower. Where x < t₀ and H′(x) ≤ 0,
2.326 (W_s(x) − W) > 1.006 + 1.86 W, so H(x) > (1.006 + 1.86 W)(t₀ − t) ≥ 0. H rises at
every root there, then, and there is only one. Another may lie above t₀, where the latent
heat is negative and nothing evaporates: at 800 °C, 1 % and 3e9 Pa the bulb is 735.1 °C
and the other 1309.7. For t past t₀ there may be several, or none, and temperatures over
1075 °C are refused.

Source: ASHRAE Handbook — Fundamentals, ch. 1 (Psychrometrics).

### Wet Bulb Temperature — Stull Formula
```
Tw ≈ T × atan(0.151977 × (RH + 8.313659)^0.5)
     + atan(T + RH) - atan(RH - 1.676331)
     + 0.00391838 × RH^1.5 × atan(0.023101 × RH) - 4.686035
```

Fitted at 101.325 kPa for RH 5–99 % and T −20…50 °C, "except for situations having
both low humidity and cold temperature", with errors of −1 to 0.65 °C and a mean
absolute error under 0.3 °C; 20 °C / 50 % → 13.7 °C. In air both cold and dry it can
come out above the temperature itself: −20 °C / 5 % → −17.6 °C, where the balance
above gives −21.6 °C (`badal_wet_bulb_temperature_psychrometric`).

Source: Stull, R. (2011). "Wet-Bulb Temperature from Relative Humidity and Air Temperature." *J. Appl. Meteor. Climatol.*, 50(11), 2267–2269; its range and errors as
[NCL](https://www.ncl.ucar.edu/Document/Functions/Contributed/wetbulb_stull.shtml) quotes them.

## Pressure

### Barometric Formula (isothermal)
```
P(h) = P_0 × exp(-g × h / (R × T))
```
Assumes constant T through the layer. Less accurate than ISA for large altitude ranges.

### Sea Level Correction
```
P_sl = P_station × exp(g × h / (R × T_mv)),   T_mv = T_station + 0.0065 × h / 2
```
Hypsometric equation over a fictitious column at its mean temperature
(WMO-No. 8, 2018, §3.7.2, without the humidity term e_s·C_h). WMO gives it for
stations below 750 m, and has not standardized a single reduction method for high
stations; the function takes any height. A NaN for T_mv ≤ 0 K.

### Altimeter Setting (QNH)
Defined through the ICAO standard atmosphere, independent of actual temperature:
```
QNH = P_ISA(PA(P_station) − h_field)
    = (P^n + P₀^n × L × h / T₀)^(1/n),   n = L R / g = 0.190263
```
An altimeter set to QNH reads the field elevation on the ground. 0 for a station
pressure of 0, whose altitude is infinite, and a NaN below it.

Source: WMO-No. 8 Part II ch. 2; NWS altimeter-setting formula
(n = 0.190284, T₀ = 288 K), which first takes 0.3 hPa off the station's pressure
and is so lower: at a QNH of 1013.25 hPa by 0.30 hPa at sea level, 0.27 at 1700 m
and 0.25 at 3000 to 4000 m.

### Pressure Gradient Force
```
F/m = -(1/ρ) × (dP/dx)   [m/s²]
```

### Geostrophic Wind Speed
```
V_g = |dP/dx| / (ρ × |f|)   [m/s]
```

## Wind

### Coriolis Parameter
```
f = 2Ω × sin(φ)   [s⁻¹]
```
Ω = 7.292115 × 10⁻⁵ rad/s (IERS / WGS-84), φ = latitude in radians.

Reference values: f(30°) = Ω = 7.292 × 10⁻⁵, f(45°) = 1.0313 × 10⁻⁴,
f(90°) = 1.4584 × 10⁻⁴ s⁻¹.

### Wind Vector (hisab HVec2d)
```
(u, v) = (−V sin θ, −V cos θ)        θ = direction wind blows FROM
V_g = (1/(ρ f)) k̂ × ∇P = (−∂P/∂y, ∂P/∂x) / (ρ f)       (geostrophic wind)
∂V_g/∂z = (g/(f T)) k̂ × ∇T                               (thermal wind)
```

### Wind Direction
```
dir = atan2(−u, −v)  [deg, wind FROM, clockwise from north]
```
Reported in (0°, 360°]: north is 360°, 0° is reserved for calm (WMO).

### Wind Chill — NWS Formula
```
WC = 13.12 + 0.6215T - 11.37V^0.16 + 0.3965TV^0.16
```
T in °C, V in km/h. The Weather Service defines it "only for temperatures at or
below 50°F and wind speeds above 3 mph": T ≤ 10 °C and V > 4.828032 km/h. Outside
that the wind chill is T.

Source: NWS/Environment Canada joint formula (2001);
[NWS, Cold Weather FAQs](https://www.weather.gov/safety/cold-faqs).

### Beaufort Scale
Lower bounds (m/s, 10 m) of forces 1–12: 0.3, 1.6, 3.4, 5.5, 8.0, 10.8, 13.9,
17.2, 20.8, 24.5, 28.5, 32.7 (calm is 0–0.2 m/s), as the table prints them.
They are 0.836 (B − ½)^1.5 rounded up to 0.1 m/s.

Source: WMO-No. 8 (CIMO Guide), Table 5.1.

### Thermal Wind Shear (simplified)
```
ΔV/Δz ≈ (g / (f × T)) × |dT/dx| × 1000   [m/s per 1000m]
```
Using T ≈ 280 K as reference temperature.

## Stability

### Lapse Rates
- Dry adiabatic: Γ_d = 9.8 °C/km = 0.0098 °C/m
- Moist adiabatic: Γ_m ≈ 6 °C/km = 0.006 °C/m (varies with temperature)

Stability classification: Neutral within ±0.3 °C/km of the reference rate
(Γ_d unsaturated, Γ_m saturated), Unstable above, Stable below.

### Moist Adiabatic Lapse Rate
```
Γ_m = (g/c_p) × (1 + L_v r_s / (R_d T)) / (1 + L_v² r_s / (c_p R_v T²))
```
L_v = 2.501×10⁶ J/kg, R_v = 461.5 J/(kg·K), c_p = 1005 J/(kg·K), r_s from the
Bolton e_s. 0 °C / 1000 hPa → 6.47 K/km.

### Pseudo-Adiabat
```
dT/d(ln P) = (R_d T + L_v r_s) / (c_p + L_v² r_s / (R_v T²))   (= Γ_m R_d T / g)
```
Solved by its Taylor series of degree 40 in ln P, multiplied out so that it has no
pole where P = e_s; the last two terms, neither above 2⁻¹⁵⁰ of the temperature, set
the step, which is then held to the equation. A path that comes to its own
saturation vapour pressure is refused. 293 K at 1000 hPa → 264.42 K at 500 hPa.
A surface parcel follows the dry adiabat to the exact LCL, then this curve
(`badal_parcel_temperature`); the surface-based lifted index uses it at 500 hPa.

### Sounding CAPE / CIN
```
CAPE = R_d ∫_{ln P_EL}^{ln P_LFC} max(T_p − T_e, 0) d ln P
CIN  = −R_d ∫_{ln P_LFC}^{ln P_sfc} min(T_p − T_e, 0) d ln P
```
T_e is linear in ln P between levels; the parcel follows the pseudo-adiabat's
series above the LCL. The LFC is the LCL if the parcel is warmer than its
surroundings there, or else the first upward crossing above it. The EL is the last
level from which the parcel is cooler up to the sounding's top; there is none, and
CAPE runs to the top, when it is warmer there. The crossings are roots of those
series, and the areas between them the series' integrals, term by term.
No virtual-temperature correction.

### CAPE (simplified single-layer)
```
CAPE = g × ((T_parcel - T_env) / T_env) × Δz   [J/kg]
```

### Lifted Index
```
LI = T_env(500mb) - T_parcel(500mb)   [°C]
```
LI > 0 → stable, LI < 0 → unstable.

### K-Index
```
KI = (T_850 - T_500) + Td_850 - (T_700 - Td_700)
```
KI > 30 → high thunderstorm risk.

## Cloud

### Exact Lifting Condensation Level
The parcel conserves θ and its mixing ratio w = ε e₀/(P₀ − e₀) while lifted:
```
T(P) = T₀ (P/P₀)^(R/c_p),   e(P) = w P / (ε + w),   T_d(P) = b x / (a − x), x = ln(e/611.2)
solve T(P) = T_d(P) for P_LCL;   z_LCL = (T₀ − T_LCL) c_p / g
```
Solved in logarithms for the drop T₀ − T_LCL, whose terms do not cancel near
saturation; above 1000 K for T_LCL itself. A dew point at or below −243.5 °C, where
e_s is 0, has none. A dew point at or above the temperature is taken as the
temperature: the parcel is saturated and its LCL is where it starts, unless that
temperature is at or below −243.5 °C or its e_s is not below the pressure.

Agrees with Bolton (1980), T_L = 1/(1/(T_d − 56) + ln(T/T_d)/800) + 56, within 0.03 K
for 0 to 45 °C and a spread of up to 20 °C, and within 0.05 K for one of up to 40 °C.
In colder, drier air the fit is further off: 0.17 K at −35/−75 °C. MetPy's `lcl` has the
same 864.8 hPa and 17.68 °C for 1000 hPa and 30/20 °C.

### Cloud Base / LCL Approximation
```
z_base ≈ (T - T_d) / 8 × 1000   [m]
```
≈ 125m per °C of temperature-dew point spread.

## Precipitation

### Rain Rate — Convective (Cumulonimbus)
```
R = 2 × (CAPE / 100)^0.5   [mm/hr], capped at 100
```
Empirical parameterization; rate scales with sqrt(CAPE).

### Rain Rate — Stratiform (Nimbostratus)
```
R = 1 + 0.003 × CAPE   [mm/hr], capped at 10
```
Steadier, less CAPE-dependent than convective.

### Intensity Classification (WMO)
| Category | Rate (mm/hr) |
|----------|-------------|
| Light    | < 2.5       |
| Moderate | 2.5–10      |
| Heavy    | 10–50       |
| Violent  | ≥ 50        |

Source: WMO-No. 8, Part I ch. 14 annex (rain). The AMS glossary's US
definition puts heavy at > 7.6 mm/hr.

### Accumulation
```
A = R × Δt   [mm]
```
R in mm/hr, Δt in hours.

### Snow-to-Liquid Ratio (SLR)
Temperature-dependent:
- T < -15°C: SLR = 15 (dry, fluffy)
- -15 ≤ T < -5°C: SLR = 12
- T ≥ -5°C: SLR = 8 (wet, heavy)

Snow depth (cm) = liquid_mm × SLR / 10.

### Freezing Level
```
z_freeze = T_surface / 0.0065   [m]
```
Assumes standard lapse rate (6.5°C/km). Returns 0 if surface ≤ 0°C.

## Radiation

### Solar Declination
```
δ ≈ -23.44° × cos(2π/365 × (day + 10))   [rad]
```
Good to about 1°: against the sun's apparent declination at 12 h UT (Meeus,
*Astronomical Algorithms*, ch. 25) within 1.08° in 2021 to 2028, worst in early March and
mid October, and within 0.21° in the 15 days either side of a solstice.

### Hour Angle
```
h = (hour - 12) × 15°   [rad]
```
Negative morning, positive afternoon, 0 at solar noon.

### Solar Zenith Angle
```
cos(θ_z) = sin(φ)sin(δ) + cos(φ)cos(δ)cos(h)
```
φ = latitude, δ = declination, h = hour angle. θ_z > 90° = below horizon.

### Daily Extraterrestrial Radiation (FAO-56 eq. 21)
```
R_a = (24·60/π) G_sc d_r [ω_s sin φ sin δ + cos φ cos δ sin ω_s]   [MJ m⁻² day⁻¹]
d_r = 1 + 0.033 cos(2πJ/365),  δ = 0.409 sin(2πJ/365 − 1.39),  ω_s = arccos(−tan φ tan δ)
```
G_sc = 0.0820 MJ m⁻² min⁻¹. Example 8 (20°S, J = 246): 32.2 MJ m⁻² day⁻¹.
A NaN for a latitude past a pole, as for the length of the day, sunrise and sunset,
which give one for such a declination too.

### Daily Clear-Sky Insolation
```
Q = ∫_{−ω_s}^{ω_s} G_sc d_r τ^{m(z)} cos z (1440 / 2π) dω
m(z) = 1 / (cos z + 0.50572 (96.07995° − z)^−1.6364)     (Kasten & Young 1989)
```
No closed form for τ < 1; [0, ω_s] is halved until a 20-point Gauss-Legendre rule
and that of its halves agree to 2⁻⁶⁴, and doubled. τ = 1 is R_a itself. z is held to
the horizon: past 90° m is that of 90°, 37.92. An angle below 0 counts as |z|. A NaN for
a latitude past a pole.

### Clear-Sky Solar Irradiance
```
I = S × τ × cos(θ_z)   [W/m²]
```
S = 1361 W/m² (solar constant), τ = atmospheric transmissivity (~0.75 clear sky).

### Cloud Attenuation — Kasten & Czeplak (1980)
```
I_cloudy = I_clear × (1 - 0.75 × CF^3.4)
```
CF = cloud fraction [0, 1].

Source: Kasten, F. & Czeplak, G. (1980). "Solar and terrestrial radiation dependent on the amount and type of cloud." *Solar Energy*, 24(2), 177–189.

### Longwave Emission — Stefan-Boltzmann
```
F = ε × σ × T⁴   [W/m²]
```
σ = 2π⁵k⁴/(15h³c²) = 5.67037441918442945… × 10⁻⁸ W/(m²·K⁴), exact in the SI of
2019, ε = emissivity.

### Net Radiation
```
R_net = (1 - α) × S_in + L_down - L_up   [W/m²]
```
α = albedo. Positive = warming, negative = cooling. An infinite flux gives the
formula's infinity.

### Diurnal Temperature Range (simplified)
```
ΔT ≈ R_net × Δt / (ρ × c_p × h_mix) × (1 - 0.5 × CF)
```
ρ = 1.225 kg/m³, c_p = 1005 J/(kg·K), h_mix = 1000 m, Δt = 6 hr. 0 for R_net ≤ 0.

### Radiative Equilibrium Temperature
```
T_eq = (S × (1 - α) / (4σ))^0.25   [K]
```
Earth: T_eq ≈ 255 K (actual ~288 K due to greenhouse effect). 0 for S ≤ 0 or α ≥ 1.

## Mesoscale

### Sea/Land Breeze
```
V = √(g × h × |ΔT| / T_mean)   [m/s]
```
h = boundary layer depth, ΔT = land − sea temperature.
Positive = sea breeze (onshore), negative = land breeze (offshore).

### Sea Breeze Front Penetration
```
d = V × t × 0.5   [m]
```
Front advances at roughly half the breeze speed. Convert to km: d/1000. 0 for a speed
or a time at or below 0: a land breeze, whose V is below 0, brings no front inland.

### Katabatic / Anabatic Wind
```
V = √(2 × g × Δz × ΔT / T_env)   [m/s]
```
Δz = L × sin(slope), L = slope length.
Katabatic: cold air drainage downslope (night). Anabatic: warm air rising upslope (day).

### Valley Wind Phase
```
phase = -cos(2π × (hour - 3) / 24)
```
Positive = upvalley (day), negative = downvalley (night). Peak upvalley at 15:00, downvalley at 03:00.

### Urban Heat Island (heuristic, Oke's population exponent)
```
ΔT_UHI = (pop / 10000)^0.27 × wind_factor × cloud_factor
```
- wind_factor = 1 / (1 + 0.3 (V − 0.5)) for V > 0.5 m/s, else 1
- cloud_factor = 1 - 0.6 × CF

Uses the population exponent of Oke (1973); his own clear-night fit is
ΔT = P^0.27 / (4.04 ū^0.56) (eq. 3), ≈ 10 °C for 10⁶ people at 1 m/s, where
this heuristic gives ≈ 3 °C. The power of P is the same, so his is as many times more
for a town as for a city: 3.4 times at 1 m/s, and 2.8 to 4.4 times from 0.5 to 10 m/s.
0 for a population at or below 0.

Source: Oke, T.R. (1973). "City size and the urban heat island." *Atmospheric Environment*, 7(8), 769–779.

### Canyon Temperature Excess
```
ΔT_canyon = ΔT_UHI × (1 + (1 - SVF))
```
SVF = sky view factor [0, 1]. Lower SVF (narrower canyon) amplifies UHI up to 2×.

## Procedural Render Fields

```
cloud cover = clamp(c̄ + 2 min(c̄, 1 − c̄) fBm(x/L, y/L), 0, 1)
(u, v) += intensity × |V| × (fBm_u(x/L, y/L), fBm_v(x/L, y/L))
```
fBm = that of hisab's `fbm_2d(perlin_2d)`, 4 octaves, lacunarity 2, gain 0.5, on its
`noise_perm`; seeds pick coordinate offsets from PCG32.

## Severe Weather

Each index is 0, not the product, where a factor (CAPE, helicity, and for the DCP
the shear or the mean wind) is at or below 0. A storm that turns the other way, as a
left-moving one or most south of the equator, has a helicity below 0: give its size.

### Supercell Composite Parameter (SCP)
```
SCP = (muCAPE / 1000) × (ESRH / 50) × (EBWD / 20 m/s)
```
EBWD term: 0 below 10 m/s, 1 above 20 m/s. SCP > 1 favors supercells (Thompson et
al. 2003). ESRH is the effective helicity. A 0–3 km helicity has the divisor 100
(Thompson et al. 2003, eq. 3), so halve it first: CAPE 2000, 20 m/s and 150/2 give 3.0.
(SPC's current page adds a muCIN term, −40/muCIN.)

Source: [SPC mesoanalysis help, "Supercell Composite Parameter"](https://www.spc.noaa.gov/exper/mesoanalysis/help/help_scp.html);
Thompson et al. (2004); Thompson et al. (2003) for the 0–3 km form.

### Significant Tornado Parameter (STP, fixed layer)
```
STP = (sbCAPE / 1500) × ((2000 − sbLCL) / 1000) × (SRH₀₋₁ₖₘ / 150) × (BWD₀₋₆ₖₘ / 20 m/s)
```
LCL term: 1 below 1000 m, 0 above 2000 m. BWD term: 0 below 12.5 m/s,
capped at 1.5 above 30 m/s. STP > 1 favors significant (EF2+) tornadoes.
(SPC's current page adds a CIN term, (200 + sbCIN)/150.)

Source: [SPC mesoanalysis help, "Significant Tornado Parameter (fixed layer)"](https://www.spc.noaa.gov/exper/mesoanalysis/help/help_stor.html);
Thompson et al. (2012), whose divisors and limits these are. Thompson et al. (2003),
eq. 4, introduced the parameter with other divisors (CAPE/1000, SRH/100,
(2000 − LCL)/1500) and no limits.

### Derecho Composite Parameter (DCP)
```
DCP = (DCAPE / 980) × (MUCAPE / 2000) × (shear₀₋₆ₖₘ / 20 kt) × (mean wind₀₋₆ₖₘ / 16 kt)
```
1 kt = 1852/3600 m/s: 20 kt = 10.29 m/s, 16 kt = 8.23 m/s. `badal_derecho_composite` takes the DCAPE term
as 1. DCP > 2 favors derecho development.

Source: [SPC mesoanalysis help, "Derecho Composite Parameter"](https://www.spc.noaa.gov/exper/mesoanalysis/help/help_dcp.html),
made on the 113 derechos of Evans & Doswell (2001), whose paper has no such index. The
threshold: NWS Warning Decision Training Division,
[severe wind](https://training.weather.gov/wdtd/courses/rac/documentation/infographic-wind.pdf).

### Bulk Richardson Number (BRN)
```
BRN = CAPE / (0.5 × U²)
```
U = |0–6 km density-weighted mean wind − 0–500 m mean wind| (BRN shear).
BRN 10–45: supercells. < 10: too much shear. > 45: multicell (insufficient shear).

### Energy-Helicity Index (EHI)
```
EHI = (CAPE × SRH) / 160000
```
EHI 1 to 2: supercells and tornadoes possible. From 2.5: supercell tornadoes more
likely. From 3: strong tornadoes (F2 and F3) possible. The thresholds are not settled.

Source: [NWS Louisville, "Severe Weather Indices"](https://www.weather.gov/lmk/indices).

## Cross-Crate Bridges

### Sound Absorption — ISO 9613-1 (goonj)
```
α = 8.686 f² [1.84×10⁻¹¹ (p_a/p_r)⁻¹ (T/T₀)^½
    + (T/T₀)^(−5/2) (0.01275 e^(−2239.1/T) / (f_rO + f²/f_rO)
                    + 0.1068 e^(−3352.0/T) / (f_rN + f²/f_rN))]   [dB/m]
f_rO = (p_a/p_r) (24 + 4.04×10⁴ h (0.02 + h)/(0.391 + h))
f_rN = (p_a/p_r) (T/T₀)^(−½) (9 + 280 h exp{−4.170 [(T/T₀)^(−⅓) − 1]})
h = h_r (p_sat/p_r) / (p_a/p_r),  p_sat/p_r = 10^C,  C = −6.8346 (273.16/T)^1.261 + 4.6151
```
T₀ = 293.15 K, p_r = 101.325 kPa; badal evaluates at p_a = p_r. Matches
ISO 9613-2 Table 2 to its rounding (20 °C / 70 %: 4.98 dB/km at 1 kHz).

The standard's own accuracy (clause 7), for 40 Hz to 1 MHz at one atmosphere, by the
molar concentration of water vapour:

| Water vapour | Accuracy | Air temperature |
|---|---|---|
| 0.05 to 5 % | ±10 % | −20 to 50 °C |
| 0.005 to 0.05 %, and over 5 % | ±20 % | −20 to 50 °C |
| under 0.005 % | ±50 % | over −73 °C |

It gives none for other air.

Source: ISO 9613-1:1993, *Acoustics — Attenuation of sound during propagation
outdoors — Part 1: Calculation of the absorption of sound by the atmosphere*.

### Speed of Sound (goonj)
```
c ≈ 331.3 + 0.606 T + 0.0124 RH   [m/s], T in °C, RH in %
```

### Rayleigh Optical Depth Scale (prakash)
```
τ(h) / τ(0) = P_ISA(h) / P₀
```
The optical depth above h is proportional to the air column above it.

### Direct / Diffuse Split (prakash)
```
w_dir = 1 − 0.9 CF,  w_dif = 0.1 + 0.85 CF
direct = w_dir / (w_dir + w_dif),  diffuse = w_dif / (w_dir + w_dif)
```
Heuristic; the two fractions sum to 1.

### Viscosity — Sutherland (pavan)
```
μ = 1.716×10⁻⁵ (T / 273.15)^1.5 (273.15 + 110.4) / (T + 110.4)   [Pa·s]
```

## Fluid Coupling (`fluids`)

### Thermal Buoyancy (vertical slice, +y up)
The density field holds the potential-temperature anomaly θ′ (K); the
hydrostatic background is not stored, so a column at rest stays at rest.
```
dv/dt = g θ′ / θ_ref     (pravash: vy += α (ρ_field − ρ_ambient) dt, α = g/θ_ref, ρ_ambient = 0)
θ = T (P₀ / P)^(R/c_p),  P₀ = 1000 hPa
```
θ′ is conserved along trajectories, so the background is neutrally stratified.

### Coriolis Forcing
du/dt = f v, dv/dt = −f u, integrated exactly over Δt as a rotation:
```
u' =  u cos(fΔt) + v sin(fΔt)
v' = −u sin(fΔt) + v cos(fΔt)
```
Speed is conserved at any Δt (forward Euler grows it by √(1 + (fΔt)²) per step).
Every finite latitude and time has an answer: from 2⁴⁰ rad on, and where the two terms
of a component cancel to less than 2⁻⁸⁰ of themselves, the sine and the cosine are
worked out in 320 to 2,560 bits (`src/wide.cyr`).

### Pressure Gradient Forcing
```
Δu = −(Δt / ρ) ∂P/∂x,  Δv = −(Δt / ρ) ∂P/∂y   (central differences, interior cells)
```

## Surface Thermal Coupling (`thermo`)

### Penman-Monteith Reference ET₀ (FAO-56 eq. 6)
```
ET₀ = (0.408 Δ (R_n − G) + γ (900 / (T + 273)) u₂ (e_s − e_a))
      / (Δ + γ (1 + 0.34 u₂))   [mm/day]
γ = 0.665×10⁻³ P   [kPa/°C], P in kPa (FAO-56 eq. 8)
```
Δ is the slope of the Bolton e_s curve (within 1% of FAO-56 eq. 13 at 5–35 °C). Not
below 0. The wind is that at 2 m; one below 0 counts as calm, and an unknown one, a NaN,
gives a NaN.

Source: Allen, R.G. et al. (1998). *Crop evapotranspiration*, FAO Irrigation
and Drainage Paper 56.

### Open Water Evaporation — Penman's wind function
```
E = 2.6 (1 + 0.54 u₂) (e_s − e_a)   [mm/day], e in kPa
```
u₂ is the wind at 2 m (m/s). A wind at 10 m has to be brought down first, by FAO-56
eq. 47, u₂ = 4.87 u_z / ln(67.8 z − 5.42): at 20 °C and 50 %, 5 m/s at 10 m is 3.74 m/s
at 2 m and gives 9.17 mm; taken as it is, it gives 11.24.

Source: Penman, H.L. (1948). The paper itself was not read; the numbers are those of
later restatements.

### Surface Energy Balance
```
R = G + H + LE,   G = g R,   H = B LE        LE = (1 − g) R / (1 + B)
```
g = ground fraction, held to [0, 1]; B = Bowen ratio. At −1 or below there is no such
split, and B is taken as 0, as a NaN is. An infinite B is a surface with nothing to
evaporate: LE = 0 and H = (1 − g) R.

### Turbulent Heat Fluxes (bulk transfer)
```
H  = ρ c_p C V (T_s − T_a)                      [W/m²]
LE = ρ L_v C V m 0.622 (e_s(T_s) − e_a) / P     [W/m²], ρ = P / (R T_a), not below 0
```
C = 0.003, c_p = 1005 J/(kg·K), L_v = 2.45×10⁶ J/kg, m = the share of the surface that
is wet, held to [0, 1]. A wind below 0 is calm and a NaN gives a NaN. LE is 0 at 0 Pa,
where there is no air, though the pressure cancels in the formula.

### Convective Heat Transfer — Jürges
```
h = 5.7 + 3.8 V   [W/(m²·K)]
```

