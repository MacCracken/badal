// lift.hpp — a lifted parcel in MPFR: its condensation level by bisection and the secant method, and the pseudo-adiabat by extrapolation
// (Gragg, Bulirsch and Stoer), which shares nothing with the port's Taylor series.
#pragma once
#include "air.hpp"

namespace air {
// The root in (lo, hi), 0 < lo, of a function that is negative at lo and positive at hi: bisection of the ratio down to about an f64, then
// the secant method to the last bits of the precision in use.
template <class F> R root(F f, R lo, R hi) {
    Quiet differences;
    for (int i = 0; i < 90; i++) {
        R mid = sqrt(lo * hi);
        (f(mid) < R(0) ? lo : hi) = mid;
    }
    R flo = f(lo), fhi = f(hi);
    for (int i = 0; i < 60; i++) {
        if (mpfr_zero_p(fhi.v) || mpfr_equal_p(flo.v, fhi.v)) return hi;
        R x = hi - fhi * (hi - lo) / (fhi - flo), moved = abs(x - hi) / abs(x);
        lo = hi, flo = fhi, hi = x, fhi = f(x);
        if (mpfr_zero_p(moved.v) || mpfr_get_exp(moved.v) < -(long)BITS / 2) return x;
    }
    throw std::runtime_error("truth: a root did not settle");
}

struct Lcl { long code; R p, t, z; };
// Where the parcel's dew point, that of the vapour pressure w P/(ε + w), is its temperature. The vapour pressure is that of the dew point,
// or of the air's own temperature where the dew point is above it: then the parcel is saturated and its level is where it starts. The air
// must have vapour (a dew point over the pole of Bolton's formula) and a pressure above that of its vapour, or it has no mixing ratio.
// The caller says whether it is saturated, by its own numbers: next to 273.15 a difference of two temperatures is rounded.
inline Lcl lcl(const R &t0, const R &dew_given, bool saturated, const R &p0) {           // K, °C, Pa
    Precision whole(BITS + (t0.finite() && t0 > R(1) ? mpfr_get_exp(t0.v) : 0));              // T₀ less the drop, for a T₀ of any size
    R dew = saturated ? t0 - K().kelvin : dew_given;
    if (!(p0 > R(0)) || !p0.finite()) return {2, {}, {}, {}};
    if (dew <= -K().b) return {5, {}, {}, {}};
    R e0 = es(dew);
    if (e0 < R(SMALLEST)) return {-999, {}, {}, {}};
    if (e0 >= p0) return {2, {}, {}, {}};
    if (saturated) return {0, p0, t0, R(0)};
    R w = K().eps * e0 / (p0 - e0), kappa = K().r / K().cp;
    auto gap = [&](const R &drop) {                                                      // of the dew point over the temperature, after a drop
        R p = p0 * pow((t0 - drop) / t0, R(1) / kappa);
        R x = ln(w * p / (K().eps + w) / K().e0);
        return K().b * x / (K().a - x) - (t0 - drop - K().kelvin);
    };
    R all = t0 - K().kelvin + K().b;
    // From a hot start the level is next to the pole, for all that the drop shows of it: there its height over the pole is the unknown.
    R d = t0 > R(1000) ? all - root([&](const R &over) { return -gap(all - over); }, R(1e-9), dew + K().b)
                       : root(gap, t0 - K().kelvin - dew, all * R(1 - 1e-9));
    return {0, p0 * pow((t0 - d) / t0, R(1) / kappa), t0 - d, d * K().cp / K().g};
}

// dT/d(ln P), multiplied out so that it has no pole where P = e_s.
inline R slope(const R &t, const R &p) {
    R e = es(t - K().kelvin), dry = p - e;
    return (K().r * t * dry + K().lv * K().eps * e) / (K().cp * dry + K().lv * K().lv * K().eps * e / (K().rv * t * t));
}

// The temperature, and its integral over ln P.
struct Point { R t, area; };
// One long step h in ln P: the modified midpoint rule with 2, 4, … 2 columns parts, extrapolated to no step at all by Neville's scheme in h².
// `off` is how far the last two extrapolations are from each other, as a share of the temperature: never negative, and infinite where the step
// is too long to give a temperature at all.
inline Point long_step(const R &t, const R &p, const R &h, double &off, int columns = 12) {
    std::vector<std::vector<Point>> table(columns);
    R f0 = slope(t, p);
    for (int k = 0; k < columns; k++) {
        int n = 2 * (k + 1);
        R s = h / R(n), q = exp(s), here = p * q, two = R(2) * s;
        R a0 = t, a1 = t + s * f0, area0 = R(0), area1 = s * t;
        for (int i = 1; i < n; i++) {
            R a2 = a0 + two * slope(a1, here), area2 = area0 + two * a1;
            a0 = a1, a1 = a2, area0 = area1, area1 = area2;
            here *= q;
        }
        table[k].push_back({(a0 + a1 + s * slope(a1, here)) / R(2), (area0 + area1 + s * a1) / R(2)});
        for (int j = 1; j <= k; j++) {
            R ratio = R(n) / R(2 * (k - j + 1));
            R less = ratio * ratio - R(1);
            const Point &a = table[k][j - 1], &b = table[k - 1][j - 1];
            table[k].push_back({a.t + (a.t - b.t) / less, a.area + (a.area - b.area) / less});
        }
    }
    const auto &last = table[columns - 1];
    off = last[columns - 1].t > R(0) ? (abs(last[columns - 1].t - last[columns - 2].t) / last[columns - 1].t).d() : INFINITY;
    return last[columns - 1];
}

// How fast ln(e_s/P) grows with ln P along the pseudo-adiabat.
inline R share_slope(const R &t, const R &p) {
    R over = t - K().kelvin + K().b;
    return K().a * K().b / (over * over) * slope(t, p) - R(1);
}

// Whether e_s/P passes 1 inside a step of h that ends below it on both sides: at its greatest, where its slope along the way turns from
// positive to negative, found by bisection. Its greatest is flat, so 60 halvings place it to far more than the precision needs.
inline bool peaks(const R &t, const R &p, const R &h, const R &end, int columns) {
    R way(h.d() < 0 ? -1 : 1), q = es(t - K().kelvin) / p, r = es(end - K().kelvin) / (p * exp(h));
    if (t - K().kelvin <= -K().b || end - K().kelvin <= -K().b) return false;                  // no vapour at one end: it only grows, or falls
    if (!(way * share_slope(t, p) > R(0)) || !(way * share_slope(end, p * exp(h)) < R(0))) return false;
    if (q < R(1e-3) && r < R(1e-3) && std::fabs(h.d()) < 1) return false;                      // it cannot grow a thousandfold in such a step
    R lo(0), hi = h, x = h;
    double off;
    for (int i = 0; i < 60; i++) {
        x = (lo + hi) / R(2);
        R here = p * exp(x), at = long_step(t, p, x, off, columns).t;
        if (es(at - K().kelvin) >= here) return true;
        (way * share_slope(at, here) > R(0) ? lo : hi) = x;
    }
    return false;
}

// The pseudo-adiabat from t0 at p0 over `change` in ln P, each long step to `good` of the temperature. False where the air comes to its
// own saturation vapour pressure. A lifted index of 1e-24 K asks for the temperature to 1e-43 of itself. 400 bits are more than that needs, and
// hot air near its vapour pressure cancels some of them: where a step will not settle however short it is, there are twice as many.
inline bool moist(const R &t0, const R &p0, const R &change, Point &out, double good = 1e-50, int columns = 20) {
    Precision own(400);
    R t = t0, area(0), done(0), h = change.d() < 0 ? R(-0.125) : R(0.125);
    int halved = 0;
    if (es(t - K().kelvin) >= p0) return false;
    while (abs(done) < abs(change)) {
        if (abs(h) >= abs(change - done)) h = change - done;
        double off;
        Point next = long_step(t, p0 * exp(done), h, off, columns);
        if (!(off <= good)) {
            h = h / R(2);
            if (++halved % 60 == 0) BITS *= 2;
            if (halved == 300) throw std::runtime_error("truth: a pseudo-adiabat did not settle");
            continue;
        }
        halved = 0;
        if (peaks(t, p0 * exp(done), h, next.t, columns)) return false;
        done += h, t = next.t, area += next.area;
        if (es(t - K().kelvin) >= p0 * exp(done)) return false;
        if (off < good * 1e-4) h = h * R(1.5);
    }
    out = {t, area};
    return true;
}
}
