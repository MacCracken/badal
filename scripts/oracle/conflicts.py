#!/usr/bin/env python3
"""conflicts.py — writes docs/development/conflicts.md: what the Rust crate 1.1.1 gives and what is exact, side by side.

    python3 -I -B scripts/oracle/conflicts.py write|check

The inputs are those of scripts/oracle/cases.txt. The crate is run from rust-old/ (it takes cargo and the crates of its lock
file), the exact values are the truth's (MPFR), and nothing in the tables is typed by hand. Run `truth.sh --golden check` first,
which builds the truth. `check` compares instead of writing.
"""
import pathlib
import re
import struct
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "build/truth/conflicts"
TRUTH = ROOT / "build/truth/truth"
CASES = ROOT / "scripts/oracle/cases.txt"
PAGE = ROOT / "docs/development/conflicts.md"
START, END = "<!-- tables: written by scripts/oracle/conflicts.py -->", "<!-- end of the tables -->"
NAN = float("nan")
CODES = ["None", "InvalidTemperature", "InvalidPressure", "InvalidHumidity", "InvalidAltitude", "ComputationError",
         "InvalidParameter"]
PARTS = {
    "A": "Another answer: a limit, a guard or a refusal",
    "B": "A constant that is rounded",
    "C": "A tolerance or a step",
    "D": "Digits lost near a special point",
    "E": "Rounding at each step",
}
# What each value of a function that gives several is.
FIELDS = {
    "lifting_condensation_level_exact": ["pressure", "temperature", "height"],
    "sounding_cape_cin": ["CAPE", "CIN", "LFC", "EL", "levels found"],
    "altitude_to_isa": ["density", "temperature", "pressure"],
    "sunrise_sunset": ["sunrise", "sunset"],
    "wind_vector": ["u", "v"],
    "geostrophic_wind": ["u", "v"],
    "thermal_wind": ["u", "v"],
    "atmospheric_state_new": ["density", "°C"],
    "dew_point": ["found", "dew point"],
    "surface_energy_balance": ["ground", "sensible", "latent", "residual"],
    "atmosphere_to_growing_conditions": ["°C", "rain", "sun"],
    "cloud_cover_to_radiation_split": ["direct", "diffuse"],
    "atmospheric_section_isa": ["temperature, 2nd level", "pressure, 2nd level", "temperature, top", "pressure, top"],
    "cloud_coverage_map_from_noise": [f"cell {k}" for k in range(5)],
    "wind_vector_field_add_turbulence": ["u, 1st", "v, 1st", "u, last", "v, last", "greatest speed"],
    "apply_coriolis": ["u", "v"],
    "apply_pressure_gradient": ["u", "v"],
}
CLASSES = {"classify_stability": ["stable", "neutral", "unstable"],
           "precipitation_type": ["none", "drizzle", "rain", "snow", "sleet", "freezing rain", "hail"]}


def run(*command, cwd=None):
    done = subprocess.run([str(c) for c in command], cwd=cwd, capture_output=True, text=True)
    if done.returncode not in (0, 1) or (done.returncode == 1 and command[0] != TRUTH):
        sys.exit(f"conflicts: {command[0]} failed\n{done.stdout}{done.stderr}")
    return done.stdout


def plain(x):
    """An f64 in its shortest digits, without a needless point."""
    text = repr(x)
    return text[:-2] if text.endswith(".0") else text


def exact(text):
    """The truth's 25 digits, cut to 20 where there are more."""
    if text in ("-0", "nan"):
        return "0" if text == "-0" else "NaN"
    m = re.match(r"(-?)(\d*)\.?(\d*)(e.*)?$", text)
    if not m or len((m[2] + m[3]).lstrip("0")) <= 20:
        return text
    whole, part, power = m[2], m[3], m[4] or ""
    zeros = len(part) - len(part.lstrip("0")) if not whole.strip("0") else 0
    keep = 20 - len(whole.lstrip("0")) + zeros
    return f"{m[1]}{whole}.{part[:keep]}…{power}"


def value(kind, word):
    """An answer's word as a number: a letter of the golden file's and 64 bits."""
    if kind == "f":
        return struct.unpack("<f", struct.pack("<I", word & 0xFFFFFFFF))[0]
    if kind == "i":
        return word
    return struct.unpack("<d", struct.pack("<Q", word))[0]


def cases():
    """The conflicts of cases.txt: the function, its arguments, the part, the cause and the description. Their lines alone go to
    build/, for the truth and the crate to answer: a part of - is not listed."""
    found, lines = [], []
    for line in CASES.read_text().splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        if "#" not in line:
            sys.exit(f"conflicts: a line of cases.txt says no part after a #: {line}")
        call, note = line.split("#", 1)
        if note.split("|")[0].strip() == "-":
            continue
        lines.append(line + "\n")
        words = call.split()
        note = [n.strip() for n in note.split("|")] + ["", ""]
        found.append((words[0][6:], [float(w) for w in words[1:]], note[0], note[1], note[2]))
    (OUT / "cases.txt").write_text("".join(lines))
    return found


