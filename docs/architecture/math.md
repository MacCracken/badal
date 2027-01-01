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

### The Air from 86 to 1000 km — U.S. Standard Atmosphere, 1976
`badal_us76_temperature`, `_pressure`, `_density` and `_composition` take the **geometric** height Z. Below 86 km they are the
standard atmosphere above at h = r₀Z/(r₀ + Z); from 86 km on the standard's part 1, equations 6 to 8 and 25 to 42, with Z in km here.

The kinetic temperature (eq. 25, 27, 29, 31):

| Z (km) | T (K) |
|---|---|
| 86–91 | 186.8673 |
| 91–110 | T_c + A √(1 − ((Z − 91)/a)²): T_c = 263.1905, A = −76.3232, a = −19.9429 |
| 110–120 | 240 + 12 (Z − 110) |
| 120–1000 | 1000 − 640 e^(−λξ), ξ = (Z − 120)(r₀ + 120)/(r₀ + Z), λ = 12/640 |

T_c, A and a are worked out from the standard's expressions for them (B-5, B-8 and B-9), so that neither T nor its slope has a step; the decimals are its roundings.

Each of N₂, O, O₂, Ar and He follows eq. 35 to 38, with g = 9.80665 (r₀/(r₀ + Z))² and R* = 8314.32 J/(kmol K):
```
n_i(Z) = n_i(86) × T(86)/T × exp(−∫ [f_i + v_i/(D_i + K)] dZ)
f_i = g/(R* T) × D_i/(D_i + K) × [M_i + M K/D_i + α_i (R*/g) dT/dZ]
v_i/(D_i + K) = Q_i (Z − U_i)² exp(−W_i (Z − U_i)³) + q_i (u_i − Z)² exp(−w_i (u_i − Z)³)      the second for O, up to 97 km
D_i = a_i/n × (T/273.15)^b_i     K = 120 m²/s up to 95 km, 120 exp(1 − 400/(400 − (Z − 95)²)) up to 115, 0 above
```
For N₂, K = 0 and its mass is the mean M₀ = 28.9644 up to 100 km. The gas that O and O₂ diffuse through, whose number and mass are n and M, is N₂; for Ar and
He it is N₂, O and O₂ together; and M is M₀ up to 100 km.

| | M | n (86 km, 1/m³) | α | a (1/(m s)) | b | Q (km⁻³) | U (km) | W (km⁻³) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| N₂ | 28.0134 | 1.129794e20 | 0 | | | | | |
| O | 15.9994 | 8.6e16 | 0 | 6.986e20 | 0.750 | −5.809644e−4 | 56.90311 | 2.706240e−5 |
| O₂ | 31.9988 | 3.030898e19 | 0 | 4.863e20 | 0.750 | 1.366212e−4 | 86 | 8.333333e−5 |
| Ar | 39.948 | 1.351400e18 | 0 | 4.487e20 | 0.870 | 9.434079e−5 | 86 | 8.333333e−5 |
| He | 4.0026 | 7.5817e14 | −0.40 | 1.700e21 | 0.691 | −2.457369e−4 | 86 | 6.666667e−4 |
| H | 1.00797 | 8.0e10 at 500 km | −0.25 | 3.305e21 | 0.500 | | | |

For O up to 97 km also q = −3.416248e−3 km⁻³, u = 97 km and w = 5.008765e−4 km⁻³. Hydrogen is there from 150 km on (eq. 39 and 40), with the flux φ = 7.2e11 1/(m² s):
```
n(H) = [8.0e10 + ∫_Z^500 φ/D(H) (T/T₁₁)^(3/4) e^τ dZ] (T₁₁/T)^(3/4) e^(−τ),   τ = ∫_500^Z g M(H)/(R* T) dZ,   T₁₁ = T(500 km)
```
Then P = Σn R* T/N_A and ρ = Σ n_i M_i/N_A, with N_A = 6.022169e26 1/kmol (eq. 33c, 42). Below 86 km the composition is the sea level's: n_i = F_i N_A P/(R* T), F = 0.78084 N₂,
0.209476 O₂, 0.00934 Ar and 0.00000524 He, with no O and no H.

**Where the standard's text needs reading.** Its tables settle each of these:

- Eq. 7 has K fall from 95 km on, the text about its constants from 91 km on. With 95 km table VIII comes out to its last digit; with 91 helium would be 0.1 % more.
- Over 500 km hydrogen's integral "can be neglected". Table VIII neglects it: with it n(H) at 1000 km would be 4.951e10 and not 4.966e10, and the table has 4.967e10.
- Misprints: table 9 has helium as 7.5817 × 10¹⁰, and table 26 and table VIII the 7.5817 × 10¹⁴ that is meant; table 2 has r₀ and R* off by powers of ten, and the text beside it right.
- Hydrogen's mass is not listed. It is taken as half of H₂'s, as the standard takes O's as half of O₂'s.

