use crate::atmosphere::{G, R_AIR};
use serde::{Deserialize, Serialize};

/// Dry adiabatic lapse rate (°C/m) = 9.8 °C/km.
pub const DRY_ADIABATIC_LAPSE: f64 = 0.0098;
/// Moist adiabatic lapse rate (°C/m) ≈ 6 °C/km (varies with temperature).
pub const MOIST_ADIABATIC_LAPSE: f64 = 0.006;

/// Atmospheric stability classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum StabilityClass {
    /// Environmental lapse rate < reference adiabatic → stable (resists vertical motion).
    Stable,
    /// Environmental lapse rate ≈ reference adiabatic → neutral (neither resists nor enhances).
    Neutral,
    /// Environmental lapse rate > reference adiabatic → unstable (enhances vertical motion).
    Unstable,
}

/// Half-width of the neutral band around the reference lapse rate (°C/m),
/// i.e. ±0.3 °C/km.
const NEUTRAL_TOLERANCE: f64 = 0.000_3;

/// Classify atmospheric stability from environmental lapse rate.
///
/// Compares against the dry adiabatic lapse rate (unsaturated) or moist adiabatic
/// lapse rate (saturated). `environmental_lapse` in °C/m (positive = temperature
/// decreasing with altitude). A lapse rate within ±0.3 °C/km of the reference is
/// [`StabilityClass::Neutral`]; steeper is unstable, shallower is stable.
#[must_use]
#[inline]
pub fn classify_stability(environmental_lapse: f64, is_saturated: bool) -> StabilityClass {
    let reference = if is_saturated {
        MOIST_ADIABATIC_LAPSE
    } else {
        DRY_ADIABATIC_LAPSE
    };
    if (environmental_lapse - reference).abs() < NEUTRAL_TOLERANCE {
        StabilityClass::Neutral
    } else if environmental_lapse > reference {
        StabilityClass::Unstable
    } else {
        StabilityClass::Stable
    }
}

/// Simplified CAPE (Convective Available Potential Energy) from parcel buoyancy.
///
/// CAPE = g × Σ((T_parcel - T_env) / T_env × Δz)
///
/// Returns CAPE in J/kg (0 for a non-positive depth). Higher = more unstable.
#[must_use]
#[inline]
pub fn cape_simple(parcel_temp_k: f64, env_temp_k: f64, depth_m: f64) -> f64 {
    if env_temp_k <= 0.0 || depth_m <= 0.0 {
        return 0.0;
    }
    let buoyancy = (parcel_temp_k - env_temp_k) / env_temp_k;
    if buoyancy <= 0.0 {
        return 0.0;
    }
    G * buoyancy * depth_m
}

/// Lifted Index: LI = T_env(500mb) - T_parcel(500mb)
///
/// LI > 0 → stable. LI < 0 → unstable (more negative = more unstable).
#[must_use]
#[inline]
pub fn lifted_index(env_temp_500mb: f64, parcel_temp_500mb: f64) -> f64 {
    env_temp_500mb - parcel_temp_500mb
}

/// K-Index: measure of thunderstorm potential.
///
/// KI = (T_850 - T_500) + Td_850 - (T_700 - Td_700)
///
/// KI > 30 → high thunderstorm risk.
#[must_use]
#[inline]
pub fn k_index(t_850: f64, t_500: f64, td_850: f64, t_700: f64, td_700: f64) -> f64 {
    (t_850 - t_500) + td_850 - (t_700 - td_700)
}

/// Total Totals index: simple instability measure.
///
/// TT = (T_850 - T_500) + (Td_850 - T_500)
///
/// TT > 44 → thunderstorms possible. TT > 52 → severe thunderstorms likely.
#[must_use]
#[inline]
pub fn total_totals(t_850: f64, t_500: f64, td_850: f64) -> f64 {
    (t_850 - t_500) + (td_850 - t_500)
}

/// Convective Inhibition (J/kg) — negative buoyancy a parcel must overcome.
///
/// CIN = g × ((T_env - T_parcel) / T_env) × Δz
///
/// Returns a positive value representing the energy barrier. CIN > 200 J/kg
/// typically prevents storm initiation without a strong forcing mechanism.
///
/// - `parcel_temp_k`: parcel temperature (K)
/// - `env_temp_k`: environmental temperature (K)
/// - `depth_m`: depth of the inhibition layer (m)
#[must_use]
#[inline]
pub fn cin_simple(parcel_temp_k: f64, env_temp_k: f64, depth_m: f64) -> f64 {
    if env_temp_k <= 0.0 || depth_m <= 0.0 {
        return 0.0;
    }
    let buoyancy = (env_temp_k - parcel_temp_k) / env_temp_k;
    if buoyancy <= 0.0 {
        return 0.0; // parcel is already buoyant, no inhibition
    }
    G * buoyancy * depth_m
}

