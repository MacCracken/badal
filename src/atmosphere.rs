//! ISA / US Standard Atmosphere 1976 model (ICAO Doc 7488) and the
//! validated [`AtmosphericState`].
//!
//! Altitudes in the standard-atmosphere functions are **geopotential**
//! metres, as in the standard tables. Convert a geometric altitude with
//! [`geopotential_altitude`] (0.3% lower at 20 km) and back with
//! [`geometric_altitude`].
//!
//! The model covers the seven standard layers from sea level to 84.852 km.
//! Below sea level the troposphere lapse rate is extended downward (the
//! standard tables start at −5 km); above 84.852 km the top layer is held
//! isothermal at 186.946 K. A NaN altitude yields NaN.

use serde::{Deserialize, Serialize};

/// ISA sea level temperature (K).
pub const SEA_LEVEL_TEMP: f64 = 288.15;
/// ISA sea level pressure (Pa).
pub const SEA_LEVEL_PRESSURE: f64 = 101_325.0;
/// ISA sea level density (kg/m³).
pub const SEA_LEVEL_DENSITY: f64 = 1.225;
/// Temperature lapse rate (K/m) in troposphere.
pub const LAPSE_RATE: f64 = 0.0065;
/// Specific gas constant for dry air (J/(kg·K)) — ICAO Doc 7488 value.
pub const R_AIR: f64 = 287.052_87;
/// Gravitational acceleration (m/s²).
pub const G: f64 = 9.80665;
/// Specific heat of dry air at constant pressure (J/(kg·K)); R/cₚ = 0.2856.
pub const CP_AIR: f64 = 1005.0;
/// Earth radius r₀ (m) that relates geometric and geopotential altitude in
/// the US Standard Atmosphere 1976.
pub const EARTH_RADIUS: f64 = 6_356_766.0;

/// One standard-atmosphere layer, with the per-layer constants of the
/// hydrostatic solution precomputed at compile time.
struct IsaLayer {
    /// Base geopotential altitude (m).
    base_altitude: f64,
    /// Temperature at the base (K).
    base_temperature: f64,
    /// Temperature gradient dT/dh (K/m); 0 for an isothermal layer.
    lapse: f64,
    /// Pressure at the base (Pa), from integrating the layers below with
    /// [`R_AIR`] and [`G`] (within 2e-5 of the US 1976 tables).
    base_pressure: f64,
    /// Density at the base (kg/m³), P_b / (R·T_b).
    base_density: f64,
    /// Gradient layer: −g/(L·R), the power of T/T_b in P/P_b. Isothermal
    /// layer: −g/(R·T_b), the rate (1/m) of the exponential.
    exponent: f64,
    /// 1 / `exponent`.
    inv_exponent: f64,
    /// Gradient layer: 1 / (`exponent` − 1), the power of ρ/ρ_b that gives
    /// T/T_b. Isothermal layer: equal to `inv_exponent`.
    inv_density_exponent: f64,
}

impl IsaLayer {
    const fn new(
        base_altitude: f64,
        base_temperature: f64,
        lapse: f64,
        base_pressure: f64,
    ) -> Self {
        let exponent = if lapse == 0.0 {
            -G / (R_AIR * base_temperature)
        } else {
            -G / (lapse * R_AIR)
        };
        Self {
            base_altitude,
            base_temperature,
            lapse,
            base_pressure,
            base_density: base_pressure / (R_AIR * base_temperature),
            exponent,
            inv_exponent: 1.0 / exponent,
            inv_density_exponent: if lapse == 0.0 {
                1.0 / exponent
            } else {
                1.0 / (exponent - 1.0)
            },
        }
    }
}

