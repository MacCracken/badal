// truth_cloud.cpp — the exact values of the clouds as bodies: how thick and how dense each type is, its density at a point, what the light of the
// sun passes, and the cover of a map at a place. From docs/architecture/math.md, "Clouds as Bodies"; the integrals are sums here.
#include "air.hpp"
using namespace air;

static R f32(double x) { return R((double)(float)x); }                // an argument as the f32 that the port takes

// Cumulus, stratus, cirrus, cumulonimbus, stratocumulus, altostratus, altocumulus, nimbostratus, cirrostratus, cirrocumulus.
struct Type { int thin, thick; const char *per_km; char shape; };
static const Type TYPES[10] = {{100, 2000, "127.79", 'd'}, {50, 500, "58.83", 's'}, {700, 2900, "0.130", 'w'}, {3000, 15000, "121.12", 'a'},
                               {500, 1000, "39.37", 'r'}, {1000, 5000, "72.40", 's'}, {100, 500, "39.37", 'r'}, {2000, 8000, "83.46", 's'},
                               {700, 2900, "0.662", 's'}, {100, 500, "0.662", 'r'}};
static bool is_type(double k) { return k >= 0 && k < 10; }
static R extinction(int k) { return R(TYPES[k].per_km) / R(1000); }

static R profile(char shape, const R &h) {
    switch (shape) {
        case 'd': return R(1) - h * h;
        case 'r': return R(1) - h * h * h * h;
        case 'w': return R(4) * h - R(4) * h * h;
        case 'a': {
            R s = clamp(R(5) * h - R(3), R(0), R(1));
            return R(1) / R(2) + (R(3) * s * s - R(2) * s * s * s) / R(2);
        }
        default: return R(1);
    }
}
// The profile's integral from h to 1, by Boole's rule over each piece, which is exact for a polynomial of degree 5 or less.
static R above(char shape, const R &h) {
    R sum(0), cuts[4] = {R(0), R(3) / R(5), R(4) / R(5), R(1)};
    for (int i = 0; i < 3; i++) {
        R a = max(h, cuts[i]), b = cuts[i + 1];
        if (!(a < b)) continue;
        R q = (b - a) / R(4);
        // inside a piece the anvil's ends are those of its own side: the profile is continuous
        sum += (R(7) * profile(shape, a) + R(32) * profile(shape, a + q) + R(12) * profile(shape, a + q * R(2)) + R(32) * profile(shape, a + q * R(3)) + R(7) * profile(shape, b))
               * (b - a) / R(90);
    }
    return sum;
}

// The depth that stands for clouds of the depth t over the share c of the ground, from the light that arrives.
static R depth(const R &t, const R &c) {
    if (mpfr_zero_p(c.v) || mpfr_zero_p(t.v)) return R(0);
    if (c == R(1)) return t;
    R lost;
    mpfr_expm1(lost.v, (-t).v, MPFR_RNDN);
    lost = lost * c;
    mpfr_log1p(lost.v, lost.v, MPFR_RNDN);
    return -lost;
}

// What is between two values of a cell's row, past the ends of a map of n cells too: the map, its mirror image, and so on.
struct Span { long i, j; R part; };
static Span span(const R &at, const R &spacing, long n) {
    R f = at / spacing, whole, turn, twice((double)(2 * n));
    mpfr_floor(whole.v, f.v);
    auto cell = [&](const R &x) {
        mpfr_floor(turn.v, (x / twice).v);
        long r = (long)(x - turn * twice).d();
        return r < n ? r : 2 * n - 1 - r;
    };
    return {cell(whole), cell(whole + R(1)), f - whole};
}
// The cover at the place (x, z), with the cells of a map of 3 by 2 at `cells`.
static R cover(const double *cells, double ox, double oz, double d, const R &x, const R &z) {
    Span a = span(x - f32(ox), f32(d), 3), b = span(z - f32(oz), f32(d), 2);
    auto cell = [&](long i, long j) { return clamp(f32(cells[3 * j + i]), R(0), R(1)); };
    R one_(1);
    return (one_ - b.part) * ((one_ - a.part) * cell(a.i, b.i) + a.part * cell(a.j, b.i)) + b.part * ((one_ - a.part) * cell(a.i, b.j) + a.part * cell(a.j, b.j));
}
// Whether one of the four cells next to the place is a NaN, or the map has none for another reason.
static bool no_cover(const double *cells, double ox, double oz, double d, const R &x, const R &z) {
    if (!((float)d > 0) || !std::isfinite((float)d) || !std::isfinite((float)ox) || !std::isfinite((float)oz) || !x.finite() || !z.finite()) return true;
    Span a = span(x - f32(ox), f32(d), 3), b = span(z - f32(oz), f32(d), 2);
    for (long i : {a.i, a.j}) for (long j : {b.i, b.j}) if (std::isnan(cells[3 * j + i])) return true;
    return false;
}