/// Moist adiabatic lapse rate (°C/m) as a function of temperature and pressure.
///
/// Γ_m = (g/cₚ) × (1 + L_v × r_s / (R_d × T)) / (1 + L_v² × r_s / (c_p × R_v × T²))
///
/// where r_s is the saturation mixing ratio (from the Bolton saturation vapor
/// pressure, [`crate::moisture::saturation_vapor_pressure`]). More accurate than
/// the constant [`MOIST_ADIABATIC_LAPSE`], which is valid only near 0°C.
///
/// - `temperature_k`: temperature (K)
/// - `pressure_pa`: pressure (Pa)
#[must_use]
pub fn moist_adiabatic_lapse_rate(temperature_k: f64, pressure_pa: f64) -> f64 {
    if temperature_k <= 0.0 || pressure_pa <= 0.0 {
        return DRY_ADIABATIC_LAPSE;
    }
    use crate::atmosphere::CP_AIR as cp;
    use crate::moisture::{EPSILON, LATENT_HEAT_0C as lv, R_VAPOR as rv};

    // Saturation mixing ratio
    let es = crate::moisture::saturation_vapor_pressure(temperature_k - 273.15);
    let rs = EPSILON * es / (pressure_pa - es).max(1.0);

    let numerator = 1.0 + lv * rs / (R_AIR * temperature_k);
    let denominator = 1.0 + lv * lv * rs / (cp * rv * temperature_k * temperature_k);
    // Γ_d = g/cₚ (9.758 K/km) exactly, not the rounded DRY_ADIABATIC_LAPSE
    (G / cp) * numerator / denominator
}

/// Step in ln P for integrating the moist adiabat (converged to 1e-8 K).
const MOIST_ADIABAT_STEP: f64 = 0.02;

/// dT/d(ln P) along the saturated pseudo-adiabat (K):
/// (R_d T + L_v r_s) / (cₚ + L_v² r_s / (R_v T²)). Equivalent to
/// [`moist_adiabatic_lapse_rate`] × R_d T / g through the hydrostatic relation.
#[inline]
fn moist_adiabat_slope(temperature_k: f64, pressure_pa: f64) -> f64 {
    use crate::atmosphere::CP_AIR;
    use crate::moisture::{EPSILON, LATENT_HEAT_0C, R_VAPOR};
    let es = crate::moisture::saturation_vapor_pressure(temperature_k - 273.15);
    let rs = EPSILON * es / (pressure_pa - es).max(1.0);
    (R_AIR * temperature_k + LATENT_HEAT_0C * rs)
        / (CP_AIR
            + LATENT_HEAT_0C * LATENT_HEAT_0C * rs / (R_VAPOR * temperature_k * temperature_k))
}

/// Temperature (K) of a saturated parcel lifted (or lowered) along the
/// pseudo-adiabat from `start_pressure_pa` to `end_pressure_pa`.
///
/// Integrates dT/d(ln P) = (R_d T + L_v r_s) / (cₚ + L_v² r_s / (R_v T²))
/// with hisab's fourth-order Runge-Kutta in steps of 0.02 in ln P (converged
/// to 1e-8 K). Same formulation as MetPy's `moist_lapse`: from 293 K at
/// 1000 hPa it gives 284.64 / 272.81 / 264.42 / 252.91 K at
/// 800 / 600 / 500 / 400 hPa, matching MetPy's test values within 0.01 K.
///
/// # Errors
///
/// [`crate::BadalError::InvalidTemperature`] for a non-finite or non-positive start
/// temperature, [`crate::BadalError::InvalidPressure`] for non-positive or
/// non-finite pressures.
pub fn moist_adiabat_temperature(
    start_temp_k: f64,
    start_pressure_pa: f64,
    end_pressure_pa: f64,
) -> crate::Result<f64> {
    if !(start_temp_k > 0.0 && start_temp_k.is_finite()) {
        return Err(crate::BadalError::InvalidTemperature(format!(
            "{start_temp_k} K is not a finite temperature above absolute zero"
        )));
    }
    for p in [start_pressure_pa, end_pressure_pa] {
        if !(p > 0.0 && p.is_finite()) {
            return Err(crate::BadalError::InvalidPressure(format!(
                "{p} Pa is not a positive, finite pressure"
            )));
        }
    }
    let (x0, x1) = (start_pressure_pa.ln(), end_pressure_pa.ln());
    let steps = ((x1 - x0).abs() / MOIST_ADIABAT_STEP).ceil().max(1.0) as usize;
    let y = hisab::num::rk4(
        |x, y, dy| dy[0] = moist_adiabat_slope(y[0], x.exp()),
        x0,
        &[start_temp_k],
        x1,
        steps,
    )?;
    Ok(y[0])
}