/// The seven ISA layers plus the 84.852 km top, which is extended isothermally.
const ISA_LAYERS: [IsaLayer; 8] = [
    IsaLayer::new(0.0, 288.15, -0.0065, 101_325.0),
    IsaLayer::new(11_000.0, 216.65, 0.0, 22_632.040_095_007_793),
    IsaLayer::new(20_000.0, 216.65, 0.001, 5_474.877_424_281_044),
    IsaLayer::new(32_000.0, 228.65, 0.0028, 868.015_776_620_215),
    IsaLayer::new(47_000.0, 270.65, 0.0, 110.905_773_367_310_09),
    IsaLayer::new(51_000.0, 270.65, -0.0028, 66.938_528_121_179_76),
    IsaLayer::new(71_000.0, 214.65, -0.002, 3.956_392_160_396_606_4),
    IsaLayer::new(84_852.0, 186.946, 0.0, 0.373_380_301_882_150_2),
];

/// The layer containing `altitude_m`. A boundary belongs to the layer below
/// it; altitudes under sea level (and NaN) use the troposphere.
#[inline]
fn isa_layer(altitude_m: f64) -> &'static IsaLayer {
    let mut i = 0;
    while i + 1 < ISA_LAYERS.len() && altitude_m > ISA_LAYERS[i + 1].base_altitude {
        i += 1;
    }
    &ISA_LAYERS[i]
}

/// Temperature and pressure at `altitude_m` within `layer`.
#[inline]
fn layer_state(layer: &IsaLayer, altitude_m: f64) -> (f64, f64) {
    let dh = altitude_m - layer.base_altitude;
    if layer.lapse == 0.0 {
        let p = layer.base_pressure * (layer.exponent * dh).exp();
        (layer.base_temperature, p)
    } else {
        let t = layer.base_temperature + layer.lapse * dh;
        let p = layer.base_pressure * (t / layer.base_temperature).powf(layer.exponent);
        (t, p)
    }
}

/// Complete atmospheric state at a point.
///
/// Use [`AtmosphericState::new`] for validated construction, or
/// [`AtmosphericState::sea_level`] / [`AtmosphericState::at_altitude`]
/// for known-valid standard states. Deserialization runs the same
/// validation as [`AtmosphericState::new`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "AtmosphericStateFields")]
pub struct AtmosphericState {
    temperature_k: f64,
    pressure_pa: f64,
    humidity_percent: f64,
    altitude_m: f64,
}

/// Unvalidated wire form of [`AtmosphericState`] (same field names).
#[derive(Deserialize)]
struct AtmosphericStateFields {
    temperature_k: f64,
    pressure_pa: f64,
    humidity_percent: f64,
    altitude_m: f64,
}

impl TryFrom<AtmosphericStateFields> for AtmosphericState {
    type Error = crate::BadalError;

    fn try_from(f: AtmosphericStateFields) -> crate::Result<Self> {
        Self::new(
            f.temperature_k,
            f.pressure_pa,
            f.humidity_percent,
            f.altitude_m,
        )
    }
}

impl AtmosphericState {
    /// Create a validated atmospheric state.
    ///
    /// # Errors
    ///
    /// Returns an error if any parameter is physically invalid:
    /// - `temperature_k` ≤ 0 (at or below absolute zero) or not finite
    /// - `pressure_pa` < 0 or not finite
    /// - `humidity_percent` outside [0, 100] (or NaN)
    /// - `altitude_m` not finite
    pub fn new(
        temperature_k: f64,
        pressure_pa: f64,
        humidity_percent: f64,
        altitude_m: f64,
    ) -> crate::Result<Self> {
        if !(temperature_k > 0.0 && temperature_k.is_finite()) {
            return Err(crate::BadalError::InvalidTemperature(format!(
                "{temperature_k} K is not a finite temperature above absolute zero"
            )));
        }
        if !(pressure_pa >= 0.0 && pressure_pa.is_finite()) {
            return Err(crate::BadalError::InvalidPressure(format!(
                "{pressure_pa} Pa is not a finite, non-negative pressure"
            )));
        }
        if !(0.0..=100.0).contains(&humidity_percent) {
            return Err(crate::BadalError::InvalidHumidity(format!(
                "{humidity_percent}% is outside [0, 100]"
            )));
        }
        if !altitude_m.is_finite() {
            return Err(crate::BadalError::InvalidAltitude(format!(
                "{altitude_m} m is not finite"
            )));
        }
        Ok(Self {
            temperature_k,
            pressure_pa,
            humidity_percent,
            altitude_m,
        })
    }