void register_clouds() {
    Arg kind{'i', -1, 10, {}}, share{'u', -0.1, 1.1, {0, 1, 0.5, 0.6, 0.8, 0.25, NaN}};
    Arg sky{'u', -0.1, 1.1, {0, 1, 0.5, 0.0625, 0.9375, 0.125, NaN}}, noise{'u', -0.1, 1.1, {0, 1, 0.5, 0.25, 0.75, INF, -INF, NaN}};
    add("badal_cloud_type_typical_thickness_range", {kind}, [](const double *a) {
        return is_type(a[0]) ? Answer().f(R(TYPES[(int)a[0]].thin)).f(R(TYPES[(int)a[0]].thick)) : Answer().f(R(0)).f(R(0));
    }, 20);
    add("badal_cloud_type_extinction", {kind}, [](const double *a) { return one(is_type(a[0]) ? extinction(a[0]) : R(0)); }, 20);
    add("badal_cloud_type_profile", {kind, share}, [](const double *a) {
        if (std::isnan(a[1])) return one(nan_());
        return one(is_type(a[0]) && a[1] >= 0 && a[1] <= 1 ? profile(TYPES[(int)a[0]].shape, R(a[1])) : R(0));
    });
    auto full = [](const double *a) {                                 // C, 0 where there is no cloud
        if (!is_type(a[0]) || !(a[2] >= 0 && a[2] <= 1)) return R(0);
        return clamp(R(a[1]), R(0), R(1)) * profile(TYPES[(int)a[0]].shape, R(a[2]));
    };
    add("badal_cloud_extinction", {kind, sky, share, noise}, [=](const double *a) {
        if (std::isnan(a[1]) || std::isnan(a[2]) || std::isnan(a[3])) return one(nan_());
        R c = full(a), one_(1);
        if (!(c > R(0))) return one(R(0));
        if (c == one_) return one(extinction(a[0]));
        R w = min(R(1) / R(8), min(R(2) * c, R(2) * (one_ - c)));
        return one(extinction(a[0]) * clamp(R(1) / R(2) + (R(a[3]) - one_ + c) / w, R(0), one_));
    });
    add("badal_cloud_mean_extinction", {kind, sky, share}, [=](const double *a) {
        if (std::isnan(a[1]) || std::isnan(a[2])) return one(nan_());
        R c = full(a);
        return one(is_type(a[0]) ? c * extinction(a[0]) : R(0));
    });
    Arg thickness{'l', 1, 20000, {1000, 0, -1, INF, NaN}}, zenith{'u', -0.2, 1.7, {0, 1.5707963267948966, 1, INF, NaN}};
    add("badal_cloud_optical_depth", {kind, thickness, sky, zenith}, [](const double *a) {
        if (std::isnan(a[1]) || std::isnan(a[2]) || !std::isfinite(a[3])) return one(nan_());
        R up = cos(R(a[3]));
        if (!(up > R(0))) return one(R(INF));
        if (!is_type(a[0]) || !(a[1] > 0) || !(a[2] > 0)) return one(R(0));
        int k = a[0];
        return one(depth(extinction(k) * above(TYPES[k].shape, R(0)) * R(a[1]) / up, min(R(a[2]), R(1))));
    });
    Arg cell{'u', -0.2, 1.2, {0, 0, 1, 0.5}}, last{'u', -0.2, 1.2, {0, 1, 0.5, NaN}};
    Arg origin{'u', -1e4, 1e4, {0, -500}}, spacing{'l', 10, 1e4, {100, 1000}}, place{'u', -3e4, 3e4, {0, 100, 1000, -500, 1e9}};
    Arg drift{'u', -1e5, 1e5, {0, 0, 500, 12345.678}};
    std::vector<Arg> map{cell, cell, cell, cell, cell, last, origin, origin, spacing};
    auto with = [](std::vector<Arg> a, const std::vector<Arg> &b) { a.insert(a.end(), b.begin(), b.end()); return a; };
    add("badal_cloud_coverage_map_at", with(map, {place, place, drift, drift}), [](const double *a) {
        if (!std::isfinite(a[9]) || !std::isfinite(a[10]) || !std::isfinite(a[11]) || !std::isfinite(a[12])) return one(nan_());
        R x = R(a[9]) - R(a[11]), z = R(a[10]) - R(a[12]);
        return one(no_cover(a, a[6], a[7], a[8], x, z) ? nan_() : cover(a, a[6], a[7], a[8], x, z));
    });
    Arg base{'u', 0, 12000, {1000, 0}}, top{'u', 0, 16000, {2000, 1000}}, altitude{'u', -100, 14000, {0, 0, 1000, 2000}};
    Arg aside{'u', -1, 1, {0, 1, NaN}}, up{'u', -0.1, 1, {1, 0.5, 0, 1e-3}}, flat{'i', 0, 1, {}};
    // the map, a place, its drift, and then the layer's base, top and type, the altitude, the sun's direction, and 1 for the layer's own cover,
    // which is the first cell
    add("badal_cloud_layer_optical_depth", with(map, {place, place, drift, drift, base, top, kind, altitude, aside, up, aside, flat}), [](const double *a) {
        R low = f32(a[13]), high = f32(a[14]), at(a[16]), sx(a[17]), sy(a[18]), sz(a[19]);
        for (int i : {13, 14, 16, 17, 18, 19}) if (!std::isfinite(a[i])) return one(nan_());
        if (!std::isfinite((float)a[13]) || !std::isfinite((float)a[14])) return one(nan_());
        if (!(a[18] > 0)) return one(R(INF));
        if (!(low < high) || !(at < high) || !is_type(a[15])) return one(R(0));
        R from = max(low, at), ahead = ((from + high) / R(2) - at) / sy, c;
        if (a[20] != 0) {
            if (std::isnan(a[0])) return one(nan_());
            c = clamp(f32(a[0]), R(0), R(1));
        } else {
            for (int i = 9; i < 13; i++) if (!std::isfinite(a[i])) return one(nan_());
            R far(1000000), x = R(a[9]) - R(a[11]) + clamp(ahead * sx, -far, far), z = R(a[10]) - R(a[12]) + clamp(ahead * sz, -far, far);
            if ((float)a[8] < 0.001) return one(nan_());
            if (no_cover(a, a[6], a[7], a[8], x, z)) return one(nan_());
            c = cover(a, a[6], a[7], a[8], x, z);
        }
        int k = a[15];
        R t = extinction(k) * (high - low) * above(TYPES[k].shape, (from - low) / (high - low)) * sqrt(sx * sx + sy * sy + sz * sz) / sy;
        return one(depth(t, c));
    });
}
