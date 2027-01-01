"""Writes src/constants.cyr: every constant of the library, from the decimal or the expression its source prints.

    python3 -I -B scripts/oracle/constants.py --write     # src/constants.cyr
    python3 -I -B scripts/oracle/constants.py --check     # fails when the file on disk is not what this writes

A constant is worked out exactly (as a fraction, or to 90 digits where it has a π, a logarithm or a power), and then cut into the three
f64s of a triple-double, each the nearest to what is left: the value to about 160 bits (ADR 004). A public one is an f64 as
well, the nearest to it. No constant comes from an implementation. Python's own integers and decimal module are all it uses.
"""
import math
import struct
import sys
import textwrap
from decimal import Decimal, getcontext
from fractions import Fraction as F
from pathlib import Path

getcontext().prec = 90
OUT = Path(__file__).resolve().parents[2] / "src" / "constants.cyr"


def dec(q):
    return Decimal(q.numerator) / Decimal(q.denominator)


def power(x, y):
    """x^y to 90 digits."""
    return F((dec(y) * dec(x).ln()).exp())


def atan_inverse(n, digits=110):
    one, total, term, k = 10 ** digits, 0, 10 ** digits // n, 0
    while term:
        total, term, k = total + (-1) ** k * (term // (2 * k + 1)), term // (n * n), k + 1
    return F(total, one)


PI = 4 * (4 * atan_inverse(5) - atan_inverse(239))          # Machin's formula
LN10 = F(Decimal(10).ln())


def nearest(q):
    """The f64 nearest the fraction q (Python's true division of integers rounds once, to even)."""
    return q.numerator / q.denominator


def words(q):
    out = []
    for _ in range(3):
        x = nearest(q)
        out.append(x)
        q -= F(x)
    return out


def bits(x):
    return struct.unpack("<Q", struct.pack("<d", x))[0]


def positional(x):
    """x as a Cyrius float literal: its shortest digits, with no exponent."""
    text = format(Decimal(repr(x)), "f")
    text = text if "." in text else text + ".0"
    assert float(text) == x
    return text


# ── the sources' numbers ────────────────────────────────────────────────────────────────────────────────────────────

G, R, CP = F("9.80665"), F("287.05287"), F("1005")
T0, P0 = F("288.15"), F(101325)
A, B, E0, LV, RV, EPS = F("17.67"), F("243.5"), F("611.2"), F(2501000), F("461.5"), F("0.622")
H, C, K = F("6.62607015e-34"), F(299792458), F("1.380649e-23")      # exact since the SI of 2019
SIGMA = 2 * PI ** 5 * K ** 4 / (15 * H ** 3 * C ** 2)
KNOT = F(1852, 3600)
# Romps (2017), eq. 6 to 13, 18 and 19: his own set, which his vapour pressure was fitted with.
ROMPS_RA, ROMPS_RV, ROMPS_CVA, ROMPS_CVV, ROMPS_CVL = F("287.04"), F(461), F(719), F(1418), F(4119)
ROMPS_E0V, ROMPS_T, ROMPS_P = F(2374000), F("273.16"), F("611.65")
BOILING_TURN = (F("273.15") - B) / (1 - F(dec(A * B * RV / LV).sqrt()))

# (name, value, what it is and where it is from)
PUBLIC = [
    ("SEA_LEVEL_TEMP", T0, "The standard atmosphere's temperature at sea level (K). ICAO Doc 7488."),
    ("SEA_LEVEL_PRESSURE", P0, "Its pressure there (Pa). ICAO Doc 7488."),
    ("SEA_LEVEL_DENSITY", F("1.225"), "Its density there (kg/m³), as the tables print it. ICAO Doc 7488."),
    ("LAPSE_RATE", F("0.0065"), "How fast the temperature falls with height in the troposphere (K/m). ICAO Doc 7488."),
    ("R_AIR", R, "The gas constant of dry air (J/(kg K)). ICAO Doc 7488."),
    ("G", G, "The standard acceleration of gravity (m/s²). Exact by definition (CGPM, 1901)."),
    ("CP_AIR", CP, "The specific heat of dry air at constant pressure (J/(kg K))."),
    ("EARTH_RADIUS", F(6356766), "The radius that relates geometric and geopotential height (m). U.S. Standard Atmosphere, 1976."),
    ("MAGNUS_A", A, "The factor of Bolton's saturation vapour pressure. Bolton (1980), eq. 10."),
    ("MAGNUS_B", B, "Its offset (°C). Bolton (1980), eq. 10."),
    ("E_S0", E0, "The saturation vapour pressure at 0 °C (Pa). Bolton (1980), eq. 10."),
    ("LATENT_HEAT_0C", LV, "The latent heat of vaporization at 0 °C (J/kg). Bolton (1980), eq. 2."),
    ("R_VAPOR", RV, "The gas constant of water vapour (J/(kg K))."),
    ("EPSILON", EPS, "The ratio of the molar masses of water and dry air."),
    ("EARTH_ANGULAR_VELOCITY", F("7.292115e-5"), "The Earth's rate of rotation (rad/s). WGS 84; IERS Conventions."),
    ("DRY_ADIABATIC_LAPSE", F("0.0098"), "The dry adiabatic lapse rate, rounded as the classification uses it (K/m)."),
    ("MOIST_ADIABATIC_LAPSE", F("0.006"), "A typical moist adiabatic lapse rate, as the classification uses it (K/m)."),
    ("SOLAR_CONSTANT", F(1361), "The total solar irradiance at 1 au (W/m²). Kopp & Lean (2011), 1360.8 ± 0.5."),
    ("STEFAN_BOLTZMANN", SIGMA, "The Stefan-Boltzmann constant (W/(m² K⁴)): 2π⁵k⁴/(15h³c²) with the SI's exact h, c and k."),
    ("EARTH_ALBEDO", F("0.30"), "The Earth's mean albedo."),
    ("DAYLIGHT_EFFICACY", F(110), "The luminous efficacy of daylight, the sun and the sky together, for all kinds of cloud (lm/W). Treado & "
     "Kusuda (1981), NBS Technical Note 1148, eq. 5."),
    ("CLEAR_SKY_TRANSMISSIVITY", F("0.75"), "A clear sky's transmissivity."),
    ("ATMOSPHERIC_EMISSIVITY", F("0.75"), "The atmosphere's mean longwave emissivity."),
    ("LATENT_HEAT_VAPORIZATION", F(2450000), "The latent heat of vaporization at 20 °C (J/kg). FAO-56, annex 3."),
    ("PSYCHROMETRIC_GAMMA", F("66.5"), "The psychrometric constant at 100 kPa (Pa/K). FAO-56, eq. 8."),
]

# Those a formula uses: the same as triple-doubles, and what a formula can take ready made.
USED = ("LAPSE_RATE R_AIR G MAGNUS_A MAGNUS_B EPSILON EARTH_ANGULAR_VELOCITY STEFAN_BOLTZMANN DRY_ADIABATIC_LAPSE "
        "MOIST_ADIABATIC_LAPSE E_S0").split()
DERIVED = [
    ("PI", PI, "π."),
    ("PI_2", PI / 2, "π/2."),
    ("DEGREE", PI / 180, "A degree (rad)."),
    ("LN10", LN10, "ln 10."),
    ("KELVIN", F("273.15"), "0 °C (K)."),
    ("VIRTUAL", F("0.608"), "The factor of the specific humidity in the virtual temperature."),
    ("VAPOR_DEFICIT", 1 - EPS, "1 - epsilon."),
    ("NEUTRAL_BAND", F("0.0003"), "Half the neutral band around a reference lapse rate (K/m)."),
    ("CLOUD_POWER", F("3.4"), "The power of the cloud cover. Kasten & Czeplak (1980)."),
    ("CITY_POWER", F("0.27"), "The power of the population. Oke (1973)."),
    ("KAPPA", R / CP, "R/cp."),
    ("G_OVER_R", G / R, "g/R (K/m)."),
    ("G_OVER_CP", G / CP, "g/cp (K/m)."),
    ("CP_OVER_G", CP / G, "cp/g (m/K)."),
    ("MAGNUS_AB", A * B, "Bolton's factor times his offset (K)."),
    ("PSEUDO_TOP", LV * EPS / CP, "L epsilon/cp (K), in the pseudo-adiabat's slope."),
    ("PSEUDO_BOTTOM", LV * LV * EPS / (CP * RV), "L² epsilon/(cp Rv) (K²), in the same."),
    ("MAGNUS_ZERO_K", F("273.15") - B, "The pole of Bolton's formula, -243.5 °C (K)."),
    ("BOILING_TURN", BOILING_TURN, "Where Bolton's curve is as steep as the pseudo-adiabat of pure vapour (K): (273.15 - b)/(1 - √(a b Rv/L))."),
    ("LN_E_S0", F(dec(E0).ln()), "ln of the saturation vapour pressure at 0 °C."),
    ("VAPOR_LIGHTER", 1 - R / RV, "1 - R/Rv: how much lighter than dry air water vapour is."),
    ("GAMMA_TOP", LV / R, "L/R (K)."),
    ("GAMMA_BOTTOM", LV * LV / (CP * RV), "L²/(cp Rv) (K²)."),
]

# Whole numbers, for the arithmetic in whole numbers of src/wide.cyr.
WHOLE = [
    ("SI_K", K * 10 ** 29, "The Boltzmann constant k (1e-29 J/K). Exact since the SI of 2019."),
    ("SI_H", H * 10 ** 42, "The Planck constant h (1e-42 J s). Exact since the SI of 2019."),
    ("SI_C", C, "The speed of light c (m/s). Exact by the metre's definition."),
]

# Rows of coefficients, in the order their function takes them.
ROWS = [
    ("HEAT_INDEX", "The heat index in °F: the constant, T, RH, T RH, T², RH², T² RH, T RH², T² RH². NWS; Rothfusz (1990).",
     "-42.379 2.04901523 10.14333127 -0.22475541 -0.00683783 -0.05481717 0.00122874 0.00085282 -0.00000199".split()),
    ("STULL", "Stull (2011), eq. 1, in its order.", "0.151977 8.313659 1.676331 0.00391838 0.023101 4.686035".split()),
    ("ASHRAE", "ASHRAE Fundamentals, Psychrometrics: 0.621945, 2.326, 1.006, 1.86 and 4.186.", "0.621945 2.326 1.006 1.86 4.186".split()),
    ("WIND_CHILL", "Wind chill (NWS and Environment Canada, 2001): 13.12, 0.6215, 11.37, 0.3965 and the power 0.16.",
     "13.12 0.6215 11.37 0.3965 0.16".split()),
    ("AIR_MASS", "Kasten & Young (1989): 0.50572, 96.07995° and the power 1.6364, negated.", "0.50572 96.07995 -1.6364".split()),
    ("FAO", "FAO-56, eq. 21 to 24: the solar constant (MJ/(m² min)), 0.033, 0.409 and 1.39.", "0.0820 0.033 0.409 1.39".split()),
    ("SOUND", "Speed of sound: 331.3, 0.606 and 0.0124.", "331.3 0.606 0.0124".split()),
    ("ABSORPTION", "ISO 9613-1: 293.15, 273.16, -6.8346, 1.261, 4.6151, 40400, 0.02, 0.391, 9, 280, 4.17, 8686 (8.686 a km), 1.84e-11, "
     "0.01275, 2239.1, 0.1068 and 3352.",
     "293.15 273.16 -6.8346 1.261 4.6151 40400 0.02 0.391 9 280 4.170 8686 1.84e-11 0.01275 2239.1 0.1068 3352.0".split()),
    ("OVER_ICE", "ln of the vapour pressure (Pa) over ice at T (K): the constant, 1/T, ln T, T. Murphy & Koop (2005), eq. 7.",
     "9.550426 -5723.265 3.53068 -0.00728332".split()),
    ("OVER_WATER", "The same over liquid water: the terms outside the hyperbolic tangent. Murphy & Koop (2005), eq. 10.",
     "54.842763 -6763.22 -4.210 0.000367".split()),
    ("OVER_WATER_SPLICE", "Those that the hyperbolic tangent multiplies.", "53.878 -1331.22 -9.44523 0.014025".split()),
    ("OVER_WATER_TURN", "The hyperbolic tangent's own: tanh(0.0415 (T - 218.8)).", "0.0415 218.8".split()),
    ("FROST_START", "Murphy & Koop (2005), eq. 8, the frost point (K) to 0.06 K: (1.814625 ln e + 6190.134)/(29.120 - ln e).",
     "1.814625 6190.134 29.120".split()),
    ("ROMPS", "Romps (2017): the gas constants of dry air and of vapour, 287.04 and 461; the heat capacities at constant pressure over them, "
     "(719 + 287.04)/287.04 and (1418 + 461)/461; (4119 - 1418 - 461)/461; (2374000 + (4119 - 1418) 273.16)/461 K; and the triple "
     "point's 273.16 K and 611.65 Pa.",
     [ROMPS_RA, ROMPS_RV, (ROMPS_CVA + ROMPS_RA) / ROMPS_RA, (ROMPS_CVV + ROMPS_RV) / ROMPS_RV, (ROMPS_CVL - ROMPS_CVV - ROMPS_RV) / ROMPS_RV,
      (ROMPS_E0V - (ROMPS_CVV - ROMPS_CVL) * ROMPS_T) / ROMPS_RV, ROMPS_T, ROMPS_P]),
    ("SUTHERLAND", "Sutherland's law: 1.716e-5 Pa s at 273.15 K, and 110.4 K.", "1.716e-5 273.15 110.4".split()),
    ("CLOUD_EXTINCTION", "How much light a metre of each kind of cloud takes at 0.55 µm (1/m), in the order of BadalCloudType. Water: Stephens (1979), CSIRO "
     "Atmos. Phys. Tech. Pap. 36, tables 2 to 9, altocumulus by stratocumulus's. Ice: Hess, Koepke & Schult (1998), table 2, cirrus 3, and cirrus 1 for "
     "cirrostratus and cirrocumulus.",
     "0.12779 0.05883 0.000130 0.12112 0.03937 0.07240 0.03937 0.08346 0.000662 0.000662".split()),
    ("SOLAR", "The Sun at a date, in whole numbers of 1e-8 of a degree and of an au, D days after J2000.0, Julian date 2451545: the mean "
     "anomaly g = 357.529 + 0.98560028 D, the mean longitude q = 280.459 + 0.98564736 D, the longitude q + 1.915 sin g + 0.020 sin 2g, "
     "the distance 1.00014 - 0.01671 cos g - 0.00014 cos 2g, the obliquity 23.439 - 0.00000036 D, and a turn. U.S. Naval Observatory, "
     "Computing Approximate Solar Coordinates.",
     [F(c) * 10 ** 8 for c in "357.529 0.98560028 280.459 0.98564736 1.915 0.020 1.00014 -0.01671 -0.00014 23.439 -0.00000036 360".split()]),
]


def isa():
    """The eight layers: base height, base temperature, gradient, base pressure, base density, the power (or the rate) of the pressure,
    its inverse, and the inverse for the density. The pressures are the chain's exact values, not a table's."""
    out, p = [], P0
    layers = [("0", "288.15", "-0.0065"), ("11000", "216.65", "0"), ("20000", "216.65", "0.001"), ("32000", "228.65", "0.0028"),
              ("47000", "270.65", "0"), ("51000", "270.65", "-0.0028"), ("71000", "214.65", "-0.002"), ("84852", "186.946", "0")]
    layers = [tuple(map(F, row)) for row in layers]
    for i, (h, t, lapse) in enumerate(layers):
        n = -G / (R * t) if lapse == 0 else -G / (lapse * R)
        out.append([h, t, lapse, p, p / (R * t), n, 1 / n, 1 / n if lapse == 0 else 1 / (n - 1)])
        if i + 1 < len(layers):
            h1, t1, _ = layers[i + 1]
            assert t + lapse * (h1 - h) == t1, "a layer's top is the next one's base"
            p = p * F((dec(n * (h1 - h))).exp()) if lapse == 0 else p * power(t1 / t, n)
    return out


# ── the upper air, 86 to 1000 km ────────────────────────────────────────────────────────────────────────────────────
# U.S. Standard Atmosphere, 1976: equations 6 to 8 and 25 to 42, tables 2, 3 and 5 to 9, appendix B. Heights are geometric and in km here,
# a mass is kg/kmol, and the gases are N2, O, O2, Ar, He and H. The scan has misprints that its own text, tables or sizes settle: R* is
# 8314.32 and r0 6356.766 km, helium at 86 km is 7.5817e14, and the eddy coefficient falls from 95 km on, as eq. 7b has it and as table VIII comes out.
UP_R0, UP_RS, UP_NA = Decimal("6356.766"), Decimal("8314.32"), Decimal("6.022169e26")
UP_MASS = [Decimal(x) for x in "28.0134 15.9994 31.9988 39.948 4.0026 1.00797".split()]         # O and H: half of their molecules
UP_MEAN = Decimal("28.9644")
UP_BASE = [Decimal(x) for x in "1.129794e20 8.6e16 3.030898e19 1.351400e18 7.5817e14".split()]  # table 9 (1/m³)
UP_SHARE = [Decimal(x) for x in "0.78084 0 0.209476 0.00934 0.00000524 0".split()]              # table 3, of the mixed air
UP_ALPHA = [Decimal(x) for x in "0 0 0 0 -0.40 -0.25".split()]                                  # table 6
UP_A = [None] + [Decimal(x) for x in "6.986e20 4.863e20 4.487e20 1.700e21 3.305e21".split()]
UP_B = [Decimal(x) for x in "0 0.750 0.750 0.870 0.691 0.500".split()]
UP_Q = [Decimal(x) for x in "0 -5.809644e-4 1.366212e-4 9.434079e-5 -2.457369e-4 0".split()]    # table 7
UP_U = [Decimal(x) for x in "0 56.90311 86 86 86 0".split()]
UP_W = [Decimal(x) for x in "1 2.706240e-5 8.333333e-5 8.333333e-5 6.666667e-4 1".split()]
UP_LOW = [Decimal(x) for x in "-3.416248e-3 97 5.008765e-4".split()]                            # oxygen's second term, up to 97 km
UP_T7, UP_T9, UP_L9, UP_TOP = Decimal("186.8673"), Decimal(240), Decimal(12), Decimal(1000)
UP_TC = (UP_L9 * 19 * UP_T9 + UP_T7 ** 2 - UP_T9 ** 2) / (UP_L9 * 19 + 2 * UP_T7 - 2 * UP_T9)   # B-8, 263.1905
UP_AMP = UP_T7 - UP_TC                                                                          # B-5, -76.3232
UP_BEND = (UP_AMP ** 2 - (UP_T9 - UP_TC) ** 2) / (361 * UP_AMP ** 2)                            # 1/a², B-9: a = -19.9429 km
UP_LAMBDA = UP_L9 / (UP_TOP - 360)
UP_PULL = dec(G) * UP_R0 ** 2 * 1000 / UP_RS                                                    # g M/(R* T) is this M/(T (r0 + Z)²), per km
UP_R120 = UP_R0 + 120

# The equations are solved by their Taylor series from one of these to the next, which come closer where the air changes faster: at 91, 95, 97,
# 100 and 110 km, and towards 115, where K goes. Past the last, K/(D + K) is below 1e-35 and the closed forms hold. The flow of hydrogen is
# worked out downward from 500 km.
UP_EDGES = [Decimal(x) for x in "86 88.09375 90.25 91 93.25 95 97 100 102.75 104.71875 106.375 107.46875 108.34375 109 109.53125 109.875 110 "
            "111.5 112.53125 113.21875 113.6875 114.0625 114.34375 114.59375 114.75 114.875".split()]
UP_FLOW_EDGES = [Decimal(x) for x in "500 424 364 314 274 244 219 199 180 166 156 150".split()]
# What the library reads is that solution as Chebyshev polynomials, one over each of these stretches: UP_TERMS coefficients, which are good to
# 2^-86 of the value, and of which the first UP_LONG, those above 2^-33 of it, have two f64s.
UP_TERMS, UP_LONG = 36, 14
UP_FIT = [Decimal(x) for x in "86 91 95 97 100 106.5 109 110 113.125 114.3125 114.875".split()]
UP_FLOW_FIT = [Decimal(x) for x in "150 180 230 320 500".split()]

def up_temperature(z):
    if z <= 91:
        return UP_T7
    if z <= 110:
        return UP_TC + UP_AMP * (1 - (z - 91) ** 2 * UP_BEND).sqrt()
    if z <= 120:
        return UP_T9 + UP_L9 * (z - 110)
    return UP_TOP - (UP_TOP - 360) * (-UP_LAMBDA * (z - 120) * UP_R120 / (UP_R0 + z)).exp()


def up_dot(a, b, first, k):
    """The sum of a_j b_(k-j) for j from first to k."""
    return sum(map(Decimal.__mul__, a[first:k + 1], b[k - first::-1]), Decimal(0))


def up_at(c, x):
    r = Decimal(0)
    for a in reversed(c):
        r = r * x + a
    return r


def up_air(z, c, n):
    """The series in Z - c, in the layer that holds z just above its base: the slope of ln T, and g M/(R* T) for a mass of 1."""
    u = 1 / (UP_R0 + c)
    w = [(-1) ** k * (k + 1) * u ** (k + 2) for k in range(n + 1)]                                # 1/(r0 + Z)²
    if z < 91:
        t = [UP_T7] + [Decimal(0)] * n
    elif z < 110:
        p0, p1, p2 = 1 - (c - 91) ** 2 * UP_BEND, -2 * (c - 91) * UP_BEND, -UP_BEND
        f = [p0.sqrt()]
        for k in range(n):
            f.append((p1 * f[k] * (1 - 2 * k) + (2 * p2 * f[k - 1] * (2 - k) if k else 0)) / (2 * p0 * (k + 1)))
        t = [UP_AMP * x for x in f]
        t[0] += UP_TC
    elif z < 120:
        t = [UP_T9 + UP_L9 * (c - 110), UP_L9] + [Decimal(0)] * (n - 1)
    else:
        t = [up_temperature(c)]
        for k in range(n):
            t.append(UP_LAMBDA * UP_R120 ** 2 * (UP_TOP * w[k] - up_dot(t, w, 0, k)) / (k + 1))
    inverse = [1 / t[0]]
    for k in range(1, n + 1):
        inverse.append(-up_dot(t, inverse, 1, k) * inverse[0])
    slope = [(k + 1) * t[k + 1] for k in range(n)]
    return [up_dot(slope, inverse, 0, k) for k in range(n)], [UP_PULL * up_dot(w, inverse, 0, k) for k in range(n)]


def up_transport(i, z, c, n):
    """The series of v/(D + K) of gas i, eq. 37."""
    def term(q, y, w, way):                                 # q y² e^(-w y³) for y + way x
        e, s = [(-w * y ** 3).exp()], []
        for k in range(n):
            s.append(y * y * e[k] + (2 * way * y * e[k - 1] if k else 0) + (e[k - 2] if k > 1 else 0))
            e.append(-3 * w * way * s[k] / (k + 1))
        return [q * x for x in s]
    v = term(UP_Q[i], c - UP_U[i], UP_W[i], 1)
    if i == 1 and z < 97:
        v = [a + b for a, b in zip(v, term(UP_LOW[0], UP_LOW[1] - c, UP_LOW[2], -1))]
    return v


def up_shares(c, p):
    """K/(D + K) of O, O2, Ar and He at c (eq. 7 and 8), for the n T there. The gas that they diffuse through is N2, and for Ar and He N2, O and O2."""
    t, out = up_temperature(c), []
    k = Decimal(120) if c < 95 else 120 * (1 - 400 / (400 - (c - 95) ** 2)).exp()
    for i in range(1, 5):
        r = k * (p[0] if i < 3 else p[0] + p[1] + p[2]) / t / UP_A[i] * (Decimal("273.15") / t) ** UP_B[i]
        out.append(r / (1 + r))
    return out


def up_series(z, c, p0, q0, n):
    """The series in Z - c of n T of the five gases, by the equations (35 to 38) of the layer that z is at the base of or in: from p0, and the
    shares K/(D + K) q0, at c."""
    lt, g = up_air(z, c, n)
    y, lk = c - 95, [Decimal(0)] * n                         # the slope of ln K
    if z >= 95:
        e = [400 / (400 - y * y)]
        for k in range(1, n + 1):
            e.append((2 * y * e[k - 1] + (e[k - 2] if k > 1 else 0)) / (400 - y * y))
        lk = [-(k + 1) * e[k + 1] for k in range(n)]
    v = [None] + [up_transport(i, z, c, n) for i in range(1, 5)]
    mixed = UP_MEAN if z < 100 else UP_MASS[0]
    p, q = [[x] for x in p0], [None] + [[x] for x in q0]
    s, ls, sq = ([[] for _ in range(5)] for _ in range(3))  # the slopes of ln(n T) and of ln(K/D), and q (1 - q)
    total, lp, mean, gm = [], [], [], []
    for k in range(n):
        s[0].append(-mixed * g[k])
        total.append(p[0][k] + p[1][k] + p[2][k])
        if z < 100:
            gm.append(mixed * g[k])
        else:
            mean.append((sum(UP_MASS[i] * p[i][k] for i in range(3)) - (up_dot(total, mean, 1, k) if k else 0)) / total[0])
            gm.append(up_dot(g, mean, 0, k))
        for i in range(1, 5):
            moved = mixed * up_dot(g, q[i], 0, k) if i < 3 else up_dot(gm, q[i], 0, k)
            s[i].append(-UP_MASS[i] * (g[k] - up_dot(g, q[i], 0, k)) - moved - v[i][k] - UP_ALPHA[i] * (lt[k] - up_dot(lt, q[i], 0, k)))
        for i in range(5):
            p[i].append(up_dot(s[i], p[i], 0, k) / (k + 1))
        lp.append(((k + 1) * (p[0][k + 1] + p[1][k + 1] + p[2][k + 1]) - (up_dot(total, lp, 1, k) if k else 0)) / total[0])
        for i in range(1, 5):
            ls[i].append(lk[k] + (s[0][k] if i < 3 else lp[k]) - (1 + UP_B[i]) * lt[k])
            sq[i].append(q[i][k] - up_dot(q[i], q[i], 0, k))
            q[i].append(up_dot(sq[i], ls[i], 0, k) / (k + 1))
    return p


def up_fall(z):
    """The integral of g/(R* T), but for a constant: one from 110 to 120 km, and one above."""
    u = UP_R0 + z
    if z <= 120:
        zero = UP_R0 + 90                                    # where the line of the temperature is 0 K
        return UP_PULL / 12 * (((z - 90) / u).ln() / zero ** 2 + 1 / (zero * u))
    return UP_PULL / (UP_R120 ** 2 * UP_LAMBDA * UP_TOP) * (UP_LAMBDA * (z - 120) * UP_R120 / u + up_temperature(z).ln())


def up_rest(i, z, fall):
    """ln(n T) of gas i where K is 0, but for a constant."""
    y = z - UP_U[i]
    return -UP_MASS[i] * fall - UP_ALPHA[i] * up_temperature(z).ln() + UP_Q[i] / (3 * UP_W[i]) * (-UP_W[i] * y ** 3).exp()


def up_fit(pieces, a, b):
    """The Chebyshev polynomial over [a, b] of what `pieces` has, a row of (its lowest height, its highest, its middle, its Taylor series)."""
    n = 64
    step, turn, term = dec(PI) / (2 * n), Decimal(1), Decimal(1)
    for k in range(1, 40):
        term = -term * step * step / ((2 * k - 1) * (2 * k))
        turn += term
    cosine = [Decimal(1), turn]                              # of j π/(2 n)
    while len(cosine) < 4 * n:
        cosine.append(2 * turn * cosine[-1] - cosine[-2])
    f = []
    for j in range(n):
        z = (a + b) / 2 + (b - a) / 2 * cosine[2 * j + 1]
        f.append(next(up_at(c, z - middle) for low, high, middle, c in pieces if low <= z <= high))
    c = [2 * sum(f[j] * cosine[k * (2 * j + 1) % (4 * n)] for j in range(n)) / n for k in range(n)]
    c[0] /= 2
    assert sum(map(abs, c[UP_TERMS:])) < Decimal(2) ** -86 * c[0], f"more terms from {a} to {b} km"
    assert max(map(abs, c[UP_LONG:])) < Decimal(2) ** -33 * c[0], f"more long terms from {a} to {b} km"
    return [F(x) for x in c[:UP_TERMS]]


def upper():
    """What src/upper.cyr reads: the polynomials of n T of N2, O, O2, Ar and He for each stretch below 114.875 km; for each gas what its closed form
    needs; and the polynomials of 1 + I/n(H)11, eq. 39, for each stretch from 150 to 500 km."""
    before = getcontext().prec
    getcontext().prec = 70
    long = 64
    p, pieces = [n * UP_T7 for n in UP_BASE], [[] for _ in range(5)]
    for a, b in zip(UP_EDGES, UP_EDGES[1:]):
        h = (b - a) / 2
        at = [up_at(c, h) for c in up_series(a, a, p, up_shares(a, p), long)]
        series = up_series(a, a + h, at, up_shares(a + h, at), long)
        for i in range(5):
            assert abs(series[i][-1] * h ** long) < Decimal(2) ** -150 * at[i], f"a shorter stretch from {a} km"
            pieces[i].append((a, b, a + h, series[i]))
        p = [up_at(c, h) for c in series]
    end, gases, top = UP_EDGES[-1], [], []
    assert max(up_shares(end, p)) < Decimal("1e-35")
    fits = [up_fit(pieces[i], a, b) for a, b in zip(UP_FIT, UP_FIT[1:]) for i in range(5)]
    for i in range(5):
        low = p[i].ln() - up_rest(i, end, up_fall(end))
        high = low + up_rest(i, Decimal(120), up_fall(Decimal(120)))
        high -= up_rest(i, Decimal(120), UP_PULL / (UP_R120 ** 2 * UP_LAMBDA * UP_TOP) * Decimal(360).ln())
        top.append(high.exp())
        gases.append([UP_MASS[i], UP_ALPHA[i], UP_U[i], UP_W[i], UP_Q[i] / (3 * UP_W[i]), low.exp(), high.exp(), UP_SHARE[i]])
    h11, z11 = Decimal("8.0e10"), Decimal(500)
    t11 = up_temperature(z11)
    gases.append([UP_MASS[5], UP_ALPHA[5], 0, 0, 0, 0, h11 * t11 * (-up_rest(5, z11, up_fall(z11))).exp(), UP_SHARE[5]])
    # eq. 39's integrand over n(H)11, a sum over the other five gases: φ/(D(H) n(H)11) (T/T11)^(3/4) e^τ
    scale = Decimal("7.2e11") * 1000 / UP_A[5] * Decimal("273.15").sqrt() * t11 ** Decimal("-0.75") / h11
    flow, value = [], Decimal(1)
    for b, a in zip(UP_FLOW_EDGES, UP_FLOW_EDGES[1:]):
        h = (b - a) / 2
        c, whole = a + h, [Decimal(0)] * long
        lt, g = up_air(c, c, long)
        for i in range(5):
            v = up_transport(i, c, c, long)
            slope = [(UP_MASS[5] - UP_MASS[i]) * g[k] - (UP_ALPHA[i] + Decimal("0.75")) * lt[k] - v[k] for k in range(long)]
            f = [scale * top[i] * (up_rest(i, c, up_fall(c)) - Decimal("0.75") * up_temperature(c).ln()
                                   + UP_MASS[5] * (up_fall(c) - up_fall(z11))).exp()]
            for k in range(long - 1):
                f.append(up_dot(slope, f, 0, k) / (k + 1))
            whole = [x + y for x, y in zip(whole, f)]
        series = [Decimal(0)] + [-x / (k + 1) for k, x in enumerate(whole)]
        assert abs(series[-1] * h ** long) < Decimal(2) ** -130, f"a shorter stretch below {b} km"
        series[0] = value - up_at(series, h)
        flow.append((a, b, c, series))
        value = up_at(series, -h)
    flows = [up_fit(flow, a, b) for a, b in zip(UP_FLOW_FIT, UP_FLOW_FIT[1:])]
    getcontext().prec = before
    return fits, [x for row in gases for x in row], flows


def gauss(n):
    """The positive nodes and the weights of Gauss and Legendre's rule of n points, in turn: the roots of P_n by Newton's method."""
    def legendre(x):
        a, b = Decimal(1), x
        for k in range(2, n + 1):
            a, b = b, ((2 * k - 1) * x * b - (k - 1) * a) / k
        return b, n * (x * b - a) / (x * x - 1)             # P_n and its derivative
    out = []
    for i in range(n // 2, 0, -1):
        x = Decimal(math.cos(math.pi * (i - 0.25) / (n + 0.5)))
        for _ in range(8):
            p, d = legendre(x)
            x -= p / d
        p, d = legendre(x)
        assert abs(p) < Decimal(10) ** -80
        out += [F(x), F(2 / ((1 - x * x) * d * d))]
    assert abs(sum(out[1::2]) - 1) < F(1, 10 ** 80), "the weights of one half sum to 1"
    return out


def comment(doc):
    """The lines of a comment, as wide as `cyrius lint` allows."""
    return ["# " + line for line in textwrap.wrap(doc, 118, break_long_words=False, break_on_hyphens=False)]


def table(name, doc, values):
    lines = comment(doc) + [f"var _BADAL_TD_{name}: f64[{3 * len(values)}] = {{"]
    for v in values:
        w = words(v)
        lines.append("    " + ", ".join(f"0x{bits(x):016X}" for x in w) + f",    # {positional(w[0])}")
    return lines + ["};", ""]


def fitted(name, doc, edges, polynomials):
    """Polynomials over the stretches between `edges` (km): where those are (m), and the coefficients, the first UP_LONG of each in two f64s."""
    out = comment(doc) + [f"const _BADAL_{name}_STRETCHES = {len(edges) - 1};",
                          f"var _BADAL_{name}_EDGES: f64[{len(edges)}] = {{"]
    out += ["    " + ", ".join(positional(float(e * 1000)) for e in edges[i:i + 9]) + "," for i in range(0, len(edges), 9)] + ["};"]
    values = [x for c in polynomials for k, q in enumerate(c) for x in words(q)[:2 if k < UP_LONG else 1]]
    assert len(values) == len(polynomials) * (UP_TERMS + UP_LONG)
    out.append(f"var _BADAL_{name}S: f64[{len(values)}] = {{")
    out += ["    " + ", ".join(f"0x{bits(x):016X}" for x in values[i:i + 5]) + "," for i in range(0, len(values), 5)]
    return out + ["};", ""]


def text():
    out = ["# GENERATED by scripts/oracle/constants.py. Do not edit.", "#",
           *comment("constants.cyr — the library's constants, from their sources' own digits (ADR 004). A public one is the f64 "
                    "nearest its exact value. A `_BADAL_TD_` one is a triple-double, the value to about 160 bits, which is what the "
                    "formulas use."), ""]
    for name, v, doc in PUBLIC:
        out += [*comment(doc), f"const BADAL_{name} = {positional(nearest(v))};"]
    out.append("")
    for name, v, doc in WHOLE:
        assert v.denominator == 1
        out += [*comment(doc), f"const _BADAL_{name} = {v.numerator};"]
    out.append("")
    values = {n: (v, d) for n, v, d in PUBLIC}
    for name in USED:
        out += table(name, values[name][1], [values[name][0]])
    for name, v, doc in DERIVED:
        out += table(name, doc, [v])
    for name, doc, row in ROWS:
        out += table(name, doc, [F(c) for c in row])
    out += table("GAUSS", "Gauss and Legendre's rule of 20 points on [-1, 1]: a node above 0 and its weight, ten times.", gauss(20))
    out += comment("The standard atmosphere's layers, eight triple-doubles each: the base's height (m), its temperature (K), the "
                   "gradient (K/m), its pressure (Pa) and density (kg/m³), the power of T/T_b in the pressure (an isothermal layer: the "
                   "rate per metre), the inverse of that, and the inverse power of the density. ICAO Doc 7488; U.S. Standard Atmosphere, "
                   "1976.")
    layers = isa()
    out.append(f"const _BADAL_ISA_LAYERS = {len(layers)};")
    out += table("ISA", "One line a value, one block of eight a layer.", [v for row in layers for v in row])
    fits, gases, flows = upper()
    out += comment("The upper air, U.S. Standard Atmosphere, 1976, in km, K and kg/kmol. How many coefficients a polynomial has, how many of them have "
                   "two f64s, and how many that makes.")
    out += [f"const _BADAL_FIT_TERMS = {UP_TERMS};", f"const _BADAL_FIT_LONG = {UP_LONG};", f"const _BADAL_FIT_SIZE = {UP_TERMS + UP_LONG};", ""]
    out += table("UPPER", "r0, 6356.766 km; below 91 km the temperature; from there to 110 km its ellipse's T_c, A and 1/a²; above 120 km lambda and "
                 "r0 + 120; the integral of g/(R* T) from 110 to 120 km, its factor of the logarithm and that of 1/(r0 + Z), and above 120 km its "
                 "factor; 1/N_A and R*/N_A.",
                 [F(x) for x in (UP_R0, UP_T7, UP_TC, UP_AMP, UP_BEND, UP_LAMBDA, UP_R120, UP_PULL / (12 * (UP_R0 + 90) ** 2),
                                 UP_PULL / (12 * (UP_R0 + 90)), UP_PULL / (UP_R120 ** 2 * UP_LAMBDA * UP_TOP), 1 / UP_NA, UP_RS / UP_NA)])
    out += table("GASES", "N2, O, O2, Ar, He and H, eight each: the mass, alpha, U, W, Q/(3 W), n T (K/m³) over its closed form from 114.875 to 120 km and "
                 "over that above 120 km, and the share of the molecules of the mixed air.", [F(x) for x in gases])
    out += fitted("FIT", "n T (K/m³) from 86 to 114.875 km, as Chebyshev polynomials: for each stretch N2, O, O2, Ar and He.", UP_FIT, fits)
    out += fitted("FLOW", "What the flow of hydrogen adds to it from 150 to 500 km, 1 + I/n(H)11 of eq. 39, the same way.", UP_FLOW_FIT, flows)
    return "\n".join(out).rstrip() + "\n"


if __name__ == "__main__":
    if sys.argv[1:] == ["--write"]:
        OUT.write_text(text(), encoding="utf-8")
        print(f"constants: wrote {OUT.name}")
    elif sys.argv[1:] == ["--check"]:
        same = OUT.exists() and OUT.read_text(encoding="utf-8") == text()
        print("constants: src/constants.cyr is what its sources give" if same else "constants: src/constants.cyr is STALE")
        sys.exit(0 if same else 1)
    else:
        sys.exit(__doc__.split("\n\n")[1])