    /// Sea level standard conditions.
    #[must_use]
    pub fn sea_level() -> Self {
        Self {
            temperature_k: SEA_LEVEL_TEMP,
            pressure_pa: SEA_LEVEL_PRESSURE,
            humidity_percent: 50.0,
            altitude_m: 0.0,
        }
    }

    /// Standard atmosphere at a given geopotential altitude, with 50%
    /// relative humidity.
    ///
    /// `altitude_m` must be finite: a NaN or infinite altitude gives a state
    /// with non-finite fields, which [`AtmosphericState::new`] would reject.
    #[must_use]
    pub fn at_altitude(altitude_m: f64) -> Self {
        Self {
            temperature_k: standard_temperature(altitude_m),
            pressure_pa: standard_pressure(altitude_m),
            humidity_percent: 50.0, // default; actual humidity varies
            altitude_m,
        }
    }

    /// Temperature in Kelvin.
    #[must_use]
    #[inline]
    pub fn temperature_k(&self) -> f64 {
        self.temperature_k
    }

    /// Pressure in Pascals.
    #[must_use]
    #[inline]
    pub fn pressure_pa(&self) -> f64 {
        self.pressure_pa
    }

    /// Relative humidity as a percentage [0, 100].
    #[must_use]
    #[inline]
    pub fn humidity_percent(&self) -> f64 {
        self.humidity_percent
    }

    /// Altitude in meters.
    #[must_use]
    #[inline]
    pub fn altitude_m(&self) -> f64 {
        self.altitude_m
    }

    /// Air density at this state from ideal gas law.
    #[must_use]
    #[inline]
    pub fn density(&self) -> f64 {
        air_density(self.pressure_pa, self.temperature_k)
    }

    /// Temperature in Celsius.
    #[must_use]
    #[inline]
    pub fn temperature_celsius(&self) -> f64 {
        self.temperature_k - 273.15
    }
}

/// ISA standard temperature (K) at geopotential altitude.
///
/// Piecewise linear over the standard layers: 288.15 K at sea level,
/// −6.5 K/km to 216.65 K at 11 km, isothermal to 20 km, +1 K/km to 32 km,
/// +2.8 K/km to 270.65 K at 47 km, isothermal to 51 km, −2.8 K/km to 71 km
/// and −2.0 K/km to 186.946 K at 84.852 km (held isothermal above).
#[must_use]
#[inline]
pub fn standard_temperature(altitude_m: f64) -> f64 {
    let layer = isa_layer(altitude_m);
    layer.base_temperature + layer.lapse * (altitude_m - layer.base_altitude)
}

/// ISA standard pressure (Pa) at geopotential altitude.
///
/// Gradient layers: P = P_b × (T / T_b)^(−g / (L × R)).
/// Isothermal layers: P = P_b × exp(−g (h − h_b) / (R × T_b)).
///
/// Layer-base pressures match the US Standard Atmosphere 1976 tables within
/// 2e-5 (relative).
#[must_use]
#[inline]
pub fn standard_pressure(altitude_m: f64) -> f64 {
    layer_state(isa_layer(altitude_m), altitude_m).1
}

/// ISA standard density (kg/m³) at geopotential altitude: ρ = P / (R × T).
#[must_use]
#[inline]
pub fn standard_density(altitude_m: f64) -> f64 {
    let (t, p) = layer_state(isa_layer(altitude_m), altitude_m);
    p / (R_AIR * t)
}

/// Geopotential altitude h (m) for a geometric altitude z (m) above mean
/// sea level: h = r₀·z / (r₀ + z), r₀ = [`EARTH_RADIUS`]. This is the
/// altitude the standard-atmosphere functions take.
///
/// US76: geometric 86 km is the model top, 84 852 m geopotential. Returns
/// NaN for z ≤ −r₀ (no altitude there) and propagates NaN.
#[must_use]
#[inline]
pub fn geopotential_altitude(geometric_m: f64) -> f64 {
    if geometric_m <= -EARTH_RADIUS {
        return f64::NAN;
    }
    EARTH_RADIUS * geometric_m / (EARTH_RADIUS + geometric_m)
}

