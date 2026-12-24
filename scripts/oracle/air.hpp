// air.hpp — the formulas that several of truth_*.cpp share, in 500-bit MPFR, from docs/architecture/math.md and its sources.
#pragma once
#include "harness.hpp"
#include <array>

namespace air {
inline R dec(const char *s) { return R(s); }
struct Constants {
    R g{"9.80665"}, r{"287.05287"}, cp{1005}, kelvin{"273.15"}, eps{"0.622"}, rv{"461.5"}, lv{2501000};
    R a{"17.67"}, b{"243.5"}, e0{"611.2"}, lapse{"0.0065"}, omega{"0.00007292115"};
    R sigma;                                            // 2 π⁵ k⁴ / (15 h³ c²), the SI's exact k, h and c
    Constants() {
        R k("1.380649e-23"), h("6.62607015e-34"), c(299792458);
        R p = pi();
        sigma = R(2) * p * p * p * p * p * k * k * k * k / (R(15) * h * h * h * c * c);
    }
};
inline const Constants &K() { thread_local std::map<mpfr_prec_t, Constants> all; return all[BITS]; }      // each to the precision in use

// p e^x. Nothing grows to nothing, however large e^x is, and an infinite p stays so: MPFR's own exponents end at 10^(10^18).
inline R grown(const R &p, const R &x) { return !mpfr_regular_p(p.v) && x.finite() ? p : p * exp(x); }

// The standard atmosphere, layer by layer from its bases and gradients (ISO 2533, US76 table 4).
struct Layer { R h, t, l, p, rho; };
inline const std::vector<Layer> &layers() {
    thread_local std::vector<Layer> all = [] {
        Precision p500(500);
        const char *base[8] = {"0", "11000", "20000", "32000", "47000", "51000", "71000", "84852"};
        const char *grad[8] = {"-0.0065", "0", "0.001", "0.0028", "0", "-0.0028", "-0.002", "0"};
        std::vector<Layer> v;
        R t("288.15"), p(101325);
        for (int i = 0; i < 8; i++) {
            R h(base[i]), l(grad[i]);
            v.push_back({h, t, l, p, p / (K().r * t)});
            if (i == 7) break;
            R dh = R(base[i + 1]) - h, t1 = t + l * dh;
            p = mpfr_zero_p(l.v) ? p * exp(-K().g * dh / (K().r * t)) : p * pow(t1 / t, -K().g / (l * K().r));
            t = t1;
        }
        return v;
    }();
    return all;
}
inline const Layer &layer(const R &h) {
    const auto &v = layers();
    size_t i = 0;
    while (i + 1 < v.size() && h > v[i + 1].h) i++;
    return v[i];
}
inline R isa_t(const R &h) {
    const Layer &y = layer(h);
    if (h.nan()) return h;
    return mpfr_zero_p(y.l.v) ? y.t : y.t + y.l * (h - y.h);
}
inline R isa_p(const R &h) {
    const Layer &y = layer(h);
    return mpfr_zero_p(y.l.v) ? y.p * exp(-K().g * (h - y.h) / (K().r * y.t)) : y.p * pow(isa_t(h) / y.t, -K().g / (y.l * K().r));
}
inline R isa_rho(const R &h) { return isa_p(h) / (K().r * isa_t(h)); }
// Where the standard's pressure is p.
inline R isa_h(const R &p) {
    const auto &v = layers();
    size_t i = 0;
    while (i + 1 < v.size() && p < v[i + 1].p) i++;
    const Layer &y = v[i];
    if (mpfr_zero_p(y.l.v)) return y.h - K().r * y.t / K().g * ln(p / y.p);
    return y.h + y.t / y.l * (pow(p / y.p, -y.l * K().r / K().g) - R(1));
}
// Where the standard's density is rho: ρ = ρ_b (T/T_b)^(-g/(LR) - 1).
inline R isa_h_of_density(const R &rho) {
    const auto &v = layers();
    size_t i = 0;
    while (i + 1 < v.size() && rho < v[i + 1].rho) i++;
    const Layer &y = v[i];
    if (mpfr_zero_p(y.l.v)) return y.h - K().r * y.t / K().g * ln(rho / y.rho);
    return y.h + y.t / y.l * (pow(rho / y.rho, R(1) / (-K().g / (y.l * K().r) - R(1))) - R(1));
}

// Bolton's saturation vapour pressure (Pa) at t °C.
inline R es(const R &t) {
    if (t <= -K().b) return R(0);
    return K().e0 * exp(K().a * t / (t + K().b));
}
inline R theta(const R &t, const R &p) { return t * pow(R(100000) / p, K().r / K().cp); }
inline R coriolis(const R &lat) { return R(2) * K().omega * sin(lat); }
constexpr double TINY = 0x1p-52;                         // 1.x's f64::EPSILON
constexpr double INF = std::numeric_limits<double>::infinity(), NaN = std::numeric_limits<double>::quiet_NaN();
}
