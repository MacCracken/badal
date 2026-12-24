// harness.hpp — what truth.cpp is run by: samples of each function's arguments, the port's answers read back, and the error of each in
// ulps of the exact result.
//
//     truth gen <seed> <rows a function> <file>    writes the arguments: records of 34 words, a name of 48 bytes and 28 arguments;
//                                                  0 rows for those of --cases alone
//     truth check <arguments> <answers>            judges the answers: records of 6 words, a code and 5 values
//     truth golden <arguments> <file>              writes the exact answers, each rounded once: tests/golden/truth.tsv
//     truth check ... --wrong <file>               and writes a line for each value past the limit: its ulps, the call, which, and both
//     truth gen ... --wide <n>                     and draws half of the arguments from 1e-n to 1en, for n up to 270
//     truth check ... --bits <n>                   and works in n bits, not 500, which --wide needs some 4000 of; and a row of which a
//                                                  step is past the sizes the limit holds for is outside, not only one whose result is
//     truth ... --only <text>                      the functions whose name holds the text
//     truth gen ... --cases <file>                 and the rows of a file, a function's name and its arguments on each line
//     truth names                                  prints the name of every function that has a truth
//
// The limit is ADR 002's: 1 ulp of the exact result, for every function, where the arguments and the exact results are 0 or of a size from
// 1e-270 to 1e270. A row outside that is counted as unjudged; its answer must still have the same bits on every target. A function of which
// fewer than a third of the rows is judged is refused: its arguments are drawn from where the limit does not hold.
#pragma once
#include "real.hpp"
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <fstream>
#include <functional>
#include <limits>
#include <map>
#include <random>
#include <sstream>
#include <stdexcept>
#include <thread>
#include <vector>

constexpr int NAME_WORDS = 6, ARG_WORDS = 28, ROW = NAME_WORDS + ARG_WORDS, ANSWER = 6;
constexpr double LIMIT = 1.0, ALARM = 0.500001, SMALLEST = 1e-270, LARGEST = 1e270;

struct Arg {                     // how an argument is drawn
    char how;                    // u uniform, l log-uniform, i integer, f an f32 drawn uniformly
    double lo, hi;
    std::vector<double> special; // drawn one time in five, half of those a few ulps off
};

enum Kind { F64, F32, INT, TD };
struct Value { Kind kind; R x; long n; };

struct Answer {                  // what the exact mathematics gives
    long code = 0;
    std::vector<Value> values;
    static Answer fail(long code) { Answer a; a.code = code; return a; }
    static Answer outside() { return fail(-999); }                   // a quantity on the way is outside the limit's domain
    Answer &f(const R &x) { values.push_back({F64, x, 0}); return *this; }
    Answer &f32(const R &x) { values.push_back({F32, x, 0}); return *this; }
    Answer &td(const R &x) { values.push_back({TD, x, 0}); return *this; }
    Answer &n(long i) { values.push_back({INT, R(0), i}); return *this; }
};

using Truth = std::function<Answer(const double *)>;
using Draw = std::function<void(std::mt19937_64 &, double *)>;
// Where a function's terms cancel, or a formula changes: its value number `value` is `at` when argument `by` is what the others ask for,
// and closest to it at some of the f64s that argument `with` can be. -1 is no such argument.
struct Tie { int value; double at; int by, with; };
struct Function { std::string name; std::vector<Arg> args; Truth truth; Draw draw; int thin; std::vector<Tie> ties = {}; };
inline std::vector<Function> &functions() { static std::vector<Function> all; return all; }

