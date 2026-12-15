/// Magnus-Tetens coefficient `a` (Bolton 1980).
pub const MAGNUS_A: f64 = 17.67;
/// Magnus-Tetens coefficient `b` (Bolton 1980) in °C.
pub const MAGNUS_B: f64 = 243.5;
/// Reference saturation vapor pressure at 0°C (Pa).
pub const E_S0: f64 = 611.2;
/// Latent heat of vaporization of water at 0 °C (J/kg).
pub const LATENT_HEAT_0C: f64 = 2_501_000.0;
/// Specific gas constant for water vapor (J/(kg·K)).
pub const R_VAPOR: f64 = 461.5;
/// Ratio of the gas constants of dry air and water vapor, R_d / R_v.
pub const EPSILON: f64 = 0.622;

/// Saturation vapor pressure (Pa) from temperature using Magnus-Tetens formula.
///
/// e_s = 611.2 × exp(17.67 × T / (T + 243.5))
///
/// T in °C. Uses Bolton (1980) coefficients (within 0.1% of the
/// Wexler/Goff-Gratch values over −30 to 35 °C). The formula has a pole at
/// T = −243.5 °C; at and below it (far outside the atmosphere's range) this
/// returns 0 instead of a huge value.
#[must_use]
#[inline]
pub fn saturation_vapor_pressure(temp_celsius: f64) -> f64 {
    if temp_celsius <= -MAGNUS_B {
        return 0.0;
    }
    E_S0 * (MAGNUS_A * temp_celsius / (temp_celsius + MAGNUS_B)).exp()
}

/// Dew point temperature (°C) from air temperature (°C) and relative humidity (%).
///
/// Magnus-Tetens approximation (inverse). Uses Bolton (1980) coefficients,
/// consistent with [`saturation_vapor_pressure`].
///
/// Returns `None` if humidity is out of range (0, 100] or NaN.
#[must_use]
pub fn dew_point(temp_celsius: f64, humidity_percent: f64) -> Option<f64> {
    if !(humidity_percent > 0.0 && humidity_percent <= 100.0) {
        return None;
    }
    let gamma =
        MAGNUS_A * temp_celsius / (MAGNUS_B + temp_celsius) + (humidity_percent / 100.0).ln();
    Some(MAGNUS_B * gamma / (MAGNUS_A - gamma))
}

/// Mixing ratio: w = 0.622 × e / (P - e)
///
/// e = vapor pressure (Pa), P = total pressure (Pa).
#[must_use]
#[inline]
pub fn mixing_ratio(vapor_pressure: f64, total_pressure: f64) -> f64 {
    let denom = total_pressure - vapor_pressure;
    if denom <= 0.0 {
        return 0.0;
    }
    0.622 * vapor_pressure / denom
}

/// Relative humidity: RH = (e / e_s) × 100
#[must_use]
#[inline]
pub fn relative_humidity(actual_vp: f64, saturation_vp: f64) -> f64 {
    if saturation_vp <= 0.0 {
        return 0.0;
    }
    (actual_vp / saturation_vp * 100.0).clamp(0.0, 100.0)
}

/// Specific humidity: q = 0.622 × e / (P - 0.378 × e)
#[must_use]
#[inline]
pub fn specific_humidity(vapor_pressure: f64, total_pressure: f64) -> f64 {
    let denom = total_pressure - 0.378 * vapor_pressure;
    if denom <= 0.0 {
        return 0.0;
    }
    0.622 * vapor_pressure / denom
}