/// Temperature (K) at `target_pressure_pa` of a surface parcel lifted
/// dry-adiabatically to its LCL and pseudo-adiabatically above it.
///
/// The LCL comes from [`crate::cloud::lifting_condensation_level_exact`],
/// the moist ascent from [`moist_adiabat_temperature`]. Below the LCL,
/// T = T₀ (P/P₀)^(R/cₚ).
///
/// # Errors
///
/// As [`crate::cloud::lifting_condensation_level_exact`] and
/// [`moist_adiabat_temperature`]; [`BadalError::InvalidPressure`] for a
/// non-positive or non-finite target pressure.
///
/// [`BadalError::InvalidPressure`]: crate::BadalError::InvalidPressure
pub fn parcel_temperature(
    surface_temp_celsius: f64,
    surface_dew_point_celsius: f64,
    surface_pressure_pa: f64,
    target_pressure_pa: f64,
) -> crate::Result<f64> {
    if !(target_pressure_pa > 0.0 && target_pressure_pa.is_finite()) {
        return Err(crate::BadalError::InvalidPressure(format!(
            "{target_pressure_pa} Pa is not a positive, finite pressure"
        )));
    }
    let lcl = crate::cloud::lifting_condensation_level_exact(
        surface_temp_celsius,
        surface_dew_point_celsius,
        surface_pressure_pa,
    )?;
    if target_pressure_pa >= lcl.pressure_pa {
        let kappa = R_AIR / crate::atmosphere::CP_AIR;
        Ok(
            (surface_temp_celsius + 273.15)
                * (target_pressure_pa / surface_pressure_pa).powf(kappa),
        )
    } else {
        moist_adiabat_temperature(lcl.temperature_k, lcl.pressure_pa, target_pressure_pa)
    }
}

/// Surface-based Lifted Index (°C): the 500 hPa environmental temperature
/// minus that of a surface parcel lifted with [`parcel_temperature`].
///
/// LI > 0 → stable. LI < 0 → unstable (more negative = more unstable).
///
/// # Errors
///
/// As [`parcel_temperature`].
pub fn lifted_index_from_surface(
    surface_temp_celsius: f64,
    surface_dew_point_celsius: f64,
    surface_pressure_pa: f64,
    env_temp_500mb_celsius: f64,
) -> crate::Result<f64> {
    let parcel = parcel_temperature(
        surface_temp_celsius,
        surface_dew_point_celsius,
        surface_pressure_pa,
        50_000.0,
    )?;
    Ok(lifted_index(env_temp_500mb_celsius, parcel - 273.15))
}

/// CAPE and CIN of a surface-based parcel over a sounding.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CapeCin {
    /// Convective available potential energy (J/kg): the positive buoyancy
    /// between the LFC and the EL (or the sounding top).
    pub cape: f64,
    /// Convective inhibition (J/kg, ≥ 0): the magnitude of the negative
    /// buoyancy between the surface and the LFC (as [`cin_simple`]).
    pub cin: f64,
    /// Level of free convection (Pa); `None` if the parcel never becomes
    /// buoyant above its LCL (then CAPE and CIN are 0).
    pub lfc_pressure_pa: Option<f64>,
    /// Equilibrium level (Pa), the top of the highest positive area; `None`
    /// if the parcel is still buoyant at the sounding top (CAPE then runs to
    /// the top).
    pub el_pressure_pa: Option<f64>,
}

/// Fine-grid spacing in ln P for the parcel profile and sign search.
const SOUNDING_STEP: f64 = 0.005;

