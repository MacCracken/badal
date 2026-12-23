//! Cross-crate bridges — convert primitive values from other AGNOS science crates
//! into badal atmospheric parameters and vice versa.
//!
//! Always available — takes primitive values (f64), no science crate deps.
//!
//! # Architecture
//!
//! ```text
//! pavan     (aerodynamics) ──┐
//! goonj     (acoustics)      ┤
//! garjan    (sound synth)    ┼──> bridge ──> badal atmospheric parameters
//! prakash   (optics)         ┤
//! vanaspati (botany)        ┘
//! ```

use crate::atmosphere;

// ── Pavan bridges (aerodynamics) ───────────────────────────────────────────

/// Convert altitude (m) to ISA air density (kg/m³), temperature (K),
/// and pressure (Pa).
///
/// Returns `(density, temperature, pressure)`.
#[must_use]
pub fn altitude_to_isa(altitude_m: f64) -> (f64, f64, f64) {
    let t = atmosphere::standard_temperature(altitude_m);
    let p = atmosphere::standard_pressure(altitude_m);
    let rho = atmosphere::air_density(p, t);
    (rho, t, p)
}

/// Convert altitude (m) to ISA dynamic viscosity (Pa·s) using
/// Sutherland's law.
///
/// μ = μ_ref × (T/T_ref)^(3/2) × (T_ref + S) / (T + S)
#[must_use]
#[inline]
pub fn altitude_to_viscosity(altitude_m: f64) -> f64 {
    let t = atmosphere::standard_temperature(altitude_m);
    // Sutherland's law for air
    let mu_ref = 1.716e-5; // Pa·s at T_ref
    let t_ref = 273.15; // K
    let s = 110.4; // K (Sutherland constant)
    mu_ref * (t / t_ref).powf(1.5) * (t_ref + s) / (t + s)
}

/// Convert wind profile parameters to a wind speed at target height (m/s).
///
/// Uses logarithmic wind profile: V(z) = V_ref × ln(z/z0) / ln(z_ref/z0).
/// `speed_ref_ms`: reference wind speed.
/// `z_ref_m`: reference measurement height.
/// `z_target_m`: target height.
/// `z0_m`: surface roughness length (grass ≈ 0.03, forest ≈ 1.0).
#[must_use]
#[inline]
pub fn wind_at_height(speed_ref_ms: f64, z_ref_m: f64, z_target_m: f64, z0_m: f64) -> f64 {
    crate::wind::log_wind_profile(speed_ref_ms, z_ref_m, z_target_m, z0_m)
}

// ── Goonj bridges (acoustics) ──────────────────────────────────────────────

/// Convert atmospheric temperature (°C) and humidity (%) to speed of sound (m/s).
///
/// c = 331.3 + 0.606×T + 0.0124×H (simplified humidity correction).
#[must_use]
#[inline]
pub fn atmosphere_to_speed_of_sound(temperature_celsius: f64, humidity_percent: f64) -> f64 {
    331.3 + 0.606 * temperature_celsius + 0.0124 * humidity_percent.clamp(0.0, 100.0)
}

/// Convert atmospheric state to the pure-tone atmospheric absorption
/// coefficient of sound (dB/km) at standard sea-level pressure.
///
/// ISO 9613-1:1993 closed form — classical/rotational absorption plus the
/// oxygen and nitrogen vibrational relaxations:
///
/// α = 8.686 f² [1.84×10⁻¹¹ (p_a/p_r)⁻¹ (T/T₀)^½
///     + (T/T₀)^(−5/2) (0.01275 e^(−2239.1/T) / (f_rO + f²/f_rO)
///                     + 0.1068 e^(−3352.0/T) / (f_rN + f²/f_rN))]  dB/m
///
/// with T₀ = 293.15 K, p_a = p_r = 101.325 kPa, the relaxation frequencies
/// f_rO, f_rN from the molar water-vapour concentration h, and h from the
/// relative humidity via p_sat/p_r = 10^C, C = −6.8346 (273.16/T)^1.261 + 4.6151.
/// Reproduces the ISO 9613-2 Table 2 values (e.g. 20 °C / 70 %: 4.98 dB/km at
/// 1 kHz, 22.9 dB/km at 4 kHz). The standard quotes ±10% accuracy for
/// −20 to 50 °C, 10–100 % RH and 50 Hz–10 kHz.
///
/// Humidity is clamped to [0, 100] %. A temperature at or below absolute
/// zero (or NaN) returns NaN.
#[must_use]
#[inline]
pub fn atmosphere_to_absorption_db_km(
    temperature_celsius: f64,
    humidity_percent: f64,
    frequency_hz: f64,
) -> f64 {
    const T0: f64 = 293.15; // reference air temperature (K)
    const T01: f64 = 273.16; // triple-point isotherm (K)
    let t = temperature_celsius + 273.15;
    if t.is_nan() || t <= 0.0 {
        return f64::NAN;
    }
    let hr = humidity_percent.clamp(0.0, 100.0);
    let tr = t / T0;
    // Molar concentration of water vapour (%), at p_a = p_r
    let c = -6.8346 * (T01 / t).powf(1.261) + 4.6151;
    let h = hr * 10f64.powf(c);
    // Relaxation frequencies of oxygen and nitrogen (Hz)
    let fr_o = 24.0 + 4.04e4 * h * (0.02 + h) / (0.391 + h);
    let fr_n = tr.powf(-0.5) * (9.0 + 280.0 * h * (-4.170 * (tr.powf(-1.0 / 3.0) - 1.0)).exp());
    let f2 = frequency_hz * frequency_hz;
    let alpha_db_m = 8.686
        * f2
        * (1.84e-11 * tr.sqrt()
            + tr.powf(-2.5)
                * (0.01275 * (-2239.1 / t).exp() / (fr_o + f2 / fr_o)
                    + 0.1068 * (-3352.0 / t).exp() / (fr_n + f2 / fr_n)));
    alpha_db_m * 1000.0
}