// A function by its arguments' ranges and its truth. `thin` divides the rows of a dear one.
inline void add(const char *name, std::vector<Arg> args, Truth t, int thin = 1) { functions().push_back({name, args, t, nullptr, thin, {}}); }
inline void add_drawn(const char *name, Draw draw, Truth t, int thin = 1) { functions().push_back({name, {}, t, draw, thin, {}}); }
// One row in eight of a function that is there already is drawn near one of its ties.
inline void tie(const char *name, int value, double at, int by, int with = -1) {
    for (Function &f : functions()) if (f.name == name) { f.ties.push_back({value, at, by, with}); return; }
    throw std::runtime_error(std::string("a tie for ") + name + ", which has no truth");
}
// One f64 result.
inline Answer one(const R &x) { return Answer().f(x); }

inline double draw(const Arg &a, std::mt19937_64 &rng) {
    auto unit = [&] { return std::generate_canonical<double, 53>(rng); };
    if (!a.special.empty() && rng() % 5 == 0) {
        double x = a.special[rng() % a.special.size()];
        if (a.how == 'i' || !std::isfinite(x) || rng() % 2) return x;
        if (x == 0 && rng() % 4) return (rng() % 2 ? 1 : -1) * std::exp(-unit() * 600);       // near 0, and one in four a subnormal
        int steps = 1 + rng() % 4;
        double to = rng() % 2 ? INFINITY : -INFINITY;
        while (steps--) x = std::nextafter(x, to);
        return a.how == 'f' ? (double)(float)x : x;
    }
    double x;
    if (a.how == 'l') x = std::exp(std::log(a.lo) + unit() * (std::log(a.hi) - std::log(a.lo)));
    else if (a.how == 'i') return a.lo + (double)(rng() % (uint64_t)(a.hi - a.lo + 1));
    else x = a.lo + unit() * (a.hi - a.lo);
    if (rng() % 8 == 0) x = std::round(x * 10) / 10;               // the round numbers people type
    return a.how == 'f' ? (double)(float)x : x;
}

// An argument of any size from 1e-270 to 1e270 half of the time, or of less, for `gen --wide`; a count and a day stay what they are.
inline double wide(const Arg &a, std::mt19937_64 &rng, double most) {
    double x = draw(a, rng);
    if (a.how == 'i' || rng() % 2) return x;
    double unit = std::generate_canonical<double, 53>(rng);
    return (a.lo < 0 && rng() % 2 ? -1 : 1) * std::pow(10.0, most * (2 * unit - 1));
}

// What argument t.by has to be for the value to be t.at, to some 80 bits or more: secants through the truth at two f64s, both on the side
// that the row is on, since a value may stay at its limit past it. NaN when that leads nowhere.
inline R balance(const Function &f, const double *row, const Tie &t) {
    double in[ARG_WORDS];
    std::memcpy(in, row, sizeof in);
    auto off = [&](double x) {
        in[t.by] = x;
        Answer a = f.truth(in);
        return a.code || (int)a.values.size() <= t.value ? nan_() : a.values[t.value].x - R(t.at);
    };
    double from = in[t.by], a = from, b = from + (from == 0 ? 0x1p-20 : from * 0x1p-10);
    R root = nan_();
    for (int i = 0; i < 40; i++) {
        R fa = off(a), fb = off(b), slope = (fb - fa) / (R(b) - R(a)), last = root;
        root = R(a) - fa / slope;
        if (!root.finite() || std::fabs(root.d()) > LARGEST) return nan_();
        if (abs(root - last) <= abs(root) * R(0x1p-100)) return root;
        double r = root.d(), gap = (a - r) * 0x1p-12, least = std::fabs(r) * 0x1p-50 + 1e-300;
        if (std::fabs(gap) < least) gap = std::copysign(least, gap);
        a = r + gap, b = r + 4 * gap;
    }
    return abs(root - R(a)) < abs(root) * R(0x1p-40) ? root : nan_();
}