/// CAPE and CIN of a surface-based parcel over a sounding, with hisab's
/// Runge-Kutta, bisection and Gauss-Legendre quadrature.
///
/// CAPE = R_d ∫ (T_parcel − T_env) d ln P over the positive area from the LFC
/// to the EL; CIN is the negative area from the surface to the LFC. The
/// parcel starts at the first level with `surface_dew_point_k` and follows
/// [`parcel_temperature`]: dry adiabat to the exact LCL, then the
/// pseudo-adiabat (integrated once with `hisab::num::rk4_trajectory`). The
/// environment is linear in ln P between levels. The LFC is the first
/// crossing to positive buoyancy at or above the LCL and the EL the last
/// crossing back, each refined with `hisab::num::bisection`; the areas are
/// integrated with `hisab::calc::integral_gauss_legendre` between crossings.
/// Temperatures are not corrected to virtual temperature (as
/// [`cape_simple`]).
///
/// - `pressure_pa`: level pressures, surface first, strictly decreasing
/// - `temperature_k`: environmental temperature at each level
/// - `surface_dew_point_k`: dew point of the surface parcel (a dew point
///   above the temperature is treated as saturated)
///
/// # Errors
///
/// [`BadalError::ComputationError`] for fewer than two levels or mismatched
/// lengths, [`BadalError::InvalidPressure`] for pressures that are not
/// positive, finite and strictly decreasing,
/// [`BadalError::InvalidTemperature`] for non-finite or non-positive
/// temperatures, and solver failures.
///
/// [`BadalError::ComputationError`]: crate::BadalError::ComputationError
/// [`BadalError::InvalidPressure`]: crate::BadalError::InvalidPressure
/// [`BadalError::InvalidTemperature`]: crate::BadalError::InvalidTemperature
pub fn sounding_cape_cin(
    pressure_pa: &[f64],
    temperature_k: &[f64],
    surface_dew_point_k: f64,
) -> crate::Result<CapeCin> {
    use crate::BadalError;
    let n = pressure_pa.len();
    if n < 2 || temperature_k.len() != n {
        return Err(BadalError::ComputationError(format!(
            "sounding needs at least two levels with matching lengths, got {n} pressures and {} \
             temperatures",
            temperature_k.len()
        )));
    }
    if !pressure_pa.iter().all(|p| *p > 0.0 && p.is_finite())
        || pressure_pa.windows(2).any(|w| w[1] >= w[0])
    {
        return Err(BadalError::InvalidPressure(
            "sounding pressures must be positive, finite and strictly decreasing".into(),
        ));
    }
    if !temperature_k.iter().all(|t| *t > 0.0 && t.is_finite()) || !surface_dew_point_k.is_finite()
    {
        return Err(BadalError::InvalidTemperature(
            "sounding temperatures must be finite and above absolute zero".into(),
        ));
    }

    let ln_p: Vec<f64> = pressure_pa.iter().map(|p| p.ln()).collect();
    let (x_sfc, x_top) = (ln_p[0], ln_p[n - 1]);
    let t_sfc = temperature_k[0];
    let lcl = crate::cloud::lifting_condensation_level_exact(
        t_sfc - 273.15,
        surface_dew_point_k - 273.15,
        pressure_pa[0],
    )?;
    let x_lcl = lcl.pressure_pa.ln();

    // Moist part of the parcel profile on a uniform ln P grid from the LCL up.
    let moist: Vec<f64> = if x_lcl > x_top {
        let steps = ((x_lcl - x_top) / SOUNDING_STEP).ceil().max(1.0) as usize;
        hisab::num::rk4_trajectory(
            |x, y, dy| dy[0] = moist_adiabat_slope(y[0], x.exp()),
            x_lcl,
            &[lcl.temperature_k],
            x_top,
            steps,
        )?
        .into_iter()
        .map(|(_, y)| y[0])
        .collect()
    } else {
        Vec::new()
    };
    let moist_h = if moist.len() > 1 {
        (x_top - x_lcl) / (moist.len() - 1) as f64
    } else {
        1.0
    };
    let kappa = R_AIR / crate::atmosphere::CP_AIR;
    let parcel = |x: f64| -> f64 {
        if x >= x_lcl || moist.len() < 2 {
            t_sfc * (kappa * (x - x_sfc)).exp()
        } else {
            let pos = ((x - x_lcl) / moist_h).clamp(0.0, (moist.len() - 1) as f64);
            let i = (pos.floor() as usize).min(moist.len() - 2);
            let frac = pos - i as f64;
            moist[i] + (moist[i + 1] - moist[i]) * frac
        }
    };
    let environment = |x: f64| -> f64 {
        // ln_p is decreasing: find the bracketing levels
        let j = ln_p.partition_point(|&lp| lp > x).clamp(1, n - 1);
        let (x0, x1) = (ln_p[j - 1], ln_p[j]);
        let frac = ((x - x0) / (x1 - x0)).clamp(0.0, 1.0);
        temperature_k[j - 1] + (temperature_k[j] - temperature_k[j - 1]) * frac
    };
    let buoyancy = |x: f64| R_AIR * (parcel(x) - environment(x));

    // Sign changes of the buoyancy from the surface up, on the fine grid,
    // refined by bisection. Walking upward means decreasing x.
    let cells = ((x_sfc - x_top) / SOUNDING_STEP).ceil().max(1.0) as usize;
    let dx = (x_sfc - x_top) / cells as f64;
    let mut crossings = Vec::new();
    let mut prev_x = x_sfc;
    let mut prev_b = buoyancy(x_sfc);
    for k in 1..=cells {
        let x = x_sfc - dx * k as f64;
        let b = buoyancy(x);
        if (prev_b > 0.0) != (b > 0.0) {
            let root = hisab::num::bisection(buoyancy, x, prev_x, 1e-12, 200)?;
            crossings.push((root, b > 0.0)); // true: becomes buoyant going up
        }
        prev_x = x;
        prev_b = b;
    }
    // LFC: buoyant at the LCL, or the first upward crossing above it
    let lfc = if buoyancy(x_lcl) > 0.0 {
        Some(x_lcl)
    } else {
        crossings
            .iter()
            .find(|(x, up)| *up && *x < x_lcl)
            .map(|(x, _)| *x)
    };
    let Some(x_lfc) = lfc else {
        return Ok(CapeCin {
            cape: 0.0,
            cin: 0.0,
            lfc_pressure_pa: None,
            el_pressure_pa: None,
        });
    };
    // EL: none if still buoyant at the top, else the last downward crossing
    let el = if buoyancy(x_top) > 0.0 {
        None
    } else {
        crossings
            .iter()
            .rev()
            .find(|(x, up)| !*up && *x < x_lfc)
            .map(|(x, _)| *x)
    };
    let x_el = el.unwrap_or(x_top);

    // Integrate one sign of the buoyancy over [hi_x → lo_x] (upward),
    // split at the crossings so each piece is smooth.
    let signed_area = |hi_x: f64, lo_x: f64, positive: bool| -> crate::Result<f64> {
        let mut edges: Vec<f64> = vec![hi_x];
        edges.extend(
            crossings
                .iter()
                .map(|(x, _)| *x)
                .chain(std::iter::once(x_lcl))
                .filter(|x| *x < hi_x && *x > lo_x),
        );
        edges.push(lo_x);
        edges.sort_by(|a, b| b.total_cmp(a));
        let mut total = 0.0;
        for w in edges.windows(2) {
            let (a, b) = (w[1], w[0]); // a < b
            if b - a <= 0.0 {
                continue;
            }
            let mid = buoyancy(0.5 * (a + b));
            if (mid > 0.0) == positive {
                let panels = ((b - a) / SOUNDING_STEP).ceil().max(1.0) as usize;
                total += hisab::calc::integral_gauss_legendre(buoyancy, a, b, panels)?;
            }
        }
        Ok(total)
    };
    let cape = signed_area(x_lfc, x_el, true)?;
    let cin = -signed_area(x_sfc, x_lfc, false)?;
    Ok(CapeCin {
        cape,
        cin,
        lfc_pressure_pa: Some(x_lfc.exp()),
        el_pressure_pa: el.map(f64::exp),
    })
}