// ── Prakash bridges (optics) ───────────────────────────────────────────────

/// Convert altitude to a Rayleigh optical depth factor (1.0 at sea level).
///
/// The Rayleigh optical depth above an altitude is proportional to the air
/// column above it, i.e. to the pressure there: τ(h) / τ(0) = P(h) / P₀,
/// with P the ISA pressure at geopotential altitude h. (The fixed 8.5 km
/// scale height used before overstated it by 18% at 10 km and 76% at 20 km.)
#[must_use]
#[inline]
pub fn altitude_to_rayleigh_scale(altitude_m: f64) -> f64 {
    atmosphere::standard_pressure(altitude_m) / atmosphere::SEA_LEVEL_PRESSURE
}

/// Convert cloud cover fraction (0-1) to the direct/diffuse split of global
/// solar radiation.
///
/// Returns `(direct_fraction, diffuse_fraction)`, which sum to 1: ≈ (0.91,
/// 0.09) under a clear sky, (0.51, 0.49) at half cover, (0.10, 0.90) overcast.
/// Heuristic weights 1 − 0.9·cf (direct) and 0.1 + 0.85·cf (diffuse),
/// normalized by their sum.
#[must_use]
#[inline]
pub fn cloud_cover_to_radiation_split(cloud_fraction: f64) -> (f64, f64) {
    let cf = cloud_fraction.clamp(0.0, 1.0);
    let direct = 1.0 - 0.9 * cf;
    let diffuse = 0.1 + 0.85 * cf;
    let total = direct + diffuse; // 1.05–1.1, never 0
    (direct / total, diffuse / total)
}

// ── Vanaspati bridges (botany) ─────────────────────────────────────────────

/// Convert atmospheric state to growing condition parameters.
///
/// Returns `(temperature_c, rainfall_rate_mm_hr, solar_radiation_w_m2)`.
/// `precipitation_rate_mm_hr`: current precipitation rate.
/// `solar_elevation_deg`: sun angle above horizon.
#[must_use]
pub fn atmosphere_to_growing_conditions(
    temperature_k: f64,
    precipitation_rate_mm_hr: f64,
    solar_elevation_deg: f64,
) -> (f64, f64, f64) {
    let temp_c = temperature_k - 273.15;
    let rainfall = precipitation_rate_mm_hr.max(0.0);
    // Simplified clear-sky solar radiation
    let solar = if solar_elevation_deg > 0.0 {
        crate::radiation::SOLAR_CONSTANT * (solar_elevation_deg.to_radians().sin()).max(0.0) * 0.7 // atmospheric attenuation
    } else {
        0.0
    };
    (temp_c, rainfall, solar)
}

