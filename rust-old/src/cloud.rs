use crate::atmosphere::{CP_AIR, G, R_AIR};
use crate::error::{BadalError, Result};
use crate::moisture::{E_S0, EPSILON, MAGNUS_A, MAGNUS_B, saturation_vapor_pressure};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Cloud classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum CloudType {
    Cumulus,
    Stratus,
    Cirrus,
    Cumulonimbus,
    Stratocumulus,
    Altostratus,
    Altocumulus,
    Nimbostratus,
    Cirrostratus,
    Cirrocumulus,
}

impl fmt::Display for CloudType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cumulus => write!(f, "Cumulus"),
            Self::Stratus => write!(f, "Stratus"),
            Self::Cirrus => write!(f, "Cirrus"),
            Self::Cumulonimbus => write!(f, "Cumulonimbus"),
            Self::Stratocumulus => write!(f, "Stratocumulus"),
            Self::Altostratus => write!(f, "Altostratus"),
            Self::Altocumulus => write!(f, "Altocumulus"),
            Self::Nimbostratus => write!(f, "Nimbostratus"),
            Self::Cirrostratus => write!(f, "Cirrostratus"),
            Self::Cirrocumulus => write!(f, "Cirrocumulus"),
        }
    }
}

impl CloudType {
    /// Typical base altitude range in meters.
    #[must_use]
    pub fn typical_base_range(&self) -> (f64, f64) {
        match self {
            Self::Cumulus => (500.0, 2000.0),
            Self::Stratus => (0.0, 2000.0),
            Self::Cirrus => (6000.0, 12000.0),
            Self::Cumulonimbus => (500.0, 2000.0),
            Self::Stratocumulus => (500.0, 2000.0),
            Self::Altostratus => (2000.0, 6000.0),
            Self::Altocumulus => (2000.0, 6000.0),
            Self::Nimbostratus => (500.0, 3000.0),
            Self::Cirrostratus => (6000.0, 12000.0),
            Self::Cirrocumulus => (6000.0, 12000.0),
        }
    }

    /// Does this cloud type commonly produce precipitation?
    ///
    /// Cumulonimbus and Nimbostratus are the primary precipitation producers.
    /// Stratus can produce drizzle and light rain.
    #[must_use]
    pub fn produces_precipitation(&self) -> bool {
        matches!(
            self,
            Self::Cumulonimbus | Self::Nimbostratus | Self::Stratus
        )
    }
}

/// Estimate cloud base altitude from surface temperature and dew point.
///
/// Approximation: base ≈ (T - T_d) / 8 × 1000 meters
/// (125m per °C of temperature-dew point spread)
#[must_use]
#[inline]
pub fn cloud_base_altitude(surface_temp_celsius: f64, dew_point_celsius: f64) -> f64 {
    let spread = surface_temp_celsius - dew_point_celsius;
    if spread < 0.0 {
        return 0.0;
    }
    spread / 8.0 * 1000.0
}

/// Lifting condensation level — altitude where air parcel reaches saturation.
///
/// LCL ≈ 125 × (T - T_d) meters (Espy's rule, same as the cloud base
/// approximation). [`lifting_condensation_level_exact`] solves for it.
#[must_use]
#[inline]
pub fn lifting_condensation_level(temp_celsius: f64, dew_point_celsius: f64) -> f64 {
    cloud_base_altitude(temp_celsius, dew_point_celsius)
}

/// Lifting condensation level of a parcel lifted dry-adiabatically.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Lcl {
    /// Pressure at the LCL (Pa).
    pub pressure_pa: f64,
    /// Parcel temperature at the LCL (K).
    pub temperature_k: f64,
    /// Height of the LCL above the parcel's starting level (m).
    pub height_m: f64,
}

/// Dew point (°C) of a vapor pressure (Pa) — the inverse of the Bolton
/// saturation vapor pressure.
#[inline]
fn dew_point_of_vapor_pressure(vapor_pressure_pa: f64) -> f64 {
    let x = (vapor_pressure_pa / E_S0).ln();
    MAGNUS_B * x / (MAGNUS_A - x)
}

