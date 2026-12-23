# Mathematical Reference

Formulas and coefficients used in badal, with sources. Every result is within 1 ulp of the exact value of its formula here, with each constant
exactly the decimal printed, unless an expression is given ([ADR 002](../adr/002-one-error-limit.md)).

## Atmosphere

### ISA / US Standard Atmosphere 1976 (0–84.852 km)

Altitudes are **geopotential** metres h. Seven layers, each with a constant
temperature gradient L = dT/dh:

| Base h (m) | T_b (K) | L (K/km) | P_b (Pa) |
|-----------:|--------:|---------:|---------:|
| 0          | 288.15  | −6.5     | 101 325  |
| 11 000     | 216.65  | 0.0      | 22 632.040 |
| 20 000     | 216.65  | +1.0     | 5 474.877 |
| 32 000     | 228.65  | +2.8     | 868.0187 |
| 47 000     | 270.65  | 0.0      | 110.9063 |
| 51 000     | 270.65  | −2.8     | 66.93887 |
| 71 000     | 214.65  | −2.0     | 3.956420 |
| 84 852     | 186.946 | 0 (held) | 0.3733836 |

```
T(h) = T_b + L (h − h_b)
P(h) = P_b × (T / T_b)^(−g / (L × R))        (L ≠ 0)
P(h) = P_b × exp(−g (h − h_b) / (R × T_b))   (L = 0)
ρ(h) = P / (R × T)
```
R = 287.05287 J/(kg·K) (ICAO), g = 9.80665 m/s². Layer-base pressures are
integrated with these constants and match the US76 tables within 2×10⁻⁵. Those
tables print 22 632.06 and 5 474.889 Pa, from R*/M₀ = 8314.32/28.9644 = 287.05307.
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

### Density Altitude
The ISA altitude whose density equals ρ = P / (R T) of the actual (dry) air,
inverted exactly per layer (ρ is monotone in h):
```
ρ/ρ_b = (T/T_b)^(n − 1), n = −g/(L R)   →  T = T_b (ρ/ρ_b)^(1/(n − 1))   (L ≠ 0)
ρ/ρ_b = exp(−g (h − h_b)/(R T_b))                                         (L = 0)
```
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
Uses same Bolton coefficients as saturation VP for consistency.

### Mixing Ratio
```
w = 0.622 × e / (P - e)   [kg/kg]
```

### Specific Humidity
```
q = 0.622 × e / (P - 0.378 × e)   [kg/kg]
```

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

Matches the NWS heat index chart within 1 °F (regression error ±1.3 °F).

Source: NOAA/NWS WPC, "The Heat Index Equation"; Rothfusz, L.P. (1990), NWS
Southern Region Technical Attachment SR 90-23.

### Wet Bulb Temperature — Psychrometric (ASHRAE)
Solve for t* (°C) at pressure P:
```
W = ((2501 − 2.326 t*) W_s(t*) − 1.006 (t − t*)) / (2501 + 1.86 t − 4.186 t*)
W_s(t*) = 0.621945 e_s(t*) / (P − e_s(t*)),   W = 0.621945 e / (P − e)
```
The root itself, by Newton's method inside a bracket. Exact at 100 % RH;
30 °C / 50 % / 1013 hPa → 22.0 °C. Above 814.9 °C the balance can have more than
one root, or none, so temperatures over 814 °C are refused.

Source: ASHRAE Handbook — Fundamentals, ch. 1 (Psychrometrics).

### Wet Bulb Temperature — Stull Formula
```
Tw ≈ T × atan(0.151977 × (RH + 8.313659)^0.5)
     + atan(T + RH) - atan(RH - 1.676331)
     + 0.00391838 × RH^1.5 × atan(0.023101 × RH) - 4.686035
```

Fitted at 101.325 kPa for RH 5–99 % and T −20…50 °C (MAE ≈ 0.3 °C);
20 °C / 50 % → 13.7 °C.

Source: Stull, R. (2011). "Wet-Bulb Temperature from Relative Humidity and Air Temperature." *J. Appl. Meteor. Climatol.*, 50(11), 2267–2269.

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
(WMO-No. 8, 2018, §3.7.2, without the humidity term e_s·C_h). WMO has not
standardized a single reduction method for high stations.

### Altimeter Setting (QNH)
Defined through the ICAO standard atmosphere, independent of actual temperature:
```
QNH = P_ISA(PA(P_station) − h_field)
    = (P^n + P₀^n × L × h / T₀)^(1/n),   n = L R / g = 0.190263
```
An altimeter set to QNH reads the field elevation on the ground.

