//! # Badal
//!
//! **Badal** (बादल — Hindi/Urdu for "cloud") — weather and atmospheric modeling
//! engine for the AGNOS ecosystem.
//!
//! Provides ISA atmosphere, pressure systems, moisture/humidity, cloud classification,
//! wind dynamics, atmospheric stability, precipitation, radiation budget, and
//! mesoscale phenomena. Built on [`hisab`] for math.
//!
//! # Example
//!
//! ```
//! use badal::{atmosphere, cloud, moisture, wind};
//!
//! // ISA at 3 km (geopotential): 268.65 K, 70.1 kPa
//! let state = atmosphere::AtmosphericState::at_altitude(3000.0);
//! assert!((state.temperature_k() - 268.65).abs() < 1e-9);
//! assert!((state.pressure_pa() - 70_108.5).abs() < 1.0);
//!
//! // Dew point and cloud base from surface conditions
//! let td = moisture::dew_point(25.0, 60.0).expect("RH in (0, 100]");
//! let base_m = cloud::cloud_base_altitude(25.0, td);
//! assert!((base_m - 1_036.8).abs() < 0.1); // 125 m per °C of spread
//!
//! // Coriolis parameter and Beaufort force
//! let f = wind::coriolis_parameter(45.0_f64.to_radians());
//! assert!((f - 1.0313e-4).abs() < 1e-8);
//! assert_eq!(wind::beaufort_scale(15.0), 7);
//! ```

pub mod atmosphere;
/// Cross-crate bridges — primitive-value conversions from other AGNOS science crates.
pub mod bridge;
pub mod cloud;
pub mod error;
/// Integration APIs for downstream consumers (soorat rendering).
pub mod integration;
pub mod mesoscale;
pub mod moisture;
pub mod precipitation;
pub mod pressure;
pub mod radiation;
pub mod severe;
pub mod stability;
pub mod wind;

#[cfg(feature = "fluids")]
pub mod coupling;

#[cfg(feature = "thermo")]
pub mod thermal;

#[cfg(feature = "logging")]
pub mod logging;

pub use atmosphere::{AtmosphericState, air_density, standard_pressure, standard_temperature};
pub use cloud::CloudType;
pub use error::{BadalError, Result};
/// 2D f64 vector from hisab (glam), used for wind and gradient vectors
/// (x east, y north).
pub use hisab::DVec2;
pub use moisture::{dew_point, saturation_vapor_pressure};
pub use precipitation::PrecipitationType;
pub use severe::ThreatLevel;
pub use stability::StabilityClass;
pub use wind::{beaufort_scale, coriolis_parameter, wind_chill};