/// Exact lifting condensation level, solved with hisab's bisection.
///
/// The parcel rises dry-adiabatically, conserving its potential temperature
/// (T = T₀ (P/P₀)^(R/cₚ)) and its mixing ratio w; the LCL is the pressure
/// where its dew point, from the vapor pressure e = w P / (ε + w), reaches its
/// temperature. The height is the dry-adiabatic ascent (T₀ − T_LCL) cₚ / g.
///
/// Agrees with Bolton's (1980) T_LCL formula within 0.03 K and with MetPy's
/// `lcl` (1000 hPa, 30 °C / 20 °C → 864.8 hPa, 17.68 °C). Espy's
/// 125 m/°C rule ([`lifting_condensation_level`]) is within ~2% of the
/// height for typical surface conditions.
///
/// A dew point at or above the temperature puts the LCL at the start level.
///
/// # Errors
///
/// [`BadalError::InvalidTemperature`] for non-finite temperatures or a
/// temperature at or below absolute zero, [`BadalError::InvalidPressure`] for
/// a non-positive or non-finite pressure (or one below the vapor pressure),
/// and [`BadalError::ComputationError`] if the root is not bracketed.
pub fn lifting_condensation_level_exact(
    temp_celsius: f64,
    dew_point_celsius: f64,
    pressure_pa: f64,
) -> Result<Lcl> {
    if !(temp_celsius > -273.15 && temp_celsius.is_finite() && dew_point_celsius.is_finite()) {
        return Err(BadalError::InvalidTemperature(format!(
            "LCL needs finite temperatures above absolute zero, got {temp_celsius} °C / \
             {dew_point_celsius} °C"
        )));
    }
    if !(pressure_pa > 0.0 && pressure_pa.is_finite()) {
        return Err(BadalError::InvalidPressure(format!(
            "{pressure_pa} Pa is not a positive, finite pressure"
        )));
    }
    let t0 = temp_celsius + 273.15;
    if dew_point_celsius >= temp_celsius {
        return Ok(Lcl {
            pressure_pa,
            temperature_k: t0,
            height_m: 0.0,
        });
    }
    let e0 = saturation_vapor_pressure(dew_point_celsius);
    if e0 >= pressure_pa {
        return Err(BadalError::InvalidPressure(format!(
            "{pressure_pa} Pa is below the vapor pressure {e0} Pa"
        )));
    }
    let w = EPSILON * e0 / (pressure_pa - e0);
    let kappa = R_AIR / CP_AIR;
    let spread = |p: f64| {
        let t = t0 * (p / pressure_pa).powf(kappa);
        let e = w * p / (EPSILON + w);
        t - (dew_point_of_vapor_pressure(e) + 273.15)
    };
    let p_lcl = hisab::num::bisection(spread, 0.01 * pressure_pa, pressure_pa, 1e-9, 200)?;
    let t_lcl = t0 * (p_lcl / pressure_pa).powf(kappa);
    Ok(Lcl {
        pressure_pa: p_lcl,
        temperature_k: t_lcl,
        height_m: (t0 - t_lcl) * CP_AIR / G,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_lcl_matches_metpy() {
        // MetPy test_lcl: 1000 hPa, 30 °C / 20 °C → 864.806 hPa, 17.676 °C
        // (badal's R, cₚ, ε move the pressure by 0.05 hPa)
        let lcl = lifting_condensation_level_exact(30.0, 20.0, 100_000.0).unwrap();
        assert!(
            (lcl.pressure_pa - 86_480.6).abs() < 10.0,
            "got {}",
            lcl.pressure_pa
        );
        assert!((lcl.temperature_k - 273.15 - 17.676).abs() < 0.01);
    }

    #[test]
    fn exact_lcl_matches_bolton_temperature() {
        // Bolton (1980) eq. 15: T_L = 1/(1/(T_d − 56) + ln(T/T_d)/800) + 56 (±0.1 K)
        for (t, td, p) in [
            (25.0, 15.0, 100_000.0),
            (30.0, 10.0, 100_000.0),
            (10.0, 5.0, 85_000.0),
            (35.0, 25.0, 101_325.0),
        ] {
            let lcl = lifting_condensation_level_exact(t, td, p).unwrap();
            let (tk, tdk) = (t + 273.15, td + 273.15);
            let bolton = 1.0 / (1.0 / (tdk - 56.0) + (tk / tdk).ln() / 800.0) + 56.0;
            assert!(
                (lcl.temperature_k - bolton).abs() < 0.05,
                "{t}/{td}: {lcl:?} vs {bolton}"
            );
            // Espy's 125 m/°C rule within 3%
            let espy = lifting_condensation_level(t, td);
            assert!(
                (lcl.height_m / espy - 1.0).abs() < 0.03,
                "{lcl:?} vs {espy}"
            );
        }
    }

    #[test]
    fn exact_lcl_conserves_mixing_ratio() {
        // At the LCL the parcel's saturation mixing ratio equals its own
        let (t, td, p) = (28.0, 12.0, 98_000.0);
        let lcl = lifting_condensation_level_exact(t, td, p).unwrap();
        let w0 = crate::moisture::mixing_ratio(saturation_vapor_pressure(td), p);
        let ws = crate::moisture::mixing_ratio(
            saturation_vapor_pressure(lcl.temperature_k - 273.15),
            lcl.pressure_pa,
        );
        assert!((ws / w0 - 1.0).abs() < 1e-9, "{ws} vs {w0}");
    }

    #[test]
    fn exact_lcl_saturated_and_invalid() {
        let lcl = lifting_condensation_level_exact(20.0, 20.0, 100_000.0).unwrap();
        assert_eq!(lcl.height_m, 0.0);
        assert_eq!(lcl.pressure_pa, 100_000.0);
        assert!(lifting_condensation_level_exact(f64::NAN, 10.0, 1e5).is_err());
        assert!(lifting_condensation_level_exact(20.0, 10.0, 0.0).is_err());
        assert!(lifting_condensation_level_exact(-300.0, -310.0, 1e5).is_err());
    }

    #[test]
    fn cloud_base_typical() {
        // T=25°C, Td=15°C → spread=10 → base ≈ 1250m
        let base = cloud_base_altitude(25.0, 15.0);
        assert!(
            (base - 1250.0).abs() < 10.0,
            "cloud base should be ~1250m, got {base}"
        );
    }

    #[test]
    fn cloud_base_saturated() {
        // T = Td → base at surface
        let base = cloud_base_altitude(20.0, 20.0);
        assert!(base.abs() < 0.01, "saturated air → cloud at surface");
    }

    #[test]
    fn cumulonimbus_precipitates() {
        assert!(CloudType::Cumulonimbus.produces_precipitation());
    }

    #[test]
    fn stratus_precipitates() {
        assert!(CloudType::Stratus.produces_precipitation());
    }

    #[test]
    fn cirrus_no_precipitation() {
        assert!(!CloudType::Cirrus.produces_precipitation());
    }

    #[test]
    fn cloud_type_base_ranges() {
        let (lo, hi) = CloudType::Cirrus.typical_base_range();
        assert!(lo >= 6000.0 && hi <= 12000.0);
    }

    #[test]
    fn lcl_equals_cloud_base() {
        let cb = cloud_base_altitude(25.0, 15.0);
        let lcl = lifting_condensation_level(25.0, 15.0);
        assert!((cb - lcl).abs() < f64::EPSILON);
    }

    #[test]
    fn negative_spread_zero_base() {
        assert_eq!(cloud_base_altitude(10.0, 15.0), 0.0);
    }

    #[test]
    fn cloud_type_display() {
        assert_eq!(CloudType::Cumulonimbus.to_string(), "Cumulonimbus");
        assert_eq!(CloudType::Cirrus.to_string(), "Cirrus");
    }

    #[test]
    fn cloud_type_serde_roundtrip() {
        let ct = CloudType::Stratocumulus;
        let json = serde_json::to_string(&ct).unwrap();
        let ct2: CloudType = serde_json::from_str(&json).unwrap();
        assert_eq!(ct, ct2);
    }
}
