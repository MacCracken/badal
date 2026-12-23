use crate::atmosphere::{self, G, LAPSE_RATE, R_AIR};
use hisab::DVec2;

/// Barometric pressure at altitude given sea-level pressure (isothermal approximation).
///
/// Uses the exponential barometric formula assuming constant temperature through the layer.
/// For ISA-accurate pressure, use [`crate::atmosphere::standard_pressure`] instead.
#[must_use]
#[inline]
pub fn barometric_pressure(altitude_m: f64, sea_level_pressure: f64, temperature_k: f64) -> f64 {
    if temperature_k <= 0.0 {
        return 0.0;
    }
    sea_level_pressure * (-G * altitude_m / (R_AIR * temperature_k)).exp()
}

/// Pressure gradient force per unit mass (m/s²).
///
/// F/m = -(1/ρ) × (dP/dx)
#[must_use]
#[inline]
pub fn pressure_gradient_force(dp_dx: f64, density: f64) -> f64 {
    if density.abs() < f64::EPSILON {
        return 0.0;
    }
    -dp_dx / density
}

/// Geostrophic wind speed (balance of Coriolis + pressure gradient).
///
/// V_g = (1/(ρf)) × |dP/dx|
#[must_use]
#[inline]
pub fn geostrophic_wind_speed(dp_dx: f64, density: f64, coriolis: f64) -> f64 {
    let denom = density * coriolis.abs();
    if denom < f64::EPSILON {
        return 0.0;
    }
    dp_dx.abs() / denom
}

/// Geostrophic wind vector (m/s; x east, y north) from the horizontal
/// pressure gradient (Pa/m).
///
/// V_g = (1 / (ρ f)) k̂ × ∇P, i.e. u_g = −(1/ρf) ∂P/∂y, v_g = (1/ρf) ∂P/∂x:
/// parallel to the isobars with low pressure on the left in the Northern
/// Hemisphere (Buys Ballot). Its magnitude is [`geostrophic_wind_speed`].
/// Returns zero when ρ·|f| is negligible (equator, vacuum).
#[must_use]
#[inline]
pub fn geostrophic_wind(pressure_gradient_pa_per_m: DVec2, density: f64, coriolis: f64) -> DVec2 {
    let denom = density * coriolis;
    if denom.abs() < f64::EPSILON || density <= 0.0 {
        return DVec2::ZERO;
    }
    pressure_gradient_pa_per_m.perp() / denom
}

/// Reduce station pressure to mean sea level (Pa).
///
/// P_sl = P_station × exp(g × h / (R × T_mv)),  T_mv = T + 0.0065 × h / 2
///
/// The hypsometric equation over a fictitious air column whose mean
/// temperature T_mv is the station temperature plus half the standard lapse
/// over the station height — WMO-No. 8 (2018) §3.7.2, without its humidity
/// term. (Before 1.1.1 the column was isothermal at the station temperature,
/// 3.1 hPa high for a 1500 m station at 10 °C.)
///
/// - `station_pressure`: station pressure (Pa)
/// - `altitude_m`: station height above mean sea level (m)
/// - `temperature_k`: station air temperature (K)
///
/// Returns the station pressure unchanged if the mean column temperature is
/// not positive.
#[must_use]
pub fn sea_level_correction(station_pressure: f64, altitude_m: f64, temperature_k: f64) -> f64 {
    let t_mean = temperature_k + LAPSE_RATE * altitude_m * 0.5;
    if t_mean <= 0.0 {
        return station_pressure;
    }
    station_pressure * (G * altitude_m / (R_AIR * t_mean)).exp()
}

