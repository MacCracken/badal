// truth_td.cpp — the triple-double layer (src/td.cyr) against MPFR. The limit's column is in units of 2^-140 of the result here.
#include "harness.hpp"

static Answer td(const R &x) { return Answer().td(x); }
static R three(const double *a) { return R(a[0]) + R(a[1]) + R(a[2]); }

// A triple-double of about `size`: three words, each some 2^-53 of the one before.
static void words(std::mt19937_64 &rng, double *out, double lo, double hi) {
    auto unit = [&] { return std::generate_canonical<double, 53>(rng); };
    out[0] = lo + unit() * (hi - lo);
    if (rng() % 6 == 0) out[0] = std::round(out[0]);
    out[1] = out[0] * (unit() - 0.5) * 0x1p-53;
    out[2] = out[1] * (unit() - 0.5) * 0x1p-53;
    if (rng() % 6 == 0) out[1] = out[2] = 0;
}
static Draw pair(double lo, double hi) { return [=](std::mt19937_64 &g, double *a) { words(g, a, lo, hi); words(g, a + 3, lo, hi); }; }
static Draw single(double lo, double hi) { return [=](std::mt19937_64 &g, double *a) { words(g, a, lo, hi); }; }

void register_td() {
    add_drawn("td.add", pair(0, 1e6), [](const double *a) { return td(three(a) + three(a + 3)); });
    add_drawn("td.mul", pair(-1e6, 1e6), [](const double *a) { return td(three(a) * three(a + 3)); });
    add_drawn("td.div", pair(0.1, 1e6), [](const double *a) { return td(three(a) / three(a + 3)); });
    add_drawn("td.sqrt", single(1e-9, 1e6), [](const double *a) { return td(sqrt(three(a))); });
    add_drawn("td.exp", single(-600, 600), [](const double *a) { return td(exp(three(a))); });
    add_drawn("td.exp_small", single(-1, 1), [](const double *a) { return td(exp(three(a))); });
    add_drawn("td.ln", single(1.5, 1e6), [](const double *a) { return td(ln(three(a))); });
    add_drawn("td.ln_small", single(1e-9, 0.7), [](const double *a) { return td(ln(three(a))); });
    add_drawn("td.pow", [](std::mt19937_64 &g, double *a) { words(g, a, 1.1, 40); words(g, a + 3, 0.1, 35); },
              [](const double *a) { return td(pow(three(a), three(a + 3))); });
    add("td.sin", {{'u', -1e3, 1e3, {1e-9, 1e-7, 1e-5, 1e15, 1e22, 1.0}}}, [](const double *a) { return td(sin(R(a[0]))); });
    add("td.cos", {{'u', -1e3, 1e3, {1e-9, 1e-7, 1e-5, 1e15, 1e22, 1.0}}}, [](const double *a) { return td(cos(R(a[0]))); });
    add_drawn("td.sin_td", single(0.1, 1.4), [](const double *a) { return td(sin(three(a))); });
    add_drawn("td.cos_td", single(1.7, 4.6), [](const double *a) { return td(cos(three(a))); });
    add("td.sin_deg", {{'u', -720, 720, {30, 45, 90, 180, 270, 360, -90, 1e6, 1e17, 1e-9}}}, [](const double *a) { return td(sin_part(R(a[0]), 360)); });
    add("td.cos_deg", {{'u', -720, 720, {0, 30, 45, 60, 90, 180, 270, 360, -90, 1e6, 1e17}}}, [](const double *a) { return td(cos_part(R(a[0]), 360)); });
    add_drawn("td.atan2", [](std::mt19937_64 &g, double *a) {
        words(g, a, -10, 10); words(g, a + 3, -10, 10);
        int k = g() % 8;
        double s = k == 0 ? 1e-9 : k == 1 ? 1e-30 : 1;
        int which = g() % 2 ? 3 : 0;
        for (int i = 0; i < 3; i++) a[which + i] *= s;
        if (a[0] == 0) a[0] = 1;                                    // the sign of a zero is not the layer's to keep
    }, [](const double *a) { return td(atan2(three(a), three(a + 3))); });
    add_drawn("td.round", single(-1e6, 1e6), [](const double *a) { return one(three(a)); });
    add_drawn("td.round_f32", [](std::mt19937_64 &g, double *a) {
        words(g, a, -1e6, 1e6);
        if (g() % 2) { float f = (float)a[0]; a[0] = ((double)f + (double)std::nextafterf(f, INFINITY)) / 2; a[1] = (g() % 3 - 1.0) * 1e-15; a[2] = 0; }   // halfway
    }, [](const double *a) { return Answer().f32(three(a)); });
}