// Moves a row to one of the function's ties: to the f64 nearest, to one some steps or some small part of it off, or to the pair of f64s
// that comes closest: a convergent of the arguments' ratio where the tie has one ratio, else the best of 4,096 neighbours.
inline void draw_tie(const Function &f, std::mt19937_64 &rng, double *in) {
    const Tie &t = f.ties[rng() % f.ties.size()];
    R root = balance(f, in, t);
    if (root.nan()) return;
    auto step = [](double x) { return std::nextafter(std::fabs(x), INFINITY) - std::fabs(x); };
    if (t.with < 0 || in[t.with] == 0 || root == R(0) || rng() % 3 == 0) {
        double x = root.d();
        int how = rng() % 3, steps = 1 + rng() % 4;
        if (how == 1) for (double to = rng() % 2 ? INFINITY : -INFINITY; steps--;) x = std::nextafter(x, to);
        if (how == 2) x += std::ldexp(rng() % 2 ? x : -x, -(int)(1 + rng() % 52));
        in[t.by] = x;
        return;
    }
    double x = in[t.with], far[ARG_WORDS];
    std::memcpy(far, in, sizeof far);
    far[t.with] = 2 * x;
    R twice = balance(f, far, t);
    if (abs(twice - root * R(2)) < abs(root) * R(0x1p-70)) {
        R left = abs(root / R(x)), limit(0x1p53), p0(1), q0(0), p1, q1(1);
        mpfr_floor(p1.v, left.v);
        for (int n = rng() % 2 ? 100 : 1 + rng() % 30; n--;) {        // the last that two f64s hold, or one before
            R whole, part;
            mpfr_floor(whole.v, left.v);
            part = left - whole;
            if (part < R(0x1p-300)) break;
            left = R(1) / part;
            mpfr_floor(whole.v, left.v);
            R p2 = whole * p1 + p0, q2 = whole * q1 + q0;
            if (p2 > limit || q2 > limit) break;
            p0 = p1, q0 = q1, p1 = p2, q1 = q2;
        }
        double p = p1.d(), q = q1.d();
        if (p == 0) return;
        int size = std::ilogb(x) - std::ilogb(q);
        in[t.with] = std::copysign(std::ldexp(q, size), x);
        in[t.by] = std::copysign(std::ldexp(p, size), root.d());
        return;
    }
    constexpr int NEIGHBOURS = 4096;
    double unit = step(x), to = step(root.d());
    far[t.with] = x + NEIGHBOURS * unit;
    R slope = (balance(f, far, t) - root) / R(NEIGHBOURS);
    if (!slope.finite()) return;
    auto rest = [&](const R &y) { R parts = y / R(to), whole; mpfr_rint(whole.v, parts.v, MPFR_RNDN); return (parts - whole).d(); };
    double start = rest(root), each = rest(slope), least = 1;
    int best = 0;
    for (int k = 0; k < NEIGHBOURS; k++) {
        double e = std::fabs(std::remainder(start + k * each, 1));
        if (e < least) least = e, best = k;
    }
    in[t.with] = x + best * unit;
    in[t.by] = (root + slope * R(best)).d();
}

// The error of `got` in ulps of the exact x: infinite where one of them is not a number and the other is, or where an f64 holds x
// exactly and got is another. Digits is the format's precision, and least its smallest exponent.
inline double ulps(const R &x, double got, int digits, int least) {
    if (x.nan() || std::isnan(got)) return x.nan() && std::isnan(got) ? 0 : INFINITY;
    double nearest = digits == 24 ? (double)mpfr_get_flt(x.v, MPFR_RNDN) : x.d();
    if (!std::isfinite(got) || !std::isfinite(nearest)) return got == nearest ? 0 : INFINITY;
    R off = abs(R(got) - x);
    if (mpfr_zero_p(x.v)) return got == 0 ? 0 : INFINITY;
    R gap = abs(R(nearest) - x) / abs(x);
    if (mpfr_zero_p(gap.v) || mpfr_get_exp(gap.v) < -320) return got == nearest ? 0 : INFINITY;       // x is that f64
    R unit(1);
    long e = std::max<long>(mpfr_get_exp(x.v) - digits, least);
    mpfr_mul_2si(unit.v, unit.v, e, MPFR_RNDN);
    return (off / unit).d();
}