/// Geometric altitude z (m) above mean sea level for a geopotential altitude
/// h (m): z = r₀·h / (r₀ − h), the inverse of [`geopotential_altitude`].
///
/// US76: the 11 000 m (geopotential) tropopause is at 11 019 m geometric.
/// Returns NaN for h ≥ r₀ (no finite altitude reaches it) and propagates NaN.
#[must_use]
#[inline]
pub fn geometric_altitude(geopotential_m: f64) -> f64 {
    if geopotential_m >= EARTH_RADIUS {
        return f64::NAN;
    }
    EARTH_RADIUS * geopotential_m / (EARTH_RADIUS - geopotential_m)
}

/// Air density from ideal gas law: ρ = P / (R × T)
#[must_use]
#[inline]
pub fn air_density(pressure_pa: f64, temperature_k: f64) -> f64 {
    if temperature_k <= 0.0 {
        return 0.0;
    }
    pressure_pa / (R_AIR * temperature_k)
}

/// Virtual temperature (K) — temperature dry air would need to have the same
/// density as moist air at the given conditions.
///
/// T_v = T × (1 + 0.608 × q)
///
/// where q is specific humidity (kg/kg). Virtual temperature is always ≥ T.
#[must_use]
#[inline]
pub fn virtual_temperature(temperature_k: f64, specific_humidity: f64) -> f64 {
    temperature_k * (1.0 + 0.608 * specific_humidity)
}

/// Potential temperature (K) — temperature a parcel would have if brought
/// adiabatically to a reference pressure of 1000 hPa.
///
/// θ = T × (P₀ / P)^(R/cₚ)
///
/// where R/cₚ = 287.05287/1005 ≈ 0.2856.
#[must_use]
#[inline]
pub fn potential_temperature(temperature_k: f64, pressure_pa: f64) -> f64 {
    if pressure_pa <= 0.0 {
        return 0.0;
    }
    let p0 = 100_000.0; // 1000 hPa
    temperature_k * (p0 / pressure_pa).powf(R_AIR / CP_AIR)
}

/// Pressure altitude (geopotential m) — altitude in the ISA corresponding to
/// a given pressure; the exact inverse of [`standard_pressure`] over every
/// layer.
///
/// Pressures above sea-level standard give negative altitudes. Returns 0.0
/// for a non-positive (invalid) pressure.
#[must_use]
#[inline]
pub fn pressure_altitude(pressure_pa: f64) -> f64 {
    if pressure_pa <= 0.0 {
        return 0.0;
    }
    // Highest layer whose base pressure is at or above the given pressure.
    let mut i = 0;
    while i + 1 < ISA_LAYERS.len() && pressure_pa < ISA_LAYERS[i + 1].base_pressure {
        i += 1;
    }
    let layer = &ISA_LAYERS[i];
    let ratio = pressure_pa / layer.base_pressure;
    if layer.lapse == 0.0 {
        layer.base_altitude + ratio.ln() * layer.inv_exponent
    } else {
        let t = layer.base_temperature * ratio.powf(layer.inv_exponent);
        layer.base_altitude + (t - layer.base_temperature) / layer.lapse
    }
}

