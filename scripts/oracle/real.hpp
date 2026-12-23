// real.hpp — real numbers of 500 bits, or as many as asked for, over MPFR, with the operators a formula needs. Used by truth.cpp alone.
//
// MPFR rounds every operation correctly, so a formula of a few hundred steps is right to 480 bits or so, and one that cancels a hundred
// of them is still far past the 53 of what it judges.
#pragma once
#include <cstdint>
#include <cstring>
#include <mpfr.h>
#include <string>
#include <utility>

// The precision that new numbers get: 500 bits, or what a `Precision` in scope says.
inline thread_local mpfr_prec_t BITS = 500;
struct Precision {
    mpfr_prec_t before;
    explicit Precision(mpfr_prec_t bits) : before(BITS) { BITS = bits; }
    ~Precision() { BITS = before; }
};

// Whether a result since it was last cleared was a size that the limit does not hold for: not 0 and not from 1e-270 to 1e270.
inline thread_local bool BEYOND = false;
inline void watch(const mpfr_t v) { if (mpfr_regular_p(v) && (mpfr_get_exp(v) > 897 || mpfr_get_exp(v) < -896)) BEYOND = true; }

struct Quiet { bool before = BEYOND; ~Quiet() { BEYOND = before; } };       // for a search, whose last differences are as small as they come

struct R {
    mpfr_t v;
    R() { mpfr_init2(v, BITS); mpfr_set_zero(v, 1); }
    R(double x) { mpfr_init2(v, BITS); mpfr_set_d(v, x, MPFR_RNDN); }
    R(int x) { mpfr_init2(v, BITS); mpfr_set_si(v, x, MPFR_RNDN); }
    R(long x) { mpfr_init2(v, BITS); mpfr_set_si(v, x, MPFR_RNDN); }
    R(const char *decimal) { mpfr_init2(v, BITS); mpfr_set_str(v, decimal, 10, MPFR_RNDN); }
    R(const R &o) { mpfr_init2(v, BITS); mpfr_set(v, o.v, MPFR_RNDN); }
    R(R &&o) noexcept { mpfr_init2(v, 2); mpfr_swap(v, o.v); }
    R &operator=(const R &o) { mpfr_set(v, o.v, MPFR_RNDN); return *this; }
    R &operator=(R &&o) noexcept { mpfr_swap(v, o.v); return *this; }
    ~R() { mpfr_clear(v); }
    double d() const { return mpfr_get_d(v, MPFR_RNDN); }
    bool finite() const { return mpfr_number_p(v); }
    bool nan() const { return mpfr_nan_p(v); }
};

#define R_BINARY(op, fn) \
    inline R operator op(const R &a, const R &b) { R r; fn(r.v, a.v, b.v, MPFR_RNDN); watch(r.v); return r; } \
    inline R &operator op##=(R &a, const R &b) { fn(a.v, a.v, b.v, MPFR_RNDN); watch(a.v); return a; }
R_BINARY(+, mpfr_add)
R_BINARY(-, mpfr_sub)
R_BINARY(*, mpfr_mul)
R_BINARY(/, mpfr_div)
#undef R_BINARY
inline R operator-(const R &a) { R r; mpfr_neg(r.v, a.v, MPFR_RNDN); return r; }
// Comparisons with a NaN are false, as IEEE's are.
inline bool operator<(const R &a, const R &b) { return mpfr_less_p(a.v, b.v); }
inline bool operator>(const R &a, const R &b) { return mpfr_greater_p(a.v, b.v); }
inline bool operator<=(const R &a, const R &b) { return mpfr_lessequal_p(a.v, b.v); }
inline bool operator>=(const R &a, const R &b) { return mpfr_greaterequal_p(a.v, b.v); }
inline bool operator==(const R &a, const R &b) { return mpfr_equal_p(a.v, b.v); }

#define R_UNARY(name, fn) inline R name(const R &a) { R r; fn(r.v, a.v, MPFR_RNDN); watch(r.v); return r; }
R_UNARY(exp, mpfr_exp)
R_UNARY(ln, mpfr_log)
R_UNARY(sin, mpfr_sin)
R_UNARY(cos, mpfr_cos)
R_UNARY(tan, mpfr_tan)
R_UNARY(acos, mpfr_acos)
R_UNARY(atan, mpfr_atan)
R_UNARY(sqrt, mpfr_sqrt)
R_UNARY(abs, mpfr_abs)
#undef R_UNARY
inline R pow(const R &a, const R &b) { R r; mpfr_pow(r.v, a.v, b.v, MPFR_RNDN); watch(r.v); return r; }
inline R atan2(const R &y, const R &x) { R r; mpfr_atan2(r.v, y.v, x.v, MPFR_RNDN); return r; }
// The sine and cosine of x parts of a turn of `turn` parts: exactly 0 and ±1 where they are.
inline R sin_part(const R &x, unsigned long turn) { R r; mpfr_sinu(r.v, x.v, turn, MPFR_RNDN); return r; }
inline R cos_part(const R &x, unsigned long turn) { R r; mpfr_cosu(r.v, x.v, turn, MPFR_RNDN); return r; }
inline R min(const R &a, const R &b) { return b < a ? b : a; }
inline R max(const R &a, const R &b) { return b > a ? b : a; }
inline R clamp(const R &x, const R &lo, const R &hi) { return x < lo ? lo : (x > hi ? hi : x); }
inline R pi() { R r; mpfr_const_pi(r.v, MPFR_RNDN); return r; }
inline R nan_() { R r; mpfr_set_nan(r.v); return r; }
inline std::string show(const R &a, int digits = 25) {
    char *s = nullptr;
    mpfr_asprintf(&s, "%.*Rg", digits, a.v);
    std::string out(s);
    mpfr_free_str(s);
    return out;
}
inline double from_bits(uint64_t b) { double x; std::memcpy(&x, &b, 8); return x; }
inline uint64_t to_bits(double x) { uint64_t b; std::memcpy(&b, &x, 8); return b; }