inline FILE *every = nullptr;                                          // where each value past the limit is written, if anywhere
inline bool steps_too = false;                                        // whether a step of the truth past the domain puts the row outside it
struct Tally { long rows = 0, wrong = 0, unjudged = 0; double worst = 0; std::string at; double sum = 0; long inexact = 0; };

inline std::string describe(const Function &f, const uint64_t *row) {
    std::string s = f.name + "(";
    int n = f.args.empty() ? ARG_WORDS : (int)f.args.size();
    while (n > 1 && f.args.empty() && row[NAME_WORDS + n - 1] == 0) n--;
    for (int i = 0; i < n; i++) {
        char t[40];
        snprintf(t, sizeof t, "%s%.17g", i ? ", " : "", from_bits(row[NAME_WORDS + i]));
        s += t;
    }
    return s + ")";
}

inline void judge(const Function &f, const uint64_t *row, const uint64_t *got, Tally &t) {
    double in[ARG_WORDS];
    std::memcpy(in, row + NAME_WORDS, sizeof in);
    t.rows++;
    auto outside = [](double x) { return std::isfinite(x) && x != 0 && (std::fabs(x) < SMALLEST || std::fabs(x) > LARGEST); };
    for (double x : in) if (outside(x)) { t.unjudged++; return; }
    BEYOND = false;
    mpfr_clear_flags();
    Answer want;
    try { want = f.truth(in); }
    catch (const std::exception &e) {                                 // a truth that finds none is no verdict
        t.wrong++, t.worst = INFINITY, t.at = describe(f, row) + " " + e.what();
        if (every) fprintf(every, "inf\t%s\t0\t%s\n", describe(f, row).c_str(), e.what());
        return;
    }
    // A step too large even for MPFR leaves no truth to judge by. One too small is 0, as it is for an f64, and is judged.
    if (mpfr_overflow_p()) { t.unjudged++; return; }
    if (steps_too && BEYOND) { t.unjudged++; return; }
    if (steps_too) for (const Value &v : want.values) if (v.kind == F32 && !std::isfinite(mpfr_get_flt(v.x.v, MPFR_RNDN))) { t.unjudged++; return; }
    if (want.code == -999) { t.unjudged++; return; }
    for (const Value &v : want.values) if (v.kind == F64 && v.x.finite() && !mpfr_zero_p(v.x.v) && (abs(v.x) < R(SMALLEST) || abs(v.x) > R(LARGEST))) { t.unjudged++; return; }
    int index = 0;                                                    // the value it is about, from 1; 0 is the code
    auto note = [&](double e, const std::string &why) {
        if (e > ALARM) t.wrong++;
        if (e > ALARM && every) fprintf(every, "%.6g\t%s\t%d\t%s\n", e, describe(f, row).c_str(), index, why.c_str());
        if (e > t.worst || t.at.empty()) { t.worst = std::max(e, t.worst); t.at = describe(f, row) + " " + why; }
    };
    if ((long)got[0] != want.code) { note(INFINITY, "code " + std::to_string((long)got[0]) + ", want " + std::to_string(want.code)); return; }
    if (want.code) return;
    int w = 1;
    for (const Value &v : want.values) {
        index++;
        if (v.kind == INT) {
            long g = (long)got[w++];
            if (g != v.n) note(INFINITY, "is " + std::to_string(g) + ", want " + std::to_string(v.n));
            continue;
        }
        if (v.kind == TD) {                                         // a triple-double: held to 2^-140, and shown as that part of 2^-140
            R sum = R(from_bits(got[w])) + R(from_bits(got[w + 1])) + R(from_bits(got[w + 2]));
            w += 3;
            double head = from_bits(got[w - 3]), e;
            if (!v.x.finite()) e = v.x.nan() ? (std::isnan(head) ? 0 : INFINITY) : (head == v.x.d() ? 0 : INFINITY);
            else {
                R off = mpfr_zero_p(v.x.v) ? abs(sum) : abs((sum - v.x) / v.x);
                mpfr_mul_2si(off.v, off.v, 140, MPFR_RNDN);
                e = off.nan() ? INFINITY : off.d();
            }
            note(e, "is " + show(sum, 50) + ", exactly " + show(v.x, 50));
            t.sum += e, t.inexact++;
            continue;
        }
        double g = v.kind == F64 ? from_bits(got[w]) : 0;
        if (v.kind == F32) { float s; uint32_t b = (uint32_t)got[w]; std::memcpy(&s, &b, 4); g = s; }
        w++;
        double e = v.kind == F64 ? ulps(v.x, g, 53, -1074) : ulps(v.x, g, 24, -149);
        char t2[40];
        snprintf(t2, sizeof t2, "%.17g", g);
        note(e, std::string("is ") + t2 + ", exactly " + show(v.x));
        t.sum += e, t.inexact++;
    }
}