/// Density altitude (geopotential m) — the altitude in the ISA whose density
/// equals that of dry air at the given pressure and temperature.
///
/// Solved exactly by inverting [`standard_density`] over every layer
/// (not the 120 ft/°C rule of thumb). At ISA conditions it equals
/// [`pressure_altitude`]. Critical for aircraft performance calculations.
///
/// - `pressure_pa`: station pressure (Pa)
/// - `temperature_k`: actual outside air temperature (K)
///
/// Returns 0.0 for a non-positive pressure or temperature.
#[must_use]
pub fn density_altitude(pressure_pa: f64, temperature_k: f64) -> f64 {
    if temperature_k <= 0.0 || pressure_pa <= 0.0 {
        return 0.0;
    }
    let rho = air_density(pressure_pa, temperature_k);
    // Highest layer whose base density is at or above the given density
    // (ISA density falls monotonically with altitude in every layer).
    let mut i = 0;
    while i + 1 < ISA_LAYERS.len() && rho < ISA_LAYERS[i + 1].base_density {
        i += 1;
    }
    let layer = &ISA_LAYERS[i];
    let ratio = rho / layer.base_density;
    if layer.lapse == 0.0 {
        // ρ = ρ_b × exp(−g (h − h_b) / (R T_b))
        layer.base_altitude + ratio.ln() * layer.inv_density_exponent
    } else {
        // ρ = ρ_b × (T / T_b)^(n − 1), n = −g / (L R)
        let t = layer.base_temperature * ratio.powf(layer.inv_density_exponent);
        layer.base_altitude + (t - layer.base_temperature) / layer.lapse
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sea_level_temperature() {
        assert!((standard_temperature(0.0) - 288.15).abs() < 0.01);
    }

    #[test]
    fn tropopause_temperature() {
        assert!((standard_temperature(11_000.0) - 216.65).abs() < 0.01);
    }

    #[test]
    fn above_tropopause_constant() {
        assert!((standard_temperature(15_000.0) - 216.65).abs() < 0.01);
    }

    #[test]
    fn sea_level_pressure() {
        assert!((standard_pressure(0.0) - 101_325.0).abs() < 1.0);
    }

    #[test]
    fn pressure_decreases_with_altitude() {
        assert!(standard_pressure(5000.0) < standard_pressure(0.0));
        assert!(standard_pressure(10_000.0) < standard_pressure(5000.0));
    }

    #[test]
    fn pressure_above_tropopause() {
        let p_11k = standard_pressure(11_000.0);
        let p_15k = standard_pressure(15_000.0);
        let p_20k = standard_pressure(20_000.0);
        assert!(p_15k < p_11k, "pressure should decrease above tropopause");
        assert!(
            p_20k < p_15k,
            "pressure should continue decreasing in stratosphere"
        );
        // At 20km, pressure should be roughly 5500 Pa (standard tables)
        assert!(
            p_20k > 4000.0 && p_20k < 7000.0,
            "pressure at 20km should be ~5500 Pa, got {p_20k}"
        );
    }

    #[test]
    fn sea_level_density() {
        let rho = air_density(SEA_LEVEL_PRESSURE, SEA_LEVEL_TEMP);
        assert!(
            (rho - 1.225).abs() < 0.01,
            "sea level density should be ~1.225, got {rho}"
        );
    }

    #[test]
    fn air_density_zero_temp() {
        assert_eq!(air_density(101_325.0, 0.0), 0.0);
        assert_eq!(air_density(101_325.0, -10.0), 0.0);
    }

    #[test]
    fn ideal_gas_law_holds() {
        let t = standard_temperature(5000.0);
        let p = standard_pressure(5000.0);
        let rho = air_density(p, t);
        let p_check = rho * R_AIR * t;
        assert!((p - p_check).abs() < 1.0, "ideal gas law should hold");
    }

    #[test]
    fn atmospheric_state_sea_level() {
        let s = AtmosphericState::sea_level();
        assert!((s.temperature_k() - 288.15).abs() < 0.01);
        assert!((s.density() - 1.225).abs() < 0.01);
    }

    #[test]
    fn atmospheric_state_at_altitude() {
        let s = AtmosphericState::at_altitude(5000.0);
        assert!((s.temperature_k() - 255.65).abs() < 0.01);
        assert!(s.pressure_pa() < SEA_LEVEL_PRESSURE);
        assert_eq!(s.altitude_m(), 5000.0);
        assert_eq!(s.humidity_percent(), 50.0);
    }

    #[test]
    fn new_rejects_zero_temp() {
        assert!(AtmosphericState::new(0.0, 101_325.0, 50.0, 0.0).is_err());
    }

    #[test]
    fn new_rejects_negative_pressure() {
        assert!(AtmosphericState::new(288.15, -1.0, 50.0, 0.0).is_err());
    }

    #[test]
    fn new_rejects_invalid_humidity() {
        assert!(AtmosphericState::new(288.15, 101_325.0, -1.0, 0.0).is_err());
        assert!(AtmosphericState::new(288.15, 101_325.0, 101.0, 0.0).is_err());
    }

    #[test]
    fn new_accepts_valid() {
        let s = AtmosphericState::new(288.15, 101_325.0, 50.0, 0.0).unwrap();
        assert_eq!(s, AtmosphericState::sea_level());
    }

    #[test]
    fn new_accepts_boundary_values() {
        assert!(AtmosphericState::new(0.01, 0.0, 0.0, -500.0).is_ok());
        assert!(AtmosphericState::new(288.15, 101_325.0, 100.0, 0.0).is_ok());
    }

    #[test]
    fn temperature_celsius_conversion() {
        let s = AtmosphericState::sea_level();
        assert!((s.temperature_celsius() - 15.0).abs() < 0.01);
    }

    #[test]
    fn atmospheric_state_serde_roundtrip() {
        let s = AtmosphericState::sea_level();
        let json = serde_json::to_string(&s).unwrap();
        let s2: AtmosphericState = serde_json::from_str(&json).unwrap();
        assert_eq!(s, s2);
    }

    // -- virtual temperature --

    #[test]
    fn virtual_temp_dry_air() {
        let tv = virtual_temperature(288.15, 0.0);
        assert!((tv - 288.15).abs() < f64::EPSILON);
    }

    #[test]
    fn virtual_temp_moist_air() {
        // q = 0.01 kg/kg → Tv = 288.15 * 1.00608 = 289.90
        let tv = virtual_temperature(288.15, 0.01);
        assert!(
            tv > 288.15,
            "virtual temp should exceed actual for moist air"
        );
        assert!((tv - 289.90).abs() < 0.1);
    }

    // -- potential temperature --

    #[test]
    fn potential_temp_at_1000hpa() {
        // At reference pressure, θ = T
        let theta = potential_temperature(288.15, 100_000.0);
        assert!((theta - 288.15).abs() < 0.1);
    }

    #[test]
    fn potential_temp_at_500hpa() {
        // At 500 hPa, θ should be much higher than T
        let theta = potential_temperature(250.0, 50_000.0);
        assert!(theta > 300.0, "θ at 500 hPa should be > 300 K, got {theta}");
    }

    #[test]
    fn potential_temp_increases_with_lower_pressure() {
        let theta_low = potential_temperature(250.0, 80_000.0);
        let theta_high = potential_temperature(250.0, 50_000.0);
        assert!(theta_high > theta_low);
    }

    // -- pressure altitude --

    #[test]
    fn pressure_altitude_sea_level() {
        let pa = pressure_altitude(SEA_LEVEL_PRESSURE);
        assert!(pa.abs() < 10.0, "sea level pressure → ~0m PA, got {pa}");
    }

    #[test]
    fn pressure_altitude_roundtrip_troposphere() {
        // standard_pressure(5000) → some P → pressure_altitude(P) ≈ 5000
        let p = standard_pressure(5000.0);
        let h = pressure_altitude(p);
        assert!(
            (h - 5000.0).abs() < 5.0,
            "pressure altitude roundtrip should give ~5000m, got {h}"
        );
    }

    #[test]
    fn pressure_altitude_roundtrip_stratosphere() {
        let p = standard_pressure(15_000.0);
        let h = pressure_altitude(p);
        assert!(
            (h - 15_000.0).abs() < 50.0,
            "stratosphere PA roundtrip should give ~15000m, got {h}"
        );
    }

    // -- density altitude --

    #[test]
    fn density_altitude_standard_conditions() {
        // At standard conditions, DA ≈ PA
        let da = density_altitude(SEA_LEVEL_PRESSURE, SEA_LEVEL_TEMP);
        assert!(da.abs() < 50.0, "standard conditions → DA near 0, got {da}");
    }

    #[test]
    fn density_altitude_hot_day() {
        // Hot day → DA > PA (less dense air)
        let da = density_altitude(SEA_LEVEL_PRESSURE, 310.0); // ~37°C
        assert!(da > 0.0, "hot day should give positive DA, got {da}");
    }

    #[test]
    fn density_altitude_cold_day() {
        // Cold day → DA < PA (denser air)
        let da = density_altitude(SEA_LEVEL_PRESSURE, 260.0); // ~-13°C
        assert!(da < 0.0, "cold day should give negative DA, got {da}");
    }

    #[test]
    fn density_altitude_hot_day_exact_value() {
        // 1013.25 hPa, 310 K: ρ = 1.13866 kg/m³ → ISA altitude 754.5 m.
        // The old 120 ft/°C rule gave 799.2 m (+6%).
        let da = density_altitude(SEA_LEVEL_PRESSURE, 310.0);
        assert!((da - 754.5).abs() < 0.5, "got {da}");
        assert!(
            (standard_density(da) - air_density(SEA_LEVEL_PRESSURE, 310.0)).abs() < 1e-9,
            "ISA density at DA must equal the actual density"
        );
    }

    #[test]
    fn density_altitude_equals_pressure_altitude_at_isa() {
        for h in [
            -1_000.0, 0.0, 1_500.0, 11_000.0, 15_000.0, 25_000.0, 40_000.0, 49_000.0, 60_000.0,
            80_000.0, 90_000.0,
        ] {
            let da = density_altitude(standard_pressure(h), standard_temperature(h));
            assert!((da - h).abs() < 1e-6, "{h} m → DA {da} m");
        }
    }

    #[test]
    fn density_altitude_invalid_inputs() {
        assert_eq!(density_altitude(0.0, 288.15), 0.0);
        assert_eq!(density_altitude(101_325.0, 0.0), 0.0);
        assert!(density_altitude(f64::NAN, 288.15).is_nan());
    }

    // -- full ISA / US76 --

    /// US Standard Atmosphere 1976 layer bases (geopotential): (h, T, P).
    const US76_BASES: [(f64, f64, f64); 8] = [
        (0.0, 288.15, 101_325.0),
        (11_000.0, 216.65, 22_632.06),
        (20_000.0, 216.65, 5_474.889),
        (32_000.0, 228.65, 868.0187),
        (47_000.0, 270.65, 110.9063),
        (51_000.0, 270.65, 66.93887),
        (71_000.0, 214.65, 3.956_420),
        (84_852.0, 186.946, 0.373_383_6),
    ];

    #[test]
    fn matches_us76_layer_bases() {
        for (h, t_ref, p_ref) in US76_BASES {
            let t = standard_temperature(h);
            let p = standard_pressure(h);
            assert!((t - t_ref).abs() < 1e-9, "T({h}) = {t}, expected {t_ref}");
            assert!(
                ((p - p_ref) / p_ref).abs() < 2e-5,
                "P({h}) = {p}, expected {p_ref}"
            );
        }
    }

    #[test]
    fn upper_stratosphere_values() {
        // US76: 32 km → ρ 0.013225 kg/m³; 50 km → ρ 0.00097752 kg/m³
        assert!((standard_density(32_000.0) - 0.013_225).abs() < 1e-6);
        assert!((standard_density(50_000.0) - 0.000_977_52).abs() < 2e-8);
        assert!((standard_temperature(25_000.0) - 221.65).abs() < 1e-9);
        assert!((standard_temperature(30_000.0) - 226.65).abs() < 1e-9);
        assert!((standard_temperature(40_000.0) - 251.05).abs() < 1e-9);
        assert!((standard_temperature(60_000.0) - 245.45).abs() < 1e-9);
        // US76 table at 30 km geometric: T 226.509 K, P 1197.0 Pa
        let h = geopotential_altitude(30_000.0);
        assert!((standard_temperature(h) - 226.509).abs() < 1e-3);
        assert!((standard_pressure(h) - 1_197.0).abs() < 0.5);
    }

    #[test]
    fn sea_level_density_matches_constant() {
        assert!((standard_density(0.0) - SEA_LEVEL_DENSITY).abs() < 1e-6);
    }

    #[test]
    fn layers_are_continuous_at_boundaries() {
        for (h, _, _) in US76_BASES.iter().skip(1) {
            let below = standard_pressure(h - 1e-6);
            let above = standard_pressure(h + 1e-6);
            assert!(((below - above) / below).abs() < 1e-9, "P jumps at {h}");
            let tb = standard_temperature(h - 1e-6);
            let ta = standard_temperature(h + 1e-6);
            assert!((tb - ta).abs() < 1e-6, "T jumps at {h}");
        }
    }

    #[test]
    fn pressure_altitude_inverts_every_layer() {
        for h in [
            -2_000.0, 0.0, 5_000.0, 11_000.0, 15_000.0, 20_000.0, 25_000.0, 32_000.0, 40_000.0,
            47_000.0, 49_000.0, 51_000.0, 60_000.0, 71_000.0, 80_000.0, 84_852.0, 90_000.0,
        ] {
            let back = pressure_altitude(standard_pressure(h));
            assert!((back - h).abs() < 1e-6, "{h} m → {back} m");
        }
    }

    #[test]
    fn far_above_model_top_is_isothermal() {
        assert!((standard_temperature(1_000_000.0) - 186.946).abs() < 1e-9);
        let rho = standard_density(1_000_000.0);
        assert!((0.0..1e-30).contains(&rho), "got {rho}");
    }

    #[test]
    fn nan_altitude_propagates() {
        assert!(standard_temperature(f64::NAN).is_nan());
        assert!(standard_pressure(f64::NAN).is_nan());
        assert!(standard_density(f64::NAN).is_nan());
        assert!(pressure_altitude(f64::NAN).is_nan());
    }

    #[test]
    fn geometric_geopotential_known_values() {
        // US76: Z = 86 km ↔ H = 84 852 m (model top); H = 11 km ↔ Z = 11 019.07 m
        assert!((geopotential_altitude(86_000.0) - 84_852.046).abs() < 1e-3);
        assert!((geometric_altitude(11_000.0) - 11_019.068).abs() < 1e-3);
        assert_eq!(geopotential_altitude(0.0), 0.0);
        for z in [-5_000.0, 0.0, 11_019.068, 50_000.0, 86_000.0] {
            let back = geometric_altitude(geopotential_altitude(z));
            assert!((back - z).abs() <= 1e-9 * z.abs().max(1.0), "{z} → {back}");
        }
        assert!(geopotential_altitude(-EARTH_RADIUS).is_nan());
        assert!(geometric_altitude(EARTH_RADIUS).is_nan());
    }

    // -- validation --

    #[test]
    fn new_rejects_non_finite() {
        assert!(AtmosphericState::new(f64::NAN, 101_325.0, 50.0, 0.0).is_err());
        assert!(AtmosphericState::new(f64::INFINITY, 101_325.0, 50.0, 0.0).is_err());
        assert!(AtmosphericState::new(288.15, f64::NAN, 50.0, 0.0).is_err());
        assert!(AtmosphericState::new(288.15, f64::INFINITY, 50.0, 0.0).is_err());
        assert!(AtmosphericState::new(288.15, 101_325.0, f64::NAN, 0.0).is_err());
        assert!(AtmosphericState::new(288.15, 101_325.0, 50.0, f64::NAN).is_err());
        assert!(AtmosphericState::new(288.15, 101_325.0, 50.0, f64::NEG_INFINITY).is_err());
    }

    #[test]
    fn deserialize_validates() {
        let bad = r#"{"temperature_k":-5.0,"pressure_pa":101325.0,"humidity_percent":50.0,"altitude_m":0.0}"#;
        assert!(serde_json::from_str::<AtmosphericState>(bad).is_err());
        let bad_rh = r#"{"temperature_k":288.15,"pressure_pa":101325.0,"humidity_percent":150.0,"altitude_m":0.0}"#;
        assert!(serde_json::from_str::<AtmosphericState>(bad_rh).is_err());
        let ok = r#"{"temperature_k":288.15,"pressure_pa":101325.0,"humidity_percent":50.0,"altitude_m":0.0}"#;
        assert_eq!(
            serde_json::from_str::<AtmosphericState>(ok).unwrap(),
            AtmosphericState::sea_level()
        );
    }
}