Source: WMO-No. 8 Part II ch. 2; NWS altimeter-setting formula
(n = 0.190284, T₀ = 288 K), which first takes 0.3 hPa off the station's pressure
and is so 0.27 to 0.30 hPa lower.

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
pole where P = e_s; the last term sets the step, which is then held to the equation. A path that comes to its own
saturation vapour pressure is refused. 293 K at 1000 hPa → 264.42 K at 500 hPa.
A surface parcel follows the dry adiabat to the exact LCL, then this curve
(`badal_parcel_temperature`); the surface-based lifted index uses it at 500 hPa.

### Sounding CAPE / CIN
```
CAPE = R_d ∫_{ln P_EL}^{ln P_LFC} max(T_p − T_e, 0) d ln P
CIN  = −R_d ∫_{ln P_LFC}^{ln P_sfc} min(T_p − T_e, 0) d ln P
```
T_e is linear in ln P between levels; the parcel follows the pseudo-adiabat's
series above the LCL. The LFC (first upward crossing at or above the LCL) and EL
(last downward crossing) are roots of those series, and the areas between
crossings are the series' integrals, term by term.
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
e_s is 0, has none. Agrees with Bolton (1980) T_L = 1/(1/(T_d − 56) + ln(T/T_d)/800) + 56 within
0.03 K and with MetPy `lcl` (1000 hPa, 30/20 °C → 864.8 hPa, 17.68 °C).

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
Approximation accurate to ±1°.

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

### Daily Clear-Sky Insolation
```
Q = ∫_{−ω_s}^{ω_s} G_sc d_r τ^{m(z)} cos z (1440 / 2π) dω
m(z) = 1 / (cos z + 0.50572 (96.07995° − z)^−1.6364)     (Kasten & Young 1989)
```
No closed form for τ < 1; [0, ω_s] is halved until a 20-point Gauss-Legendre rule
and that of its halves agree to 2⁻⁶⁴, and doubled. τ = 1 is R_a itself.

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
α = albedo. Positive = warming, negative = cooling.

### Diurnal Temperature Range (simplified)
```
ΔT ≈ R_net × Δt / (ρ × c_p × h_mix) × (1 - 0.5 × CF)
```
ρ = 1.225 kg/m³, c_p = 1005 J/(kg·K), h_mix = 1000 m, Δt = 6 hr.

### Radiative Equilibrium Temperature
```
T_eq = (S × (1 - α) / (4σ))^0.25   [K]
```
Earth: T_eq ≈ 255 K (actual ~288 K due to greenhouse effect).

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
Front advances at roughly half the breeze speed. Convert to km: d/1000.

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
this heuristic gives ≈ 3 °C.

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

### Supercell Composite Parameter (SCP)
```
SCP = (muCAPE / 1000) × (ESRH / 50) × (EBWD / 20 m/s)
```
EBWD term: 0 below 10 m/s, 1 above 20 m/s. SCP > 1 favors supercells, > 4
significant supercells. (SPC's current page adds a muCIN term, −40/muCIN.)

Source: SPC mesoanalysis help, "Supercell Composite Parameter"; Thompson et al. (2004).

### Significant Tornado Parameter (STP, fixed layer)
```
STP = (sbCAPE / 1500) × ((2000 − sbLCL) / 1000) × (SRH₀₋₁ₖₘ / 150) × (BWD₀₋₆ₖₘ / 20 m/s)
```
LCL term: 1 below 1000 m, 0 above 2000 m. BWD term: 0 below 12.5 m/s,
capped at 1.5 above 30 m/s. STP > 1 favors significant (EF2+) tornadoes.
(SPC's current page adds a CIN term, (200 + sbCIN)/150.)

Source: SPC mesoanalysis help, "Significant Tornado Parameter (fixed layer)";
Thompson et al. (2003, 2012).

### Derecho Composite Parameter (DCP)
```
DCP = (DCAPE / 980) × (MUCAPE / 2000) × (shear₀₋₆ₖₘ / 20 kt) × (mean wind₀₋₆ₖₘ / 16 kt)
```
1 kt = 1852/3600 m/s: 20 kt = 10.29 m/s, 16 kt = 8.23 m/s. `badal_derecho_composite` takes the DCAPE term
as 1. DCP > 2 favors derecho development.

Source: SPC mesoanalysis help, "Derecho Composite Parameter" (Evans & Doswell 2001 dataset).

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
EHI > 1: tornado possible. EHI > 2: significant tornado likely.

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
ISO 9613-2 Table 2 to its rounding (20 °C / 70 %: 4.98 dB/km at 1 kHz). The
standard gives ±10 % for a molar concentration of water vapour of 0.05 to 5 %.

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
An angle fΔt of 2⁴⁰ rad or more is refused.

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
Δ is the slope of the Bolton e_s curve (within 1% of FAO-56 eq. 13 at 5–35 °C).

Source: Allen, R.G. et al. (1998). *Crop evapotranspiration*, FAO Irrigation
and Drainage Paper 56.

### Convective Heat Transfer — Jürges
```
h = 5.7 + 3.8 V   [W/(m²·K)]
```