/// Altimeter setting QNH (Pa) from station pressure and field elevation.
///
/// QNH is defined through the ICAO standard atmosphere, not the actual one:
/// the station pressure's pressure altitude, minus the field elevation, is
/// converted back to an ISA pressure. Closed form (troposphere):
///
/// QNH = (P^n + P₀^n × L × h / T₀)^(1/n),  n = L R / g = 0.190263
///
/// so an altimeter set to QNH reads the field elevation on the ground
/// (WMO-No. 8 Part II ch. 2; the NWS altimeter-setting formula).
///
/// `_temperature_k` is ignored: QNH does not depend on the actual
/// temperature. (Before 1.1.1 this was an isothermal reduction at that
/// temperature: +8.8 hPa at 250 K and −4.6 hPa at 310 K for 950 hPa at
/// 500 m, where QNH is 1008.41 hPa.)
#[must_use]
pub fn altimeter_setting(
    station_pressure: f64,
    field_elevation_m: f64,
    _temperature_k: f64,
) -> f64 {
    atmosphere::standard_pressure(
        atmosphere::pressure_altitude(station_pressure) - field_elevation_m,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atmosphere::SEA_LEVEL_PRESSURE;

    #[test]
    fn barometric_at_sea_level() {
        let p = barometric_pressure(0.0, SEA_LEVEL_PRESSURE, 288.15);
        assert!((p - SEA_LEVEL_PRESSURE).abs() < 1.0);
    }

    #[test]
    fn barometric_decreases_with_altitude() {
        let p0 = barometric_pressure(0.0, SEA_LEVEL_PRESSURE, 288.15);
        let p5k = barometric_pressure(5000.0, SEA_LEVEL_PRESSURE, 255.0);
        assert!(p5k < p0);
    }

    #[test]
    fn pressure_gradient_force_basic() {
        // 1 Pa/m gradient, 1.225 kg/m³ → ~0.82 m/s²
        let f = pressure_gradient_force(1.0, 1.225);
        assert!((f - (-0.816)).abs() < 0.01);
    }

    #[test]
    fn geostrophic_wind_basic() {
        // Typical mid-latitude: dP/dx ~ 0.01 Pa/m, ρ=1.225, f=1e-4
        let v = geostrophic_wind_speed(0.01, 1.225, 1e-4);
        assert!(
            v > 50.0 && v < 120.0,
            "geostrophic wind should be reasonable, got {v}"
        );
    }

    #[test]
    fn sea_level_correction_increases_pressure() {
        let p_station = 95_000.0; // station at altitude
        let p_sl = sea_level_correction(p_station, 500.0, 280.0);
        assert!(
            p_sl > p_station,
            "sea level pressure should be higher than station at altitude"
        );
    }

    #[test]
    fn zero_altitude_no_correction() {
        let p = sea_level_correction(101_325.0, 0.0, 288.15);
        assert!((p - 101_325.0).abs() < 1.0);
    }

    #[test]
    fn geostrophic_wind_vector_buys_ballot() {
        // Low pressure to the north (∂P/∂y < 0), NH → westerly
        let f = 1e-4;
        let v = geostrophic_wind(DVec2::new(0.0, -0.01), 1.225, f);
        assert!(v.x > 0.0 && v.y.abs() < 1e-15, "got {v}");
        assert!((v.length() - geostrophic_wind_speed(0.01, 1.225, f)).abs() < 1e-12);
        // Low pressure to the east (∂P/∂x < 0), NH → northerly (v < 0)
        let v2 = geostrophic_wind(DVec2::new(-0.01, 0.0), 1.225, f);
        assert!(v2.y < 0.0 && v2.x.abs() < 1e-15);
        // Wind is perpendicular to the gradient
        let g = DVec2::new(0.003, -0.007);
        assert!(geostrophic_wind(g, 1.0, f).dot(g).abs() < 1e-9);
        assert_eq!(geostrophic_wind(g, 1.0, 0.0), DVec2::ZERO);
    }

    #[test]
    fn geostrophic_wind_zero_coriolis() {
        assert_eq!(geostrophic_wind_speed(0.01, 1.225, 0.0), 0.0);
    }

    #[test]
    fn altimeter_setting_at_elevation() {
        // Station at 500m should give QNH > station pressure
        let qnh = altimeter_setting(95_000.0, 500.0, 280.0);
        assert!(
            qnh > 95_000.0,
            "altimeter setting should exceed station pressure at elevation"
        );
    }

    #[test]
    fn altimeter_setting_at_sea_level() {
        let qnh = altimeter_setting(101_325.0, 0.0, 288.15);
        assert!((qnh - 101_325.0).abs() < 1.0);
    }

    #[test]
    fn altimeter_setting_icao_closed_form() {
        // QNH = (P^n + P0^n L h / T0)^(1/n): 950 hPa at 500 m → 1008.41 hPa
        let n = LAPSE_RATE * R_AIR / G;
        let (p, h) = (95_000.0_f64, 500.0);
        let closed =
            (p.powf(n) + SEA_LEVEL_PRESSURE.powf(n) * LAPSE_RATE * h / 288.15).powf(1.0 / n);
        let qnh = altimeter_setting(p, h, 280.0);
        assert!((qnh - closed).abs() < 1e-6, "{qnh} vs {closed}");
        assert!((qnh - 100_841.4).abs() < 0.1, "got {qnh}");
        // The NWS formula (n = 0.190284, T0 = 288 K) agrees within 0.03 hPa
        let nn = 0.190284_f64;
        let nws = (950.0_f64.powf(nn) + 1013.25_f64.powf(nn) * 0.0065 / 288.0 * h).powf(1.0 / nn);
        assert!((qnh / 100.0 - nws).abs() < 0.03);
    }

    #[test]
    fn altimeter_setting_ignores_temperature() {
        let cold = altimeter_setting(95_000.0, 500.0, 250.0);
        let hot = altimeter_setting(95_000.0, 500.0, 310.0);
        assert_eq!(cold, hot);
    }

    #[test]
    fn altimeter_reads_field_elevation() {
        // Altimeter: indicated altitude = PA(P) − PA(QNH) = field elevation
        let (p, h) = (88_000.0, 1_234.0);
        let qnh = altimeter_setting(p, h, 0.0);
        let indicated = atmosphere::pressure_altitude(p) - atmosphere::pressure_altitude(qnh);
        assert!((indicated - h).abs() < 1e-6, "got {indicated}");
    }

    #[test]
    fn sea_level_correction_mean_column_temperature() {
        // 850 hPa at 1500 m, 10 °C: T_mv = 288.025 K → 1015.52 hPa
        // (the isothermal column gave 1018.63 hPa)
        let p = sea_level_correction(85_000.0, 1_500.0, 283.15);
        assert!((p - 101_551.8).abs() < 0.1, "got {p}");
        let expected = 85_000.0 * (G * 1_500.0 / (R_AIR * (283.15 + 0.0065 * 750.0))).exp();
        assert!((p - expected).abs() < 1e-9);
    }
}