/// Heat index (°C) — the NWS algorithm (Rothfusz 1990 with Steadman's
/// simple formula and the NWS adjustments).
///
/// Evaluated in °F, the units every constant was fitted in:
///
/// 1. T ≤ 40 °F (4.4 °C): the heat index is the air temperature.
/// 2. Steadman's simple formula HI = 0.5 [T + 61 + 1.2 (T − 68) + 0.094 RH]
///    (already the average of T and Steadman's estimate); below 80 °F
///    (26.7 °C) that is the result.
/// 3. Otherwise the Rothfusz regression, minus
///    ((13 − RH)/4) √((17 − |T − 95|)/17) when RH < 13 % and 80 ≤ T ≤ 112 °F,
///    plus ((RH − 85)/10) ((87 − T)/5) when RH > 85 % and 80 ≤ T ≤ 87 °F.
///
/// Step 2 replaces a hard cut-off at 27 °C, which jumped 5.9 °C at
/// 100 % RH; step 3's low-humidity term used to be applied to °C values
/// (1.68 °C instead of 0.76 °C at 40 °C / 5 %).
///
/// Source: NOAA/NWS Weather Prediction Center, "The Heat Index Equation";
/// Rothfusz, NWS Technical Attachment SR 90-23 (1990).
#[must_use]
pub fn heat_index(temp_celsius: f64, humidity_percent: f64) -> f64 {
    let t = temp_celsius * 1.8 + 32.0; // °F
    let rh = humidity_percent;
    let to_celsius = |f: f64| (f - 32.0) / 1.8;
    if t <= 40.0 {
        return temp_celsius;
    }
    let simple = 0.5 * (t + 61.0 + (t - 68.0) * 1.2 + rh * 0.094);
    if simple < 80.0 {
        return to_celsius(simple);
    }
    let mut hi = -42.379 + 2.049_015_23 * t + 10.143_331_27 * rh
        - 0.224_755_41 * t * rh
        - 6.837_83e-3 * t * t
        - 5.481_717e-2 * rh * rh
        + 1.228_74e-3 * t * t * rh
        + 8.5282e-4 * t * rh * rh
        - 1.99e-6 * t * t * rh * rh;
    if rh < 13.0 && (80.0..=112.0).contains(&t) {
        hi -= ((13.0 - rh) / 4.0) * ((17.0 - (t - 95.0).abs()) / 17.0).sqrt();
    } else if rh > 85.0 && (80.0..=87.0).contains(&t) {
        hi += ((rh - 85.0) / 10.0) * ((87.0 - t) / 5.0);
    }
    to_celsius(hi)
}

/// Wet bulb temperature (°C) — Stull (2011) empirical formula.
///
/// Tw ≈ T × arctan(0.151977(RH + 8.313659)^0.5) + arctan(T + RH)
///     - arctan(RH - 1.676331) + 0.00391838 × RH^1.5 × arctan(0.023101 × RH) - 4.686035
///
/// Fitted at sea-level pressure for RH 5–99% and T −20 to 50 °C (mean
/// absolute error ≈ 0.3 °C); outside that range it is an extrapolation, and a
/// negative RH yields NaN.
#[must_use]
#[inline]
pub fn wet_bulb_temperature(temp_celsius: f64, humidity_percent: f64) -> f64 {
    let t = temp_celsius;
    let rh = humidity_percent;
    t * (0.151977 * (rh + 8.313659).sqrt()).atan() + (t + rh).atan() - (rh - 1.676331).atan()
        + 0.00391838 * rh.powf(1.5) * (0.023101 * rh).atan()
        - 4.686035
}