/// Brunt-Väisälä frequency squared (s⁻²) — measure of static stability.
///
/// N² = (g / θ) × (dθ/dz)
///
/// N² > 0 → stable (oscillations). N² < 0 → unstable (convection).
/// N² = 0 → neutral.
///
/// - `potential_temp_k`: potential temperature (K)
/// - `d_theta_dz`: vertical gradient of potential temperature (K/m)
#[must_use]
#[inline]
pub fn brunt_vaisala_squared(potential_temp_k: f64, d_theta_dz: f64) -> f64 {
    if potential_temp_k <= 0.0 {
        return 0.0;
    }
    (G / potential_temp_k) * d_theta_dz
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unstable_atmosphere() {
        // Environmental lapse > dry adiabatic → unstable
        let s = classify_stability(0.012, false);
        assert_eq!(s, StabilityClass::Unstable);
    }

    #[test]
    fn stable_atmosphere() {
        // Environmental lapse < dry adiabatic → stable
        let s = classify_stability(0.005, false);
        assert_eq!(s, StabilityClass::Stable);
    }

    #[test]
    fn conditionally_unstable() {
        // Saturated: lapse between moist and dry → could be unstable if saturated
        let s = classify_stability(0.008, true);
        assert_eq!(
            s,
            StabilityClass::Unstable,
            "saturated with lapse > moist should be unstable"
        );
    }

    #[test]
    fn cape_positive_buoyancy() {
        // Parcel 2K warmer than environment over 1000m
        let cape = cape_simple(302.0, 300.0, 1000.0);
        assert!(cape > 0.0, "positive buoyancy should give positive CAPE");
        assert!(
            (cape - 65.4).abs() < 1.0,
            "CAPE should be ~65 J/kg, got {cape}"
        );
    }

    #[test]
    fn neutral_band_is_symmetric() {
        // Within ±0.3 °C/km of the reference is neutral on both sides
        // (a lapse just above the reference was classified Unstable before).
        assert_eq!(classify_stability(0.0098, false), StabilityClass::Neutral);
        assert_eq!(classify_stability(0.00995, false), StabilityClass::Neutral);
        assert_eq!(classify_stability(0.00965, false), StabilityClass::Neutral);
        assert_eq!(classify_stability(0.0102, false), StabilityClass::Unstable);
        assert_eq!(classify_stability(0.0094, false), StabilityClass::Stable);
        assert_eq!(classify_stability(0.0062, true), StabilityClass::Neutral);
        assert_eq!(classify_stability(0.0058, true), StabilityClass::Neutral);
    }

    #[test]
    fn cape_negative_depth_is_zero() {
        assert_eq!(cape_simple(302.0, 300.0, -1000.0), 0.0);
    }

    #[test]
    fn moist_lapse_rate_reference_value() {
        // 0 °C, 1000 hPa: Γ_m ≈ 6.5 K/km (Smithsonian tables / AMS glossary)
        let gamma = moist_adiabatic_lapse_rate(273.15, 100_000.0);
        assert!((gamma - 0.0065).abs() < 0.0002, "got {gamma}");
    }

    #[test]
    fn moist_adiabat_matches_metpy() {
        // MetPy test_moist_lapse: 293 K at 1000 hPa
        for (p, expected) in [
            (80_000.0, 284.64),
            (60_000.0, 272.81),
            (50_000.0, 264.42),
            (40_000.0, 252.91),
        ] {
            let t = moist_adiabat_temperature(293.0, 100_000.0, p).unwrap();
            assert!((t - expected).abs() < 0.02, "{p} Pa: {t} K vs {expected}");
        }
    }

    #[test]
    fn moist_adiabat_conserves_bolton_theta_e() {
        // Bolton (1980) eq. 43 θ_e for saturated air is conserved along a
        // pseudo-adiabat (within its own ~0.6 K formulation spread)
        let theta_e = |t: f64, p: f64| {
            let es = crate::moisture::saturation_vapor_pressure(t - 273.15);
            let r = 1000.0 * 0.622 * es / (p - es); // g/kg
            t * (100_000.0 / p).powf(0.2854 * (1.0 - 0.28e-3 * r))
                * ((3.376 / t - 0.00254) * r * (1.0 + 0.81e-3 * r)).exp()
        };
        for t0 in [283.15, 293.15] {
            let start = theta_e(t0, 100_000.0);
            for p in [90_000.0, 70_000.0, 50_000.0, 30_000.0] {
                let t = moist_adiabat_temperature(t0, 100_000.0, p).unwrap();
                assert!((theta_e(t, p) - start).abs() < 1.0, "{t0} K → {p} Pa");
            }
        }
    }

    #[test]
    fn moist_adiabat_slope_matches_lapse_rate() {
        // dT/dlnP = Γ_m × R T / g (hydrostatic)
        for (t, p) in [(293.15, 100_000.0), (263.15, 60_000.0), (303.15, 90_000.0)] {
            let from_lapse = moist_adiabatic_lapse_rate(t, p) * R_AIR * t / G;
            assert!((moist_adiabat_slope(t, p) / from_lapse - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn moist_adiabat_reversible_and_invalid() {
        let up = moist_adiabat_temperature(293.15, 100_000.0, 50_000.0).unwrap();
        let down = moist_adiabat_temperature(up, 50_000.0, 100_000.0).unwrap();
        assert!((down - 293.15).abs() < 1e-6);
        assert!(moist_adiabat_temperature(f64::NAN, 1e5, 5e4).is_err());
        assert!(moist_adiabat_temperature(293.0, 0.0, 5e4).is_err());
    }

    #[test]
    fn parcel_dry_below_lcl_moist_above() {
        // 30 °C / 20 °C at 1000 hPa: LCL 864.76 hPa
        let lcl = crate::cloud::lifting_condensation_level_exact(30.0, 20.0, 100_000.0).unwrap();
        let below = parcel_temperature(30.0, 20.0, 100_000.0, 90_000.0).unwrap();
        let theta = crate::atmosphere::potential_temperature(303.15, 100_000.0);
        assert!((crate::atmosphere::potential_temperature(below, 90_000.0) - theta).abs() < 1e-9);
        let above = parcel_temperature(30.0, 20.0, 100_000.0, 50_000.0).unwrap();
        let direct =
            moist_adiabat_temperature(lcl.temperature_k, lcl.pressure_pa, 50_000.0).unwrap();
        assert!((above - direct).abs() < 1e-12);
        // Continuous through the LCL
        let at = parcel_temperature(30.0, 20.0, 100_000.0, lcl.pressure_pa).unwrap();
        assert!((at - lcl.temperature_k).abs() < 1e-6);
    }

    #[test]
    fn normand_wet_bulb_matches_metpy() {
        // Normand's rule: lift to the LCL, descend moist-adiabatically.
        // MetPy test_wet_bulb_temperature: 1000 hPa, 25 °C, Td 15 °C → 18.3432 °C
        let lcl = crate::cloud::lifting_condensation_level_exact(25.0, 15.0, 100_000.0).unwrap();
        let tw = moist_adiabat_temperature(lcl.temperature_k, lcl.pressure_pa, 100_000.0).unwrap();
        assert!((tw - 273.15 - 18.3432).abs() < 0.02, "got {}", tw - 273.15);
    }

    /// Environment = parcel + `below` K under the LCL and parcel − `above` K
    /// over it, every 2 hPa from 1000 to 200 hPa.
    fn offset_sounding(t: f64, td: f64, below: f64, above: f64) -> (Vec<f64>, Vec<f64>, f64) {
        let lcl = crate::cloud::lifting_condensation_level_exact(t, td, 100_000.0).unwrap();
        let p: Vec<f64> = (0..=400).map(|i| 100_000.0 - 200.0 * i as f64).collect();
        let env: Vec<f64> = p
            .iter()
            .enumerate()
            .map(|(i, &pp)| {
                if i == 0 {
                    return t + 273.15; // the parcel starts at the surface temperature
                }
                let parcel = parcel_temperature(t, td, 100_000.0, pp).unwrap();
                if pp > lcl.pressure_pa {
                    parcel + below
                } else {
                    parcel - above
                }
            })
            .collect();
        (p, env, lcl.pressure_pa)
    }

    #[test]
    fn sounding_cape_cin_analytic() {
        // Parcel 1 K warmer than the environment above the LCL, 0.5 K colder
        // below it: CAPE = R·1 K·ln(P_LCL/P_top), CIN = R·0.5 K·ln(P_sfc/P_LCL)
        let (p, env, p_lcl) = offset_sounding(30.0, 20.0, 0.5, 1.0);
        let r = sounding_cape_cin(&p, &env, 293.15).unwrap();
        let cape = R_AIR * (p_lcl / 20_000.0).ln();
        assert!(
            (r.cape / cape - 1.0).abs() < 5e-3,
            "CAPE {} vs {cape}",
            r.cape
        );
        let cin = R_AIR * 0.5 * (100_000.0 / p_lcl).ln();
        assert!((r.cin / cin - 1.0).abs() < 0.05, "CIN {} vs {cin}", r.cin);
        let lfc = r.lfc_pressure_pa.unwrap();
        assert!((lfc - p_lcl).abs() < 300.0, "LFC {lfc} vs LCL {p_lcl}");
        assert!(r.el_pressure_pa.is_none(), "still buoyant at the top");
    }

    #[test]
    fn sounding_cape_cin_equilibrium_level() {
        // Buoyant from the LCL to 400 hPa, then 2 K colder: EL at 400 hPa
        let (p, mut env, p_lcl) = offset_sounding(30.0, 20.0, 0.0, 1.0);
        for (pp, t) in p.iter().zip(env.iter_mut()) {
            if *pp < 40_000.0 {
                *t += 3.0;
            }
        }
        let r = sounding_cape_cin(&p, &env, 293.15).unwrap();
        let el = r.el_pressure_pa.unwrap();
        assert!((el - 40_000.0).abs() < 200.0, "EL {el}");
        let cape = R_AIR * (p_lcl / el).ln();
        assert!(
            (r.cape / cape - 1.0).abs() < 0.01,
            "CAPE {} vs {cape}",
            r.cape
        );
    }

    #[test]
    fn sounding_cin_with_superadiabatic_surface_layer() {
        // Buoyant in the lowest 20 hPa, then 1 K too cold up to the LCL: the
        // CIN must count only the negative layer
        let (p, mut env, p_lcl) = offset_sounding(30.0, 20.0, 1.0, 1.0);
        for (pp, t) in p.iter().zip(env.iter_mut()).skip(1) {
            if *pp > 98_000.0 {
                *t -= 2.0; // parcel 1 K warmer here
            }
        }
        let r = sounding_cape_cin(&p, &env, 293.15).unwrap();
        let cin = R_AIR * 1.0 * (98_000.0 / p_lcl).ln();
        assert!((r.cin / cin - 1.0).abs() < 0.05, "CIN {} vs {cin}", r.cin);
    }

    #[test]
    fn sounding_cape_counts_layer_buoyant_to_the_top() {
        // Buoyant from the LCL, negative between 600 and 500 hPa, buoyant
        // again to the top: no EL, and CAPE includes both positive layers
        let (p, mut env, p_lcl) = offset_sounding(30.0, 20.0, 0.0, 1.0);
        for (pp, t) in p.iter().zip(env.iter_mut()) {
            if *pp <= 60_000.0 && *pp >= 50_000.0 {
                *t += 2.0;
            }
        }
        let r = sounding_cape_cin(&p, &env, 293.15).unwrap();
        assert!(r.el_pressure_pa.is_none(), "{r:?}");
        let cape = R_AIR * ((p_lcl / 60_000.0).ln() + (50_000.0_f64 / 20_000.0).ln());
        assert!(
            (r.cape / cape - 1.0).abs() < 0.01,
            "CAPE {} vs {cape}",
            r.cape
        );
    }

    #[test]
    fn sounding_cape_cin_stable_and_invalid() {
        // Warm isothermal sounding: the parcel never becomes buoyant
        let p = [100_000.0, 85_000.0, 70_000.0, 50_000.0];
        let t = [300.0, 300.0, 300.0, 300.0];
        let r = sounding_cape_cin(&p, &t, 290.0).unwrap();
        assert_eq!(r.cape, 0.0);
        assert_eq!(r.cin, 0.0);
        assert!(r.lfc_pressure_pa.is_none());
        assert!(sounding_cape_cin(&p[..1], &t[..1], 290.0).is_err());
        assert!(sounding_cape_cin(&[85_000.0, 100_000.0], &[300.0, 300.0], 290.0).is_err());
        assert!(sounding_cape_cin(&p, &t[..3], 290.0).is_err());
        assert!(sounding_cape_cin(&p, &[300.0, f64::NAN, 300.0, 300.0], 290.0).is_err());
    }

    #[test]
    fn lifted_index_from_surface_sign() {
        // Moist 30 °C / 22 °C surface parcel reaches 500 hPa near −2 °C:
        // a −10 °C environment is unstable, a +5 °C one stable.
        let unstable = lifted_index_from_surface(30.0, 22.0, 100_000.0, -10.0).unwrap();
        let stable = lifted_index_from_surface(30.0, 22.0, 100_000.0, 5.0).unwrap();
        assert!(unstable < 0.0 && stable > 0.0, "{unstable} / {stable}");
        assert!((stable - unstable - 15.0).abs() < 1e-12);
    }

    #[test]
    fn cape_no_buoyancy() {
        let cape = cape_simple(298.0, 300.0, 1000.0);
        assert_eq!(cape, 0.0, "negative buoyancy → zero CAPE");
    }

    #[test]
    fn cape_zero_env_temp() {
        assert_eq!(cape_simple(300.0, 0.0, 1000.0), 0.0);
        assert_eq!(cape_simple(300.0, -10.0, 1000.0), 0.0);
    }

    #[test]
    fn lifted_index_stable() {
        let li = lifted_index(-20.0, -25.0); // env warmer than parcel at 500mb
        assert!(li > 0.0, "stable: env warmer → positive LI");
    }

    #[test]
    fn lifted_index_unstable() {
        let li = lifted_index(-25.0, -20.0); // parcel warmer
        assert!(li < 0.0, "unstable: parcel warmer → negative LI");
    }

    #[test]
    fn k_index_high_risk() {
        // Typical high thunderstorm risk values
        let ki = k_index(20.0, -10.0, 15.0, 10.0, 5.0);
        assert!(
            ki > 30.0,
            "should indicate high thunderstorm risk, got {ki}"
        );
    }

    #[test]
    fn dry_adiabatic_lapse_value() {
        assert!((DRY_ADIABATIC_LAPSE - 0.0098).abs() < 0.0001);
    }

    #[test]
    fn stability_class_serde_roundtrip() {
        let s = StabilityClass::Unstable;
        let json = serde_json::to_string(&s).unwrap();
        let s2: StabilityClass = serde_json::from_str(&json).unwrap();
        assert_eq!(s, s2);
    }

    // -- total totals --

    #[test]
    fn total_totals_severe() {
        // T850=20, T500=-10, Td850=15 → TT = 30 + 25 = 55
        let tt = total_totals(20.0, -10.0, 15.0);
        assert!(
            tt > 52.0,
            "TT > 52 should indicate severe thunderstorms, got {tt}"
        );
    }

    #[test]
    fn total_totals_stable() {
        let tt = total_totals(10.0, -5.0, 5.0);
        assert!(tt < 44.0, "TT < 44 should be stable, got {tt}");
    }

    // -- CIN --

    #[test]
    fn cin_inhibition_present() {
        // Parcel 3K cooler than environment over 500m
        let cin = cin_simple(297.0, 300.0, 500.0);
        assert!(cin > 0.0, "cooler parcel should have CIN, got {cin}");
    }

    #[test]
    fn cin_no_inhibition() {
        // Parcel warmer → no CIN
        let cin = cin_simple(302.0, 300.0, 500.0);
        assert_eq!(cin, 0.0);
    }

    // -- moist adiabatic lapse rate --

    #[test]
    fn moist_lapse_rate_near_zero_c() {
        let gamma = moist_adiabatic_lapse_rate(273.15, 100_000.0);
        // Near 0°C, should be ~5-7°C/km = 0.005-0.007°C/m
        assert!(
            gamma > 0.004 && gamma < 0.008,
            "moist lapse at 0°C should be ~6°C/km, got {:.4}",
            gamma
        );
    }

    #[test]
    fn moist_lapse_rate_warm() {
        let gamma = moist_adiabatic_lapse_rate(303.15, 100_000.0); // 30°C
        // At 30°C, should be ~3.5-4.5°C/km
        assert!(
            gamma < 0.006,
            "moist lapse at 30°C should be < 6°C/km, got {:.4}",
            gamma
        );
    }

    #[test]
    fn moist_lapse_rate_cold() {
        let gamma = moist_adiabatic_lapse_rate(243.15, 100_000.0); // -30°C
        // At -30°C, should approach dry adiabatic (~9°C/km)
        assert!(
            gamma > 0.008,
            "moist lapse at -30°C should approach dry adiabatic, got {:.4}",
            gamma
        );
    }

    #[test]
    fn moist_lapse_always_less_than_dry() {
        for t in [243.15, 263.15, 283.15, 303.15] {
            let gamma = moist_adiabatic_lapse_rate(t, 100_000.0);
            assert!(
                gamma < DRY_ADIABATIC_LAPSE,
                "moist lapse {gamma:.4} should be < dry {DRY_ADIABATIC_LAPSE} at T={t}"
            );
        }
    }

    // -- Brunt-Väisälä --

    #[test]
    fn brunt_vaisala_stable() {
        // Positive dθ/dz → stable → N² > 0
        let n2 = brunt_vaisala_squared(300.0, 0.003);
        assert!(n2 > 0.0, "positive dθ/dz should give N² > 0");
    }

    #[test]
    fn brunt_vaisala_unstable() {
        // Negative dθ/dz → unstable → N² < 0
        let n2 = brunt_vaisala_squared(300.0, -0.003);
        assert!(n2 < 0.0, "negative dθ/dz should give N² < 0");
    }
}