// The row's exact answer as a line of the golden file: the name, the arguments' bits, the code, and the values, each a letter and its
// bits (d an f64, f an f32, i an integer, t a triple-double's sum as three f64s). Empty for a row outside the domain.
inline std::string golden_line(const Function &f, const uint64_t *row) {
    double in[ARG_WORDS];
    std::memcpy(in, row + NAME_WORDS, sizeof in);
    for (double x : in) if (std::isfinite(x) && x != 0 && (std::fabs(x) < SMALLEST || std::fabs(x) > LARGEST)) return "";
    mpfr_clear_flags();
    Answer want = f.truth(in);
    if (want.code == -999 || mpfr_overflow_p()) return "";
    char t[80];
    std::string s = f.name + "\t";
    int n = f.args.empty() ? ARG_WORDS : (int)f.args.size();
    while (n > 1 && f.args.empty() && row[NAME_WORDS + n - 1] == 0) n--;
    for (int i = 0; i < n; i++) snprintf(t, sizeof t, "%s%016lx", i ? " " : "", (unsigned long)row[NAME_WORDS + i]), s += t;
    snprintf(t, sizeof t, "\t%ld\t", want.code), s += t;
    if (want.code) return s + "\n";
    for (const Value &v : want.values) {
        if (&v != &want.values[0]) s += " ";
        if (v.kind == F64 && v.x.finite() && !mpfr_zero_p(v.x.v) && (abs(v.x) < R(SMALLEST) || abs(v.x) > R(LARGEST))) return "";
        auto bits = [](double d) { uint64_t b; std::memcpy(&b, &d, 8); return (unsigned long)b; };
        if (v.kind == INT) snprintf(t, sizeof t, "i%016lx", (unsigned long)v.n);
        if (v.kind == F64) snprintf(t, sizeof t, "d%016lx", bits(v.x.d()));
        if (v.kind == F32) { float g = mpfr_get_flt(v.x.v, MPFR_RNDN); uint32_t b; std::memcpy(&b, &g, 4); snprintf(t, sizeof t, "f%016lx", (unsigned long)b); }
        if (v.kind == TD) {
            R left = v.x;
            double h = left.d(); left = left - R(h);
            double m = v.x.finite() ? left.d() : 0; left = left - R(m);
            double l = v.x.finite() ? left.d() : 0;
            snprintf(t, sizeof t, "t%016lx%016lx%016lx", bits(h), bits(m), bits(l));
        }
        s += t;
    }
    return s + "\n";
}

inline std::vector<uint64_t> slurp(const char *path) {
    FILE *f = fopen(path, "rb");
    if (!f) throw std::runtime_error(std::string("cannot read ") + path);
    std::vector<uint64_t> out;
    uint64_t buffer[4096];
    size_t n;
    while ((n = fread(buffer, 8, 4096, f)) > 0) out.insert(out.end(), buffer, buffer + n);
    fclose(f);
    return out;
}