/// Convert temperature (°C) and day-of-year to frost risk (0.0–1.0).
///
/// Returns probability of ground frost based on air temperature and season.
#[must_use]
#[inline]
pub fn frost_risk(temperature_celsius: f64, day_of_year: u16) -> f64 {
    // Ground can freeze when air temp < ~3°C (NaN: no risk reported)
    if temperature_celsius.is_nan() || temperature_celsius >= 3.0 {
        return 0.0;
    }
    // Higher risk in winter months (northern hemisphere)
    let season_factor = if !(90..=305).contains(&day_of_year) {
        1.0 // winter
    } else if !(120..=275).contains(&day_of_year) {
        0.5 // shoulder season
    } else {
        0.1 // summer (still possible at high altitude)
    };
    let temp_factor = ((3.0 - temperature_celsius) / 8.0).clamp(0.0, 1.0);
    (temp_factor * season_factor).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── Pavan ──────────────────────────────────────────────────────────

    #[test]
    fn isa_sea_level() {
        let (rho, t, p) = altitude_to_isa(0.0);
        assert!((t - 288.15).abs() < 0.01);
        assert!((p - 101325.0).abs() < 1.0);
        assert!((rho - 1.225).abs() < 0.01);
    }

    #[test]
    fn isa_10km() {
        let (rho, t, _) = altitude_to_isa(10000.0);
        assert!(t < 230.0); // much colder
        assert!(rho < 0.5); // much thinner
    }

    #[test]
    fn viscosity_sea_level() {
        let mu = altitude_to_viscosity(0.0);
        assert!((mu - 1.789e-5).abs() < 1e-6);
    }

    #[test]
    fn wind_profile_basic() {
        let v = wind_at_height(10.0, 10.0, 10.0, 0.03);
        assert!((v - 10.0).abs() < 0.1); // same height = same speed
    }

    // ── Goonj ──────────────────────────────────────────────────────────

    #[test]
    fn speed_of_sound_standard() {
        let c = atmosphere_to_speed_of_sound(20.0, 50.0);
        assert!((c - 344.0).abs() < 1.0);
    }

    #[test]
    fn absorption_increases_with_frequency() {
        let low = atmosphere_to_absorption_db_km(20.0, 50.0, 500.0);
        let high = atmosphere_to_absorption_db_km(20.0, 50.0, 4000.0);
        assert!(high > low);
    }

    /// ISO 9613-2:1996 Table 2 (dB/km) at the exact octave midbands
    /// 1000·10^(0.3k), k = −4..3 (63 Hz … 8 kHz).
    const ISO_9613_2_TABLE: [(f64, f64, [f64; 8]); 6] = [
        (10.0, 70.0, [0.1, 0.4, 1.0, 1.9, 3.7, 9.7, 32.8, 117.0]),
        (20.0, 70.0, [0.1, 0.3, 1.1, 2.8, 5.0, 9.0, 22.9, 76.6]),
        (30.0, 70.0, [0.1, 0.3, 1.0, 3.1, 7.4, 12.7, 23.1, 59.3]),
        (15.0, 20.0, [0.3, 0.6, 1.2, 2.7, 8.2, 28.2, 88.8, 202.0]),
        (15.0, 50.0, [0.1, 0.5, 1.2, 2.2, 4.2, 10.8, 36.2, 129.0]),
        (15.0, 80.0, [0.1, 0.3, 1.1, 2.4, 4.1, 8.3, 23.7, 82.8]),
    ];

    #[test]
    fn absorption_matches_iso_9613_table() {
        for (t, rh, row) in ISO_9613_2_TABLE {
            for (k, &expected) in row.iter().enumerate() {
                let f = 1000.0 * 10f64.powf(0.3 * (k as f64 - 4.0));
                let got = atmosphere_to_absorption_db_km(t, rh, f);
                // Table is rounded to 0.1 dB/km (to 1 dB/km at ≥ 100): allow
                // half a rounding unit plus 0.01 (15 °C / 80 % / 1 kHz is 4.151)
                let tol = if expected >= 100.0 { 0.51 } else { 0.06 };
                assert!(
                    (got - expected).abs() <= tol,
                    "{t} °C / {rh} % at {f:.0} Hz: {got:.3}, table {expected}"
                );
            }
        }
    }

    /// ISO 9613-1:1993 Table 1 values at 101.325 kPa: (f Hz, T °C, RH %, α dB/m).
    const ISO_9613_1_TABLE: [(f64, f64, f64, f64); 6] = [
        (50.12, -20.0, 10.0, 0.000_589),
        (125.89, 0.0, 40.0, 0.000_427),
        (316.23, 20.0, 80.0, 0.001_50),
        (1_000.0, 45.0, 20.0, 0.010_1),
        (3_981.07, 0.0, 80.0, 0.048_8),
        (10_000.0, 20.0, 15.0, 0.267),
    ];

    #[test]
    fn absorption_matches_iso_9613_1_table() {
        for (f, t, rh, alpha_db_m) in ISO_9613_1_TABLE {
            let got = atmosphere_to_absorption_db_km(t, rh, f) / 1000.0;
            // Table quoted to 3 significant figures
            assert!(
                ((got - alpha_db_m) / alpha_db_m).abs() < 5e-3,
                "{f} Hz, {t} °C, {rh} %: {got:.6} dB/m, table {alpha_db_m}"
            );
        }
    }

    #[test]
    fn absorption_reference_1khz() {
        // ISO 9613-1, 20 °C / 50 % / 1 kHz: 4.66 dB/km
        let a = atmosphere_to_absorption_db_km(20.0, 50.0, 1000.0);
        assert!((a - 4.66).abs() < 0.01, "got {a}");
    }

    #[test]
    fn absorption_mid_frequency_falls_with_humidity() {
        // 1 kHz at 15 °C: 8.2 dB/km at 20 % RH → 4.1 dB/km at 80 % RH
        let dry = atmosphere_to_absorption_db_km(15.0, 20.0, 1000.0);
        let humid = atmosphere_to_absorption_db_km(15.0, 80.0, 1000.0);
        assert!(humid < dry);
        assert_eq!(atmosphere_to_absorption_db_km(20.0, 50.0, 0.0), 0.0);
    }

    // ── Prakash ────────────────────────────────────────────────────────

    #[test]
    fn rayleigh_sea_level() {
        let scale = altitude_to_rayleigh_scale(0.0);
        assert!((scale - 1.0).abs() < 0.001);
    }

    #[test]
    fn rayleigh_decreases_with_altitude() {
        // Column above 10 km is 26.1% of the total (ISA P(10 km) = 26 436 Pa)
        let high = altitude_to_rayleigh_scale(10_000.0);
        assert!((high - 0.260_9).abs() < 1e-4, "got {high}");
        assert!(altitude_to_rayleigh_scale(20_000.0) < altitude_to_rayleigh_scale(10_000.0));
    }

    #[test]
    fn cloud_cover_clear() {
        let (direct, diffuse) = cloud_cover_to_radiation_split(0.0);
        assert!(direct > 0.9);
        assert!(diffuse < 0.15);
    }

    #[test]
    fn cloud_cover_overcast() {
        let (direct, diffuse) = cloud_cover_to_radiation_split(1.0);
        assert!(direct < 0.15);
        assert!(diffuse > 0.85);
    }

    #[test]
    fn cloud_cover_split_sums_to_one() {
        for cf in [-1.0, 0.0, 0.25, 0.5, 0.75, 1.0, 2.0] {
            let (direct, diffuse) = cloud_cover_to_radiation_split(cf);
            assert!((direct + diffuse - 1.0).abs() < 1e-12, "cf={cf}");
            assert!(direct >= 0.0 && diffuse >= 0.0);
        }
        // Direct share falls monotonically with cloud cover
        let a = cloud_cover_to_radiation_split(0.3).0;
        let b = cloud_cover_to_radiation_split(0.6).0;
        assert!(b < a);
    }

    // ── Vanaspati ──────────────────────────────────────────────────────

    #[test]
    fn growing_conditions_summer() {
        let (temp, rain, solar) = atmosphere_to_growing_conditions(298.15, 0.0, 60.0);
        assert!((temp - 25.0).abs() < 0.01);
        assert_eq!(rain, 0.0);
        assert!(solar > 500.0);
    }

    #[test]
    fn growing_conditions_night() {
        let (_, _, solar) = atmosphere_to_growing_conditions(288.15, 0.0, -10.0);
        assert_eq!(solar, 0.0);
    }

    #[test]
    fn frost_risk_warm() {
        assert_eq!(frost_risk(10.0, 180), 0.0);
    }

    #[test]
    fn frost_risk_cold_winter() {
        let risk = frost_risk(-5.0, 15);
        assert!(risk > 0.5);
    }

    #[test]
    fn frost_risk_nan_is_zero() {
        assert_eq!(frost_risk(f64::NAN, 15), 0.0);
    }

    #[test]
    fn absorption_invalid_temperature_is_nan() {
        assert!(atmosphere_to_absorption_db_km(f64::NAN, 50.0, 1000.0).is_nan());
        assert!(atmosphere_to_absorption_db_km(-300.0, 50.0, 1000.0).is_nan());
    }

    #[test]
    fn frost_risk_cold_summer() {
        let risk = frost_risk(-2.0, 180);
        // Still possible but lower risk in summer
        assert!(risk > 0.0 && risk < 0.5);
    }
}