def tables():
    OUT.mkdir(parents=True, exist_ok=True)
    run("cargo", "build", "--release", "--offline", "--target-dir", ROOT / "build/crate", cwd=ROOT / "scripts/oracle/crate")
    listed = cases()
    run(TRUTH, "gen", 1, 0, OUT / "arguments.bin", "--cases", OUT / "cases.txt")
    run(ROOT / "build/crate/release/badal-crate-run", cwd=OUT)
    run(TRUTH, "check", OUT / "asked.bin", OUT / "answers.bin", "--wrong", OUT / "wrong.tsv")
    run(TRUTH, "golden", OUT / "asked.bin", OUT / "golden.tsv")
    answers = [struct.unpack("<6Q", row) for row in struct.iter_unpack("48s", (OUT / "answers.bin").read_bytes()) for row in row]
    golden = (OUT / "golden.tsv").read_text().splitlines()
    if not len(listed) == len(answers) == len(golden):
        sys.exit("conflicts: a case is unjudged or unknown to the crate")
    wrong = {}
    for line in (OUT / "wrong.tsv").read_text().splitlines():
        ulps, call, index, why = line.split("\t")
        name, given = call[6:-1].split("(")
        given = tuple(NAN if "nan" in a else float(a) for a in given.split(", "))          # one object, so that the key is one
        wrong.setdefault((name, given), []).append((float(ulps), int(index), why))
    rows, idle = {part: [] for part in PARTS}, []
    for (name, given, part, cause, label), answer, line in zip(listed, answers, golden):
        found = next((w for (n, a), w in wrong.items()              # compared as text: a NaN is not equal to itself
                      if n == name and repr(a[:len(given)]) == repr(tuple(given[:len(a)])) and not any(given[len(a):]) and not any(a[len(given):])), None)
        if not found:
            idle.append(f"{name}{tuple(given)}")
            continue
        want = line.split("\t")
        kinds = [(v[0], int(v[1:], 16)) for v in want[3].split()] if len(want) > 3 else []
        call = f"{name}({label or ', '.join(plain(a) for a in given)})"
        fields = FIELDS.get(name, [])
        if part == "E":
            found = [max(found)]
        for ulps, index, why in found:
            size = "" if ulps == float("inf") else f"{ulps:.3g}"
            if index == 0:
                has, should = answer[0], int(want[2])
                ours = CODES[should] if should else plain(value(*kinds[0]))
                theirs = CODES[has] if has else plain(value("d", answer[1]))
                if name in CLASSES:
                    theirs, ours = CLASSES[name][answer[1]], CLASSES[name][kinds[0][1]]
            else:
                m = re.match(r"is (\S+), (?:exactly|want) (\S+)", why)
                theirs, ours = m[1].replace("-nan", "nan").replace("nan", "NaN"), exact(m[2])
                if name in CLASSES:
                    theirs, ours = (CLASSES[name][int(v)] for v in (m[1], m[2]))
                elif kinds[index - 1][0] == "f":
                    theirs = f"{float(m[1]):.9g}"
                elif theirs != "NaN" and "i" not in kinds[index - 1][0]:
                    theirs = plain(float(m[1]))
            which = f", {fields[index - 1]}" if fields and index else ""
            rows[part].append((f"`{call}`{which}", theirs, ours, size, cause))
    if idle:
        sys.exit("conflicts: 1.1.1 is within the limit at " + "; ".join(idle))
    text = []
    for part, title in PARTS.items():
        text += [f"### {title}", ""]
        if part == "E":
            text += ["| Call | 1.1.1 | Exact | ulps |", "|---|---|---|---|"]
            text += [f"| {a} | {b} | {c} | {d} |" for a, b, c, d, _ in rows[part]]
        else:
            text += ["| Call | 1.1.1 | Exact | ulps | Cause |", "|---|---|---|---|---|"]
            text += [f"| {a} | {b} | {c} | {d} | {e} |" for a, b, c, d, e in rows[part]]
        text.append("")
    return "\n".join(text)


def main():
    if sys.argv[1:] not in (["write"], ["check"]):
        sys.exit(__doc__)
    page = PAGE.read_text()
    head, rest = page.split(START)
    tail = rest.split(END)[1]
    new = f"{head}{START}\n\n{tables()}\n{END}{tail}"
    if sys.argv[1] == "write":
        PAGE.write_text(new)
        print("conflicts: wrote docs/development/conflicts.md")
    elif new != page:
        sys.exit("conflicts: docs/development/conflicts.md is not what 1.1.1 and the truth give")
    else:
        print("conflicts: docs/development/conflicts.md is what 1.1.1 and the truth give")


main()