inline int harness(int argc, char **argv) {
    std::string only, cases;
    bool any_size = false;
    double reach = 270;
    long bits_used = 500;
    std::vector<std::string> a;
    for (int i = 1; i < argc; i++) {
        if (std::string(argv[i]) == "--only" && i + 1 < argc) only = argv[++i];
        else if (std::string(argv[i]) == "--cases" && i + 1 < argc) cases = argv[++i];
        else if (std::string(argv[i]) == "--wide" && i + 1 < argc) any_size = true, reach = atof(argv[++i]);
        else if (std::string(argv[i]) == "--bits" && i + 1 < argc) bits_used = atol(argv[++i]), steps_too = true;
        else if (std::string(argv[i]) == "--wrong" && i + 1 < argc) every = fopen(argv[++i], "w");
        else a.push_back(argv[i]);
    }
    if (a.size() == 1 && a[0] == "names") {
        for (const Function &f : functions()) puts(f.name.c_str());
        return 0;
    }
    if (a.size() == 4 && a[0] == "gen") {
        FILE *f = fopen(a[3].c_str(), "wb");
        if (!f) return 2;
        long rows = atol(a[2].c_str()), total = 0;
        uint64_t k = 0;
        for (const Function &fn : functions()) {
            std::mt19937_64 rng(strtoull(a[1].c_str(), nullptr, 10) * 1000003 + ++k), again(rng() ^ k);
            if (fn.name.find(only) == std::string::npos) continue;
            bool single = false;                                       // a function of f32s
            for (const Arg &arg : fn.args) single |= arg.how == 'f';
            for (long r = 0; r < (rows ? std::max(rows / fn.thin, 8L) : 0); r++, total++) {
                uint64_t row[ROW] = {0};
                double in[ARG_WORDS] = {0};
                std::memcpy(row, fn.name.c_str(), std::min<size_t>(fn.name.size(), 47));
                if (fn.draw) fn.draw(rng, in);
                else for (size_t i = 0; i < fn.args.size(); i++) in[i] = any_size ? wide(fn.args[i], rng, single ? 30 : reach) : draw(fn.args[i], rng);
                if (!fn.ties.empty() && again() % 8 == 0) draw_tie(fn, again, in);
                if (!fn.args.empty() && again() % 128 == 0) {         // a NaN in one place, whichever it is
                    size_t i = again() % fn.args.size();
                    if (fn.args[i].how != 'i') in[i] = NAN;
                }
                std::memcpy(row + NAME_WORDS, in, sizeof in);
                fwrite(row, 8, ROW, f);
            }
        }
        std::ifstream more(cases);
        if (!cases.empty() && !more) { fprintf(stderr, "truth: cannot read %s\n", cases.c_str()); return 2; }
        for (std::string line, name; std::getline(more, line);) {
            std::istringstream words(line);
            if (!(words >> name) || name[0] == '#' || name.find(only) == std::string::npos) continue;
            uint64_t row[ROW] = {0};
            double in[ARG_WORDS] = {0};
            std::memcpy(row, name.c_str(), std::min<size_t>(name.size(), 47));
            std::string word;
            for (int i = 0; i < ARG_WORDS && words >> word && word[0] != '#'; i++) in[i] = strtod(word.c_str(), nullptr);
            std::memcpy(row + NAME_WORDS, in, sizeof in);
            fwrite(row, 8, ROW, f), total++;
        }
        fclose(f);
        printf("truth: %ld rows written\n", total);
        return 0;
    }
    if (a.size() == 3 && a[0] == "golden") {
        std::vector<uint64_t> in = slurp(a[1].c_str());
        std::map<std::string, const Function *> by;
        for (const Function &f : functions()) by[f.name] = &f;
        size_t rows = in.size() / ROW;
        std::vector<std::string> lines(rows);
        unsigned workers = std::max(1u, std::thread::hardware_concurrency());
        std::vector<std::thread> pool;
        for (unsigned w = 0; w < workers; w++) pool.emplace_back([&, w] {
            for (size_t r = w; r < rows; r += workers) lines[r] = golden_line(*by.at((const char *)&in[r * ROW]), &in[r * ROW]);
            mpfr_free_cache();
        });
        for (auto &t : pool) t.join();
        FILE *f = fopen(a[2].c_str(), "wb");
        if (!f) return 2;
        long n = 0;
        for (const std::string &s : lines) n += !s.empty(), fputs(s.c_str(), f);
        fclose(f);
        printf("truth: %ld golden rows\n", n);
        return 0;
    }
    if (a.size() == 3 && a[0] == "check") {
        std::vector<uint64_t> in = slurp(a[1].c_str()), out = slurp(a[2].c_str());
        size_t rows = in.size() / ROW;
        if (!rows || in.size() % ROW || out.size() != rows * ANSWER) { printf("truth: %zu rows, %zu words of answers\n", rows, out.size()); return 2; }
        std::map<std::string, const Function *> by;
        for (const Function &f : functions()) by[f.name] = &f;
        unsigned workers = std::max(1u, std::thread::hardware_concurrency());
        std::vector<std::map<std::string, Tally>> parts(workers);
        std::vector<std::thread> pool;
        for (unsigned w = 0; w < workers; w++) pool.emplace_back([&, w] {
            BITS = bits_used;
            for (size_t r = w; r < rows; r += workers) {
                const char *name = (const char *)&in[r * ROW];
                auto it = by.find(name);
                if (it == by.end()) { parts[w][name].wrong++; parts[w][name].at = "no such function"; continue; }
                judge(*it->second, &in[r * ROW], &out[r * ANSWER], parts[w][name]);
            }
            mpfr_free_cache();
        });
        for (auto &t : pool) t.join();
        std::map<std::string, Tally> all;
        for (auto &p : parts) for (auto &[n, t] : p) {
            Tally &s = all[n];
            s.rows += t.rows, s.wrong += t.wrong, s.unjudged += t.unjudged, s.sum += t.sum, s.inexact += t.inexact;
            if (s.at.empty() || t.worst > s.worst) { s.worst = std::max(s.worst, t.worst); s.at = t.at; }
        }
        long wrong = 0, judged = 0, unjudged = 0;
        printf("%-44s %8s %8s %10s %10s  %s\n", "function", "rows", "unjudged", "mean ulp", "worst ulp", "at");
        for (const Function &f : functions()) {
            if (!all.count(f.name)) continue;
            Tally &t = all[f.name];
            if (t.rows >= 50 && 3 * (t.rows - t.unjudged) < t.rows) t.wrong++, t.at = "too few rows inside the domain to judge it by";
            wrong += t.wrong, judged += t.rows - t.unjudged, unjudged += t.unjudged;
            printf("%-44s %8ld %8ld %10.4f %10.6f %s %s\n", f.name.c_str(), t.rows, t.unjudged, t.inexact ? t.sum / t.inexact : 0, t.worst,
                   t.wrong ? "WRONG" : " ", t.wrong ? (std::to_string(t.wrong) + " rows, the worst " + t.at).c_str() : "");
        }
        for (auto &[n, t] : all) if (!by.count(n)) { printf("%s: %s\n", n.c_str(), t.at.c_str()); wrong++; }
        printf("truth: %ld rows of %zu functions judged, %ld past the limit of %g ulp; %ld more outside its domain (MPFR %s, %d bits)\n", judged, all.size(), wrong, LIMIT, unjudged,
               mpfr_get_version(), (int)bits_used);
        return wrong ? 1 : 0;
    }
    fprintf(stderr, "usage: truth names | truth gen <seed> <rows> <file> | truth check <arguments> <answers> [--wrong <file>] | truth golden <arguments> <file>  [--only <text>] [--cases <file>]\n");
    return 2;
}