/// Thermodynamic (psychrometric) wet-bulb temperature (°C) at a given
/// pressure, solved with hisab's Newton-Raphson.
///
/// Solves the ASHRAE psychrometric energy balance for t* (ASHRAE
/// Fundamentals, ch. 1):
///
/// W = ((2501 − 2.326 t*) W_s(t*) − 1.006 (t − t*)) / (2501 + 1.86 t − 4.186 t*)
///
/// with W the actual and W_s(t*) the saturation mixing ratio (kg/kg, from
/// the Bolton e_s over liquid water) and temperatures in °C. Unlike Stull's
/// fit ([`wet_bulb_temperature`]) it depends on pressure, is exact at
/// 100 % RH, and holds outside Stull's fitted range: 30 °C / 50 % at sea level
/// gives 22.0 °C (Stull: 22.3 °C), 40 °C / 30 % gives 25.1 °C (Stull:
/// 25.9 °C), matching psychrometric charts. Below 0 °C the bulb is treated
/// as supercooled water.
///
/// # Errors
///
/// [`crate::BadalError::InvalidHumidity`] for RH outside (0, 100],
/// [`crate::BadalError::InvalidTemperature`] for a non-finite temperature or
/// one at or below absolute zero, [`crate::BadalError::InvalidPressure`] for a
/// pressure that is not positive, finite and above the saturation vapor
/// pressure, and [`crate::BadalError::ComputationError`] if Newton fails.
pub fn wet_bulb_temperature_psychrometric(
    temp_celsius: f64,
    humidity_percent: f64,
    pressure_pa: f64,
) -> crate::Result<f64> {
    if !(humidity_percent > 0.0 && humidity_percent <= 100.0) {
        return Err(crate::BadalError::InvalidHumidity(format!(
            "{humidity_percent}% is outside (0, 100]"
        )));
    }
    if !(temp_celsius > -273.15 && temp_celsius.is_finite()) {
        return Err(crate::BadalError::InvalidTemperature(format!(
            "{temp_celsius} °C is not a finite temperature above absolute zero"
        )));
    }
    let es_t = saturation_vapor_pressure(temp_celsius);
    if !(pressure_pa > es_t && pressure_pa.is_finite()) {
        return Err(crate::BadalError::InvalidPressure(format!(
            "{pressure_pa} Pa must be finite and above the saturation vapor pressure {es_t} Pa"
        )));
    }
    // ASHRAE uses ε = 0.621945
    const EPS: f64 = 0.621_945;
    let t = temp_celsius;
    let p = pressure_pa;
    let e = humidity_percent / 100.0 * es_t;
    let w = EPS * e / (p - e);
    let ws = |x: f64| {
        let s = saturation_vapor_pressure(x);
        EPS * s / (p - s)
    };
    let f = |x: f64| {
        (2501.0 - 2.326 * x) * ws(x) - 1.006 * (t - x) - w * (2501.0 + 1.86 * t - 4.186 * x)
    };
    let df = |x: f64| {
        let s = saturation_vapor_pressure(x);
        let dws = EPS * p * s * MAGNUS_A * MAGNUS_B
            / ((x + MAGNUS_B) * (x + MAGNUS_B) * (p - s) * (p - s));
        -2.326 * ws(x) + (2501.0 - 2.326 * x) * dws + 1.006 + 4.186 * w
    };
    // f is concave and decreasing: Newton from the dry bulb descends
    // monotonically onto the root (4–5 iterations).
    Ok(hisab::num::newton_raphson(f, df, t, 1e-12, 50)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saturation_vp_at_20c() {
        let es = saturation_vapor_pressure(20.0);
        assert!(
            (es - 2338.0).abs() < 50.0,
            "e_s at 20°C should be ~2338 Pa, got {es}"
        );
    }

    #[test]
    fn saturation_vp_at_0c() {
        let es = saturation_vapor_pressure(0.0);
        assert!(
            (es - 611.2).abs() < 10.0,
            "e_s at 0°C should be ~611 Pa, got {es}"
        );
    }

    #[test]
    fn saturation_vp_increases_with_temp() {
        assert!(saturation_vapor_pressure(30.0) > saturation_vapor_pressure(20.0));
    }

    #[test]
    fn mixing_ratio_basic() {
        let w = mixing_ratio(1000.0, 101_325.0);
        assert!(w > 0.0 && w < 0.05);
    }

    #[test]
    fn relative_humidity_100_percent() {
        let rh = relative_humidity(2338.0, 2338.0);
        assert!((rh - 100.0).abs() < 0.01);
    }

    #[test]
    fn relative_humidity_50_percent() {
        let rh = relative_humidity(1169.0, 2338.0);
        assert!((rh - 50.0).abs() < 0.5);
    }

    #[test]
    fn heat_index_cool_uses_steadman_simple_formula() {
        // 68 °F / 50 %: 0.5 (68 + 61 + 0 + 4.7) = 66.85 °F = 19.36 °C
        let hi = heat_index(20.0, 50.0);
        assert!((hi - 19.361).abs() < 1e-3, "got {hi}");
        // At or below 40 °F the heat index is the air temperature
        assert_eq!(heat_index(0.0, 80.0), 0.0);
    }

    /// NWS heat index chart values (°F): (T °F, RH %, HI °F).
    const NWS_CHART: [(f64, f64, f64); 6] = [
        (90.0, 40.0, 91.0),
        (90.0, 70.0, 106.0),
        (100.0, 40.0, 109.0),
        (96.0, 65.0, 121.0),
        (86.0, 90.0, 105.0),
        (104.0, 55.0, 137.0),
    ];

    #[test]
    fn heat_index_matches_nws_chart() {
        for (t_f, rh, hi_f) in NWS_CHART {
            let hi = heat_index((t_f - 32.0) / 1.8, rh) * 1.8 + 32.0;
            assert!(
                (hi - hi_f).abs() < 1.0,
                "{t_f} °F / {rh} %: {hi:.1} °F, chart {hi_f}"
            );
        }
    }

    #[test]
    fn heat_index_low_humidity_adjustment_in_fahrenheit() {
        // 40 °C (104 °F) / 5 %: adjustment = 2 √(8/17) °F = 1.372 °F = 0.762 °C
        let t_f: f64 = 104.0;
        let rh: f64 = 5.0;
        let rothfusz = -42.379 + 2.04901523 * t_f + 10.14333127 * rh
            - 0.22475541 * t_f * rh
            - 6.83783e-3 * t_f * t_f
            - 5.481717e-2 * rh * rh
            + 1.22874e-3 * t_f * t_f * rh
            + 8.5282e-4 * t_f * rh * rh
            - 1.99e-6 * t_f * t_f * rh * rh;
        let expected = (rothfusz - 2.0 * (8.0_f64 / 17.0).sqrt() - 32.0) / 1.8;
        assert!((heat_index(40.0, 5.0) - expected).abs() < 1e-9);
    }

    #[test]
    fn heat_index_continuous_at_old_cutoff() {
        // The old 27 °C cut-off jumped from 26.99 to 32.9 at 100 % RH
        let below = heat_index(26.99, 100.0);
        let above = heat_index(27.0, 100.0);
        assert!((above - below).abs() < 0.1, "{below} → {above}");
    }

    #[test]
    fn heat_index_hot_humid() {
        let hi = heat_index(35.0, 80.0);
        assert!(
            hi > 35.0,
            "heat index should exceed actual temp in hot/humid, got {hi}"
        );
    }

    #[test]
    fn wet_bulb_below_dry_bulb() {
        let wb = wet_bulb_temperature(30.0, 50.0);
        assert!(
            wb < 30.0,
            "wet bulb should be below dry bulb at <100% RH, got {wb}"
        );
    }

    #[test]
    fn wet_bulb_extreme_hot() {
        let wb = wet_bulb_temperature(45.0, 90.0);
        assert!(
            wb > 30.0 && wb < 50.0,
            "wet bulb at 45°C/90% should be reasonable, got {wb}"
        );
    }

    #[test]
    fn wet_bulb_freezing() {
        let wb = wet_bulb_temperature(0.0, 50.0);
        assert!(
            wb < 0.0,
            "wet bulb at 0°C/50% should be below freezing, got {wb}"
        );
    }

    #[test]
    fn specific_humidity_positive() {
        let q = specific_humidity(1000.0, 101_325.0);
        assert!(q > 0.0);
    }

    #[test]
    fn dew_point_reasonable() {
        // At 20°C, 50% RH, dew point should be ~9°C
        let dp = dew_point(20.0, 50.0).unwrap();
        assert!(
            dp > 5.0 && dp < 15.0,
            "dew point at 20°C/50% should be ~9°C, got {dp}"
        );
    }

    #[test]
    fn dew_point_100_percent_equals_temp() {
        let dp = dew_point(20.0, 100.0).unwrap();
        assert!(
            (dp - 20.0).abs() < 0.5,
            "dew point at 100% RH should equal air temp"
        );
    }

    #[test]
    fn dew_point_zero_humidity_returns_none() {
        assert!(dew_point(20.0, 0.0).is_none());
    }

    #[test]
    fn dew_point_negative_humidity_returns_none() {
        assert!(dew_point(20.0, -10.0).is_none());
    }

    #[test]
    fn dew_point_over_100_returns_none() {
        assert!(dew_point(20.0, 101.0).is_none());
    }

    #[test]
    fn dew_point_nan_humidity_returns_none() {
        assert!(dew_point(20.0, f64::NAN).is_none());
    }

    #[test]
    fn dew_point_reference_value() {
        // Bolton inverse at 20 °C / 50 %: 9.27 °C
        let dp = dew_point(20.0, 50.0).unwrap();
        assert!((dp - 9.27).abs() < 0.01, "got {dp}");
        // Inverse consistency: e_s(Td) = RH × e_s(T)
        let ratio = saturation_vapor_pressure(dp) / saturation_vapor_pressure(20.0);
        assert!((ratio - 0.5).abs() < 1e-12, "got {ratio}");
    }

    #[test]
    fn saturation_vp_reference_values() {
        // Bolton (1980): 611.2 Pa at 0 °C, 2336.9 Pa at 20 °C, 4245.6 Pa at 30 °C;
        // within 0.1% of Wexler (2338.8 Pa, 4245.5 Pa)
        assert!((saturation_vapor_pressure(0.0) - 611.2).abs() < 1e-9);
        assert!((saturation_vapor_pressure(20.0) - 2_336.9).abs() < 0.1);
        assert!((saturation_vapor_pressure(30.0) - 4_245.6).abs() < 0.1);
        assert!((saturation_vapor_pressure(20.0) / 2_338.8 - 1.0).abs() < 1e-3);
    }

    #[test]
    fn saturation_vp_below_pole_is_zero() {
        assert_eq!(saturation_vapor_pressure(-243.5), 0.0);
        assert_eq!(saturation_vapor_pressure(-260.0), 0.0);
        // Monotone approaching the pole from above
        assert!(saturation_vapor_pressure(-200.0) < 1e-6);
    }

    #[test]
    fn psychrometric_wet_bulb_chart_values() {
        // Sea-level psychrometric chart: 30 °C / 50 % → 22.0 °C, 20 °C / 50 % → 13.8 °C
        let a = wet_bulb_temperature_psychrometric(30.0, 50.0, 101_325.0).unwrap();
        assert!((a - 22.0).abs() < 0.05, "got {a}");
        let b = wet_bulb_temperature_psychrometric(20.0, 50.0, 101_325.0).unwrap();
        assert!((b - 13.8).abs() < 0.05, "got {b}");
        // Agrees with Stull inside his fitted range
        assert!((b - wet_bulb_temperature(20.0, 50.0)).abs() < 0.1);
    }

    #[test]
    fn psychrometric_wet_bulb_inverts_ashrae_relation() {
        // W from ASHRAE eq. at the solved t* equals the actual mixing ratio
        let (t, rh, p) = (35.0, 20.0, 95_000.0);
        let tw = wet_bulb_temperature_psychrometric(t, rh, p).unwrap();
        let eps = 0.621_945;
        let ws = {
            let s = saturation_vapor_pressure(tw);
            eps * s / (p - s)
        };
        let w_ashrae =
            ((2501.0 - 2.326 * tw) * ws - 1.006 * (t - tw)) / (2501.0 + 1.86 * t - 4.186 * tw);
        let e = rh / 100.0 * saturation_vapor_pressure(t);
        let w = eps * e / (p - e);
        assert!((w_ashrae - w).abs() < 1e-12, "{w_ashrae} vs {w}");
    }

    #[test]
    fn psychrometric_wet_bulb_properties() {
        // Saturated: Tw = T; drier and lower pressure → lower Tw
        let sat = wet_bulb_temperature_psychrometric(25.0, 100.0, 101_325.0).unwrap();
        assert!((sat - 25.0).abs() < 1e-9);
        let sea = wet_bulb_temperature_psychrometric(20.0, 50.0, 101_325.0).unwrap();
        let high = wet_bulb_temperature_psychrometric(20.0, 50.0, 70_000.0).unwrap();
        assert!(high < sea, "{high} vs {sea}");
        // Bounded by dew point and dry bulb
        let td = dew_point(20.0, 50.0).unwrap();
        assert!(sea > td && sea < 20.0);
        assert!(wet_bulb_temperature_psychrometric(20.0, 0.0, 1e5).is_err());
        assert!(wet_bulb_temperature_psychrometric(f64::NAN, 50.0, 1e5).is_err());
        assert!(wet_bulb_temperature_psychrometric(20.0, 50.0, 100.0).is_err());
    }

    #[test]
    fn wet_bulb_stull_reference_value() {
        // Stull (2011): T = 20 °C, RH = 50 % → Tw = 13.7 °C
        let wb = wet_bulb_temperature(20.0, 50.0);
        assert!((wb - 13.7).abs() < 0.05, "got {wb}");
    }
}
