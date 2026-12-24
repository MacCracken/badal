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