**How good.** 54 values of table I and 66 of table VIII, from 86 to 1000 km, are in `tests/upper.tcyr`: each within half of its last printed digit and 1 part in 10,000, which the sums of a program of 1976 may have
lost. 200 km: 854.56 K, 8.4735e−5 Pa (the table: 8.4736), 2.541e−10 kg/m³. 400 km: 2.803e−12 kg/m³.

**The step at 86 km.** Up to there the standard tabulates T_M, the temperature that air of the sea level's mass would have, and above it T. So T falls by 0.079 K there; P and ρ rise by 2 parts in
100,000, half of it from ICAO's R, which this library has for the lower part, and half from the standard's 84.852 km, which is 86 km to 5 cm. Between 80 and 86 km the standard has a small correction to T (its table 8) that is not applied here, as it is not in its own tables.

**What it is.** In the standard's words "an idealized, steady-state representation of the earth's atmosphere", as it is "assumed to exist in a period of moderate solar activity". The real air up there
changes with the sun's activity, and from day to night. The standard puts the uncertainty of its N₂, O₂ and Ar at 150 km below 25 %. An orbit's life by these numbers is one under a middling sun.

How it is worked out: `scripts/oracle/constants.py` solves the equations once, to some 60 digits, by their Taylor series from height to height (K's share at 114.875 km is below 1e−35, and from there on
the integrals have a closed form but for hydrogen's). The library has the solution as Chebyshev polynomials of degree 35 over 10 stretches, and hydrogen's integral over 4, each good to 2⁻⁸⁶.
The oracle solves the same equations on its own, by Gragg's extrapolated midpoint rule from 86 to 1000 km.

Source: *U.S. Standard Atmosphere, 1976*, NOAA-S/T 76-1562, NOAA, NASA and USAF, parts 1 and 4 and appendices A and B, read in
[NOAA's scan](https://www.ngdc.noaa.gov/stp/space-weather/online-publications/miscellaneous/us-standard-atmosphere-1976/us-standard-atmosphere_st76-1562_noaa.pdf).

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
Wexler over −30…35 °C, and 0.2% of Murphy & Koop. Returns 0 at and below the pole T = −243.5 °C.
Slope (used by Penman-Monteith): de_s/dT = e_s × a b / (T + b)².

Source: Bolton, D. (1980). "The Computation of Equivalent Potential Temperature." *Monthly Weather Review*, 108(7), 1046–1053.

### Dew Point (inverse Magnus-Tetens)
```
γ = a × T / (b + T) + ln(RH / 100)
T_d = b × γ / (a - γ) = b (x + a T) / (a b - x),   x = ln(RH/100) (T + b)   [°C]
```
Uses same Bolton coefficients as saturation VP for consistency. Below −243.5 °C,
where e_s is 0, there is none; at −243.5 °C it is −243.5 °C, the limit for any RH.

### Vapor Pressure over Water and over Ice — Murphy & Koop (2005)
```
ice, 110 K < T ≤ 273.16 K (eq. 7):
  ln e_i = 9.550426 − 5723.265/T + 3.53068 ln T − 0.00728332 T
liquid water, 123 K < T < 332 K (eq. 10):
  ln e_w = 54.842763 − 6763.22/T − 4.210 ln T + 0.000367 T
           + tanh(0.0415 (T − 218.8)) (53.878 − 1331.22/T − 9.44523 ln T + 0.014025 T)
```
e in Pa, T in K; `badal_vapor_pressure_over_water` and `badal_vapor_pressure_over_ice` take °C. Outside these ranges a
NaN. That is where the paper's fits end, and over ice the triple point, above which there is none.

| °C | over water | over ice | Bolton |
|---:|---:|---:|---:|
| −60 | 1.8636 | 1.0818 | 1.8923 |
| −40 | 18.912 | 12.844 | 18.958 |
| −20 | 125.50 | 103.25 | 125.74 |
| −10 | 286.45 | 259.89 | 286.77 |
| 0 | 611.21 | 611.15 | 611.20 |
| 20 | 2339.4 | | 2336.9 |
| 50 | 12352 | | 12402 |

One paper serves for both, so that the two meet at the triple point, 611.657 Pa, and it has numbers for supercooled water,
which the international standard has not. From 0.01 to 58.85 °C the formula over water is within 0.025 % of that standard's
equation (IAPWS SR1-86(1992)); over ice it is within 0.025 % of IAPWS R14-08(2011) down to −40 °C and 0.11 % down to −100 °C.
Hardy's (1998) form of Wexler's equation, which is common below 0 °C, is made for 0 °C and above: it is 0.6 % higher
at −40 °C and 4.5 % at −60 °C.

This is the pressure of vapour that is alone with the water. Under a bar of air it is some 0.5 % more (Murphy & Koop,
fig. 10a), which is not counted.

Source: Murphy, D.M., Koop, T. (2005). "Review of the vapour pressures of ice and supercooled water for atmospheric
applications." *Q. J. R. Meteorol. Soc.*, 131, 1539–1565, [doi:10.1256/qj.04.94](https://doi.org/10.1256/qj.04.94);
the check values of its table C1 are in `tests/moist.tcyr`.

### Frost Point
```
solve e_i(T_f) = RH/100 × e_w(T)
```
RH is over liquid water at any temperature, as WMO defines it. ln e_i only grows with the temperature in its range, so
that there is one root, by Newton's method inside a bracket. There is none where the air's vapour pressure is above 611.657 Pa:
it has a dew point then, over 0.01 °C. Below 0 °C the frost point is above the dew point: air at −10 °C and
50 % has −16.54 and −18.46 °C. Over 90.7 % at −10 °C, and 67.9 % at −40 °C, it is above the air's own temperature.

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

### Density of Moist Air
```
ρ = [P − e (1 − R/Rv)] / (R T)   [kg/m³]     e = RH/100 × e_s(T − 273.15)
```
Dalton's law for two ideal gases: dry air at the pressure P − e and the vapour at e, ρ = (P − e)/(R T) + e/(Rv T).
R = 287.05287 and Rv = 461.5 J/(kg K), so 1 − R/Rv = 0.378; e_s as under Saturation Vapor Pressure. The oracle works
out the sum of the two gases, the library the one fraction.

| T | P | RH | moist | dry, P/(R T) |
|---|---|---|---|---|
| 15 °C | 101325 Pa | 50 % | 1.22111 | 1.22500 |
| 25 °C | 101325 Pa | 100 % | 1.16992 | 1.18391 |
| 35 °C | 101325 Pa | 100 % | 1.12143 | 1.14549 |

`badal_atmospheric_state_density` takes the air for dry; the two agree to the bit at RH = 0. P/(R T_v), with T_v from
`badal_virtual_temperature`, is the same law with rounded numbers, 0.608 for Rv/R − 1 = 0.60772 and 0.622 in q. At
35 °C and saturation it is 9.8 parts in a million less.

Edges: e = P is air that is all vapour, with the density P/(Rv T); e > P is a NaN. A state that
`badal_atmospheric_state_new` did not check: +∞ at 0 K, or a NaN without a pressure; a NaN for a temperature, pressure
or humidity below 0.

### Virtual Temperature
```
T_v = T / (1 − (1 − R/Rv) e/P)       (badal_moist_virtual_temperature)
T_v ≈ T (1 + 0.608 q)                 (badal_virtual_temperature)
```
The first is the density above put into P = ρ R T_v, with nothing rounded. Air that is all vapour has T Rv/R. A NaN for
T < 0 K, e < 0, e > P or P = 0; an e/P of 0 for an infinite pressure.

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

`badal_moist_sea_level_correction` has the term, e_s the station's vapour pressure:
```
T_mv = T_station + 0.0065 × h / 2 + e_s × C_h,   C_h = 0.12 K/hPa
```
At 700 m, 935 hPa, 25 °C and a vapour pressure of 25 hPa that is 1011.67 hPa, and 1012.47 without it. WMO's exponential
form, 3.2, has the g/R used here; its form in logarithms, 3.1, has 0.0148275 K/m for g/(R ln 10), which is 9.80 m/s² and not
9.80665: 5 Pa less in that example. A NaN too for e_s < 0 or above the station's pressure.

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

### Condensation Level with Moist Air's Heat Capacities — Romps (2017)
```
RH/100 × (T_LCL/T)^(c_pm/R_m) × p*(T) = p*(T_LCL)
p*(T) = p_trip (T/T_trip)^((c_pv − c_vl)/R_v) exp[(E_0v − (c_vv − c_vl) T_trip)/R_v × (1/T_trip − 1/T)]
p_LCL = p (T_LCL/T)^(c_pm/R_m),   z_LCL = c_pm (T − T_LCL)/g
```
R_m and c_pm are the gas constant and the heat capacity of the air with its vapour, by mass. Romps writes the root with Lambert's
W. The library solves the same equation in s = T/T_LCL − 1,
```
ln(RH/100) + b s − a ln(1 + s) = 0,   a = c_pm/R_m + (c_vl − c_pv)/R_v,   b = (E_0v − (c_vv − c_vl) T_trip)/(R_v T)
```
by Newton's method inside a bracket. Over the whole range b > 20.4 and a < 9, so the left side only grows, and since
ln(1 + s) < s the root is below −ln(RH/100)/(b − a). With x = e/p, the vapour's share of the pressure,
c_pm/R_m = (1 − x) c_pa/R_a + x c_pv/R_v.

R_a = 287.04, R_v = 461, c_va = 719, c_vv = 1418, c_vl = 4119 J/(kg K), E_0v = 2.3740 × 10⁶ J/kg, T_trip = 273.16 K,
p_trip = 611.65 Pa, c_pa = c_va + R_a, c_pv = c_vv + R_v: Romps's own, since his p* was fitted with them. g is
9.80665 m/s²; his code has 9.81, and gives heights 0.03 % lower. With his g the library has his code's own check value,
1433.844139 m for 300 K, 50 % and 1000 hPa, to all the digits there are.

He puts the uncertainty at some 5 m, that of the measured vapour pressures, which p* follows within 0.5 % from 233 to 330 K.
230 K is the coldest that he has reliable measurements for, and near it, at 235 K, droplets freeze by themselves. A parcel that starts
outside 230 to 330 K is refused. One whose level is colder than 230 K has an answer, which is an extrapolation: p* is
2.4 % above Murphy & Koop's formula at 220 K, 9 % at 200 K and 15 % at 180 K, itself uncertain by several percent there. With
their formula in its place the level is lower:

| Temperature of the level | lower by up to |
|---|---:|
| 230 K | 9 m |
| 220 K | 25 m |
| 200 K | 70 m |
| 180 K | 90 m |

| T, T_d, P | this | with dry air's heat capacity | Espy |
|---|---:|---:|---:|
| 35, 25 °C, 1000 hPa | 1294 m | 1269 m | 1250 m |
| 30, 20 °C, 1000 hPa | 1281 m | 1263 m | 1250 m |
| 35, 5 °C, 950 hPa | 3722 m | 3700 m | 3750 m |
| 10, 5 °C, 1000 hPa | 627 m | 624 m | 625 m |
| 20, −10 °C, 1000 hPa | 3658 m | 3649 m | 3750 m |

(The relative humidity here is e_w(T_d)/e_w(T) by Murphy & Koop.)

Source: Romps, D.M. (2017). "Exact Expression for the Lifting Condensation Level." *J. Atmos. Sci.*, 74, 3891–3900,
[doi:10.1175/JAS-D-17-0102.1](https://doi.org/10.1175/JAS-D-17-0102.1).

### Cloud Base / LCL Approximation
```
z_base ≈ (T - T_d) / 8 × 1000   [m]
```
≈ 125m per °C of temperature-dew point spread.

### Clouds as Bodies: Density and Shadow

One formula for the picture and for the game: a renderer that draws badal's clouds uses this one, so that the shadow on the ground is the cloud's in
the sky. It is a model of badal's own. The numbers of its table are from the sources below; the shapes are drawn after the words of the
International Cloud Atlas and are measured nowhere.

**The extinction at a point**, how much of the light is lost on a metre of its way (1/m):
```
σ = σ_type × m(C, n)        C = c × p(h)
m(C, n) = clamp(1/2 + (n − (1 − C)) / w, 0, 1),     w = min(1/8, 2C, 2(1 − C));     0 for C ≤ 0, 1 for C ≥ 1
```
- c is the cover over that place, 0 to 1, from the map. h is the share of the height, (altitude − base)/(top − base); outside 0 to 1 there is no cloud.
- p(h) is how much of its greatest width the type fills at h, below. 1 is reached at some height, so that the cover seen from the ground is c.
- n is a small-scale noise from 0 to 1 that the caller hands in. There is cloud where n is above 1 − C, with an edge of the width w.

**Left out, the noise gives its mean.** For an n that is spread evenly over 0 to 1 the mean of m is exactly C, for every C. So a game without a noise
takes the mean, σ_type × c × p(h), `badal_cloud_mean_extinction`, and a picture with one has the same amount of cloud. A noise whose values crowd in the middle, as
Perlin's do, gives less cloud than c for a c under 1/2 and more for one above; spread its values evenly first (by their rank) where the amount matters.

| Type | Usual thickness (m) | σ_type (1/km) | p(h) | P, its mean |
|---|---:|---:|---|---:|
| Cumulus | 100–2000 | 127.79 | dome | 2/3 |
| Stratus | 50–500 | 58.83 | sheet | 1 |
| Cirrus | 700–2900 | 0.130 | wisp | 2/3 |
| Cumulonimbus | 3000–15 000 | 121.12 | anvil | 13/20 |
| Stratocumulus | 500–1000 | 39.37 | rolls | 4/5 |
| Altostratus | 1000–5000 | 72.40 | sheet | 1 |
| Altocumulus | 100–500 | 39.37 | rolls | 4/5 |
| Nimbostratus | 2000–8000 | 83.46 | sheet | 1 |
| Cirrostratus | 700–2900 | 0.662 | sheet | 1 |
| Cirrocumulus | 100–500 | 0.662 | rolls | 4/5 |

```
sheet  p = 1
dome   p = 1 − h²            half an ellipsoid on a flat base
rolls  p = 1 − h⁴            flat below, rounded at the top
wisp   p = 4 h (1 − h)       thins out above and below
anvil  p = 1/2               for h ≤ 3/5: the tower
       p = 1/2 + s²(3 − 2s)/2,   s = 5h − 3,   for 3/5 < h < 4/5
       p = 1                 for h ≥ 4/5: the anvil
```

**The way of the sunlight.** A cloud of the thickness Δ takes from a sun at the zenith angle z the optical depth τ₀ = σ_type P Δ / cos z. Of the
ground under a cover c the share c lies under cloud, so the share of the direct light that arrives, and the depth that stands for it, are
```
e^(−τ) = 1 − c + c e^(−τ₀)        τ = −ln(1 − c (1 − e^(−τ₀)))
```
and the direct light is I₀ e^(−τ), by Beer and Lambert. For c = 1, τ is τ₀. For less it is not c τ₀, the mean of the depths: under a tenth of cover
of cumulus 1 km thick c τ₀ is 8.5, which leaves 0.02 % of the light, and nine tenths of that ground lie in the sun. τ is 0.105. From a place
inside the cloud only what is above it counts, Δ ∫ₕ¹ p. What c is, is read where the ray passes the middle of the cloud above the place, at most 1,000 km
to the side along x and along z: the ray of a sun lower than that would meet the Earth's curve first, and the ground here is flat.

**The cover at a place**, and the wind. A map's cell (i, j) is at origin + (i, j) × spacing, and between cells the cover goes linearly in x and in z. The
clouds have moved by D metres, which the caller adds up from the wind, so the place x sees the map at x − D. Past its edges the map
goes on as its mirror image, so there is no seam and no end: with f = (x − D − origin)/spacing and i = ⌊f⌋, the cell i is that of r = i mod 2n, or 2n − 1 − r where r ≥ n.
For a graphics card that is a texture with linear filtering and mirrored repeat, at u = (f + 1/2)/n. D may be taken mod 2n × spacing, which keeps an f32 exact.
Hand in the noise at the moved place too, or the clouds boil as they drift.

Sources. The thicknesses: WMO, *International Cloud Atlas* (2017), "Descriptions of clouds as observed from aircraft", for cumulus (up to mediocris; congestus
"sometimes exceeds 5 km"), stratus ("tens and several hundreds of metres"), cumulonimbus, stratocumulus, altostratus and nimbostratus, and WMO-No. 407 (1975),
II.5.2.4, for altocumulus ("generally less than 500 metres"). The Atlas has none for the others: cirrus and cirrostratus are the mean and one standard deviation of
203 clouds seen by lidar, 1.8 ± 1.1 km (Gil-Díaz et al., 2024, *Atmos. Meas. Tech.* 17, 1197–1216), and cirrocumulus has altocumulus's. The extinctions, at 0.55 µm: Stephens, G.L.
(1979), *Optical Properties of Eight Water Cloud Types*, CSIRO Division of Atmospheric Physics Technical Paper 36, tables 2 to 9 (St I, Sc I, Cb, Cu, Ns, As), and for the clouds of ice Hess, Koepke &
Schult (1998), *Bull. Amer. Meteor. Soc.* 79, 831–844, table 2: cirrus at −50 °C with small particles, and cirrus at −25 °C for cirrostratus and cirrocumulus. Altocumulus
has stratocumulus's: no source here has one of its own, and the Atlas finds the two alike from close by.

What it does not say. The extinction of a type is that of a typical cloud, the same from base to top; in real ones the water grows upward. Stephens's altostratus is
all water, which makes it the kind that hides the sun; the kind that the sun shows through is mostly ice and thinner. Both σ and τ₀ are in
proportion to σ_type, so a caller with a thicker or a thinner cloud in mind scales them.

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

### The Weather in a Word
`badal_weather_condition` names the weather by the first of these that holds:

| Asked first to last | Weather |
|---|---|
| it thunders (the caller says so) | thunderstorm |
| what falls: drizzle, rain or freezing rain | rain |
| … sleet, snow, hail | sleet, snow, hail |
| visibility < 1000 m | fog |
| cover n ≤ 0 | clear |
| 0 < n ≤ 2/8 | mostly clear |
| 2/8 < n ≤ 4/8 | partly cloudy |
| 4/8 < n < 8/8 | mostly cloudy |
| n ≥ 8/8 | overcast |

A NaN visibility is one that is not known, and no fog. A NaN cover is `BADAL_WEATHER_UNKNOWN` when nothing before it holds. A number that is no
kind of precipitation is none. badal has no lightning: a game may set the thunder for a cumulonimbus that rains, or from a threat level on.

Sources: the order, WMO-No. 306, regulation 12.2.6.4.1 and code table 4677, and FMH-1 (FCM-H1-2019), section 8.5. Fog under 1 km, the WMO
International Cloud Atlas, "Fog compared with mist", and WMO-No. 306, regulation 15.8.15. The eighths, the National Weather Service's
[glossary](https://forecast.weather.gov/glossary.php?word=sky%20condition), "sky condition": clear 0/8, mostly clear 1/8 to 2/8, partly cloudy 3/8 to 4/8, mostly cloudy 5/8 to 7/8, cloudy
8/8; the same as FEW, SCT, BKN and OVC in FMH-1, table 9-5. Between two eighths, the ASOS User's Guide (1998), table 3: more than 4/8 and less than
8/8 is broken.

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

### Sky Emissivity — Brutsaert's clear sky, Unsworth & Monteith's clouds
```
ε₀ = 1.24 (e / T)^(1/7)              e in hPa, T in K, both of the air near the ground
ε(c) = (1 − 0.84 c) ε₀ + 0.84 c      c = the share of the sky that is covered, held to [0, 1]
L_down = ε(c) σ T⁴                   [W/m²]
```
e is RH/100 of the Bolton saturation pressure. The result is held to 1, which ε₀ passes in
saturated air above 38.8 °C. Air without any vapour has ε₀ = 0, so 0 under a clear sky and
0.84 c under clouds. A NaN cover gives a NaN. The form is for a nearly standard atmosphere and
air near the ground. With e in kPa the factor is 1.723.

It is worked out as ε₀ = 1.24 exp((m + ln(6.112 RH / (100 T))) / 7), m being Bolton's exponent.

Sources: Brutsaert, W. (1975), *Water Resources Research* 11(5), 742–744, as quoted by Herrero, J.
& Polo, M.J. (2012), *Hydrology and Earth System Sciences* 16, eq. 7, and by Flerchinger et al.
(2009), *Water Resources Research*, table 1 (1.723 for kPa). The clouds: Unsworth, M.H. & Monteith,
J.L. (1975), *Quarterly Journal of the Royal Meteorological Society* 101, 13–24, whose abstract has
the form, derived for overcast skies.

### The Sun by Date and Place (`badal_sun_at`, `badal_sun_position`, `badal_sun_irradiance`)
```
D = JD(UT) − 2451545.0
g = 357.529° + 0.98560028° D                    mean anomaly
q = 280.459° + 0.98564736° D                    mean longitude
L = q + 1.915° sin g + 0.020° sin 2g            apparent ecliptic longitude
R = 1.00014 − 0.01671 cos g − 0.00014 cos 2g    distance [au]
e = 23.439° − 0.00000036° D                     obliquity
tan RA = cos e sin L / cos L,   sin δ = sin e sin L
EqT = q − RA, brought into half a turn; 1° is 4 min (sundial less clock)
```
Source: U.S. Naval Observatory, *Computing Approximate Solar Coordinates*,
https://aa.usno.navy.mil/faq/sun_approx. It claims about 1′ within two centuries of 2000 and
takes universal time.

The right ascension's turns never have to be taken off:
```
L − RA = atan2((1 − cos e) sin L cos L, cos² L + cos e sin² L)
EqT    = 4 [(L − RA) − (1.915° sin g + 0.020° sin 2g)]   [min]
```
Over a place at latitude φ and longitude λ (east positive), a Julian date beginning at noon:
```
h = 2π frac(JD) + λ + EqT                       hour angle
cos z = sin φ sin δ + cos φ cos δ cos h
tan A = −sin h / (tan δ cos φ − sin φ cos h)    azimuth from north through east
```
Source of the last two: the same Observatory, *Computing Altitude and Azimuth from Greenwich
Apparent Sidereal Time*, https://aa.usno.navy.mil/faq/alt_az. They are worked out as one vector. With
θ = 2π frac(JD) + λ + q, which is h + RA, and (x, y, w) = (cos L, cos e sin L, sin e sin L):
```
east  = y cos θ − x sin θ          s = x cos θ + y sin θ
north = w cos φ − s sin φ          up = w sin φ + s cos φ
z = atan2(√(east² + north²), up)   A = atan2(east, north), + 2π where below 0
```
So no arc tangent stands between a date and the sky, and a sun overhead or on the meridian keeps
its digits. Where |east| or |up| is below 2⁻⁶⁴ the three sums are worked again in 320 bits or more.
```
I = S τ cos z / R²   [W/m²],   0 for cos z ≤ 0
```
S = 1361 W/m²; τ = 1 is the sunlight above the air.

How good it is. Beside the sun of jyotish 2.1.0 (VSOP87), the worst difference was

| Years | Declination | Equation of time |
|---|---|---|
| 1950 to 2050 | 0.30′ | 2.5 s |
| 1800 to 2200 | 0.58′ | 4.2 s |
| 0 to 4000 | 8.8′ | 61 s |

against 1.47° in 1950 to 2050 for `badal_solar_declination`, which knows the day of the year alone.
Against the example of Reda & Andreas, *Solar Position Algorithm for Solar Radiation Applications*
(NREL/TP-560-34302, revised 2008), 17 October 2003, 19:30:30 UT, 39.742476° N, 105.1786° W:

| | Report | badal |
|---|---|---|
| δ | −9.31434° | −9.31553° |
| Equation of time | 14.6415 min | 14.626 min |
| R | 0.9965423 au | 0.9965373 au |
| Azimuth | 194.34024° | 194.33626° |

Edges: a date more than 730,500 days (2,000 years of 365.25 days) from 2451545, or one that is no
number, gives NaNs; both ends of the range have an answer. So does a latitude past a pole, where
there is no place, and a longitude that is not finite. A longitude past a turn is where it comes round
to, whatever its size. The angles are those of the sun's centre without refraction, which is some 34′
at the horizon (the Observatory's *Rise, Set, and Twilight Definitions*). The azimuth is below 2π; just
west of north its nearest f64 is 6.283185307179586, the f64 nearest 2π.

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
c ≈ 331.3 + 0.606 T + 0.0124 RH   [m/s], T in °C, RH in %     (badal_atmosphere_to_speed_of_sound)
c = √(γ R T_v),   γ = (7 + x)/(5 + x),   x = e/P                (badal_moist_speed_of_sound)
```
The second is the speed in an ideal gas of molecules with 5 degrees of freedom (dry air) and 6 (water), T_v being the virtual
temperature above. Dry air at 288.15 K has the standard atmosphere's 340.294 m/s, and air that is all vapour √(4/3 Rv T).

| | −40 °C | 0 °C | 20 °C | 40 °C |
|---|---:|---:|---:|---:|
| ideal gas, 0 % | 306.10 | 331.32 | 343.23 | 354.75 |
| ideal gas, 100 % | 306.11 | 331.64 | 344.51 | 359.00 |
| the line, 0 % | 307.06 | 331.30 | 343.42 | 355.54 |
| the line, 100 % | 308.30 | 332.54 | 344.66 | 356.78 |

The line gives a percent of humidity the same 0.0124 m/s in cold air and in warm, and there is much less vapour in the cold.
Gavioso et al. (2025, table 4) have the speed in real air at 1 atm, with its heat capacities, its virial coefficients and the
relaxation of its molecules, which makes a high tone faster than a low one. The ideal gas is within 0.07 % of all their rows from
−40 to 60 °C, which are at a humidity of 50 %, and of dry air at 20 °C: 343.234 m/s for 343.333 at the lowest frequencies and
343.471 at 10 kHz, and 343.874 for 343.958 and 343.988 at 50 %.

Sources: Bohn, D.A. (1988). "Environmental Effects on the Speed of Sound." *J. Audio Eng. Soc.*, 36(4), eq. 5 and 10; Gavioso et al.
(2025). "Speed of sound in humid air." *J. Phys. Chem. Ref. Data*, 54, 043101, [doi:10.1063/5.0294663](https://doi.org/10.1063/5.0294663).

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

### Illuminance of Daylight (bhava)
```
E_v = 110 × E   [lux], E the irradiance of the whole solar spectrum on the same surface, the sun's and the sky's together [W/m²]
```
110 lm/W (`BADAL_DAYLIGHT_EFFICACY`) is "an average value representing all types of cloud conditions", fitted to measurements on a horizontal surface,
with an average error of 8 % and the largest errors where there is least light. It does not hold for lamps, whose spectrum is another. An irradiance
below 0 gives an illuminance below 0; a NaN gives a NaN. At dusk badal's irradiance is 0 while the sky is still bright, so this is 0 too early.

Source: [Treado & Kusuda (1981)](https://nvlpubs.nist.gov/nistpubs/Legacy/TN/nbstechnicalnote1148.pdf), NBS Technical Note 1148, eq. 5. Littlefair gives 105 lm/W (1985) and 107 to 109 lm/W (1988).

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

### A Pressure Map on a Level Plane
pravash's step makes the wind free of divergence: it solves for p and takes u −= ∇p. The wind of
`badal_apply_pressure_gradient`, −∇P dt/ρ, is a gradient, so the step takes it out again. A low of
10 hPa, shaped as e^(−r²/(2R²)) with R = 200 km, at 45° N in the middle of 64 × 64 cells of 25 km,
steps of 300 s with MacCormack's advection and no viscosity: one push gives 0.738 m/s, and 0.0075
is left after the step. Six hours of push, Coriolis turn and step end at 1.70 m/s, where the
geostrophic wind has 23.9. That wind, put into the cells, is still 22.8 m/s after six hours of steps.

### Ground under a Flood
```
level = z_new + (level_old − z_old)     where level_old > z_old, rounded once
level = z_new                           where the cell was dry
```
pravash's `height` is the water's level and `ground` the bed. Its default damping, 0.999 a millisecond, multiplies the
speed by 0.999^1000 = 0.368 each second, so by default it sets the speed and Manning's n hardly matters.
`badal_flood_ground` sets damping 1, `use_riemann` 1 and gravity BADAL_G. A sheet of depth h then settles at Manning's
speed, in SI units
```
v = h^(2/3) S^(1/2) / n   [m/s]     n in s/m^(1/3)
```
less what the cells take. With Audusse's hydrostatic reconstruction and a bed that falls by d = S dx from cell to cell,
a uniform sheet is driven by g h S (1 − d/(2h)) for d ≤ h and by g h S × h/(2d) for d ≥ h. Friction grows with v², so
```
v / v_Manning = √(1 − d/(2h))   d ≤ h
              = √(h/(2d))       d ≥ h
```
Measured with pravash 2.0.1 (60 cells, or 100 at 1 m and 200 at 0.05 m; n = 0.03):

| h | S | cell | d/h | formula | pravash |
|---|---|---|---|---|---|
| 60 mm | 1 % | 10 m | 1.67 | 0.548 | 0.548 |
| 10 mm | 5 % | 0.05 m | 0.25 | 0.935 | 0.937 |
| 10 mm | 5 % | 1 m | 5 | 0.316 | 0.317 |
| 10 mm | 5 % | 10 m | 50 | 0.100 | 0.100 |

pravash also takes a level steeper than `breaking_threshold`, 0.5, for a breaking wave. The slope of the ground is part
of that, so on ground steeper than 1 in 2 the water slows: at S = 0.51, 50 mm and n = 0.05 it has 0.39 of Manning's
speed, and 0.95 with `breaking_threshold` 0 (900 × 3 cells of 2 cm, 1,500 steps of 2 ms).

Source for the limit of the reconstruction: Delestre, O., Cordier, S., Darboux, F., James, F. (2012). "A limitation of
the hydrostatic reconstruction technique for Shallow Water equations." *C. R. Math.* 350, 677–681, arXiv:1206.4986.
Its abstract: the method "exhibits an abnormal behavior for some combinations of slope, mesh size and water height". The two factors above are worked out
here, not taken from the paper.

## The Surface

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

## Surface Thermal Coupling (`thermo`)

### The Weather on a Grid of the Ground (ushma)
What a surface at T gets, in W/m²:
```
Q(T) = (1 − a) S + ε L − ε σ T⁴ + f (T_air − T) − LE
```
ushma's convective end takes h (T_fluid − T). `badal_ground_weather` gives it the tangent to Q at
T₀, the temperature of the grid's first node:
```
h = −Q′(T₀) = f + 4 ε σ T₀³
T_fluid = T₀ + Q(T₀)/h = ((1 − a) S + ε L + 3 ε σ T₀⁴ + f T_air − LE) / h
```
S = shortwave and L = longwave coming down, a = albedo, ε = emissivity, f = the wind's film
coefficient, LE = the heat that evaporation takes, below 0 for dew. A step that moves the surface
by δ leaves out 6 ε σ T₀² δ² and less: 0.03 W/m² for 1 K at 300 K. A steady state is exact, since Q is 0
there and T_fluid = T₀.

LE is held for the step, and its own slope s = dLE/dT is not in h. In a step longer than about ρ c Δx/s, with the
ground's ρ c and its first cell Δx, a wet surface swings. With f + s for f and LE + s (T_air − T₀) for LE the line is
the tangent for the evaporation too: its flux is less by s (T − T₀).

T_fluid is where the tangent comes to 0, not a temperature of any air, and may be below 0 K. An S
below 0 is no light. An L below 0 is refused: a net flux holds the surface's own radiation
already. h = 0, with neither film nor emissivity, is refused, as is a surface or an air that is not
finite and above 0 K.

Only LE can take from the other terms, and it may cancel them far past the 159 bits of a
triple-double, since they are products of eight free f64s and σ. Where less than 2⁻⁸⁰ of LE is
left, the numerator is worked out in 320 or 2,560 bits (`src/wide.cyr`), with
σ = 64 (π/2)⁵ k⁴/(15 h³ c²) from the SI's whole numbers, π by Machin's formula.

f is the wind's part alone. `badal_atmospheric_htc`'s 5.7 + 3.8 V may already hold radiation and
free convection (Duffie & Beckman, as quoted by Kaplani & Kaplanis,
https://ueaeprints.uea.ac.uk/id/eprint/55094/1/EKaplani_SKaplanis_ThermalModel.pdf). Watmuff et al.
(1977) give 2.8 + 3.0 V, as quoted there and in EnergyPlus's *Engineering Reference*. Where
`badal_latent_heat_flux` gives LE, its own transfer goes with it: f = 1005 × 0.003 ρ V, that of
`badal_sensible_heat_flux`.
