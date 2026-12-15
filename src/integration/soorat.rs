//! Soorat integration — visualization data structures for atmospheric modeling.
//!
//! Provides structured types that soorat can render: cloud fields, wind vectors,
//! precipitation maps, and atmospheric cross-sections.

use serde::{Deserialize, Serialize};

/// fBm octaves, lacunarity and gain for the procedural fields.
const FBM_OCTAVES: usize = 4;
const FBM_LACUNARITY: f64 = 2.0;
const FBM_GAIN: f64 = 0.5;

/// `count` coordinate offsets in [0, 256) (one Perlin period) drawn from
/// hisab's PCG32, so each seed (and each noise channel) samples an
/// independent patch of the noise.
fn noise_offsets<const N: usize>(seed: u64) -> [[f64; 2]; N] {
    let mut rng = hisab::num::Pcg32::new(seed, 0x0062_6164_616c); // "badal"
    std::array::from_fn(|_| {
        [
            rng.next_f64_range(0.0, 256.0),
            rng.next_f64_range(0.0, 256.0),
        ]
    })
}

/// hisab Perlin fBm at noise coordinates (x, y) shifted by `offset`; roughly
/// in [−1, 1].
#[inline]
fn fbm(x: f64, y: f64, offset: [f64; 2]) -> f64 {
    hisab::calc::fbm_2d(
        hisab::calc::perlin_2d,
        x + offset[0],
        y + offset[1],
        FBM_OCTAVES,
        FBM_LACUNARITY,
        FBM_GAIN,
    )
}

/// A `Vec` of `count` copies of `value`, or `None` if it cannot be allocated.
fn try_filled<T: Clone>(count: usize, value: T) -> Option<Vec<T>> {
    let mut v = Vec::new();
    v.try_reserve_exact(count).ok()?;
    v.resize(count, value);
    Some(v)
}

// ── Cloud field visualization ──────────────────────────────────────────────

/// Cloud layer data for volumetric/billboard rendering.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CloudField {
    /// Cloud layers from lowest to highest.
    pub layers: Vec<CloudLayer>,
}

/// A single cloud layer.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CloudLayer {
    /// Base altitude (m).
    pub base_altitude_m: f32,
    /// Top altitude (m).
    pub top_altitude_m: f32,
    /// Coverage fraction (0.0–1.0).
    pub coverage: f32,
    /// Cloud type index (maps to CloudType enum ordinal).
    pub cloud_type: u8,
    /// Optical thickness (0 = transparent, >3 = opaque).
    pub optical_depth: f32,
}

impl CloudField {
    /// Create a simple single-layer cloud field.
    ///
    /// Coverage is clamped to [0, 1]; the optical depth is 5 × coverage. A
    /// negative thickness is treated as 0 (top = base).
    #[must_use]
    pub fn single_layer(base_m: f32, thickness_m: f32, coverage: f32, cloud_type: u8) -> Self {
        let coverage = coverage.clamp(0.0, 1.0);
        Self {
            layers: vec![CloudLayer {
                base_altitude_m: base_m,
                top_altitude_m: base_m + thickness_m.max(0.0),
                coverage,
                cloud_type,
                optical_depth: coverage * 5.0,
            }],
        }
    }
}

/// Cloud cover fraction grid for 2D cloud-shadow / sky rendering.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CloudCoverageMap {
    /// Cloud cover fraction [0, 1] per cell, row-major `coverage[y * nx + x]`.
    pub coverage: Vec<f32>,
    /// Grid dimensions (nx, ny).
    pub dimensions: [usize; 2],
    /// World-space origin `[x, z]` in metres (horizontal plane).
    pub origin: [f32; 2],
    /// Grid spacing in metres.
    pub spacing: f32,
}

impl CloudCoverageMap {
    /// Procedural cloud cover with a given mean fraction, from hisab's
    /// Perlin fractional Brownian motion (4 octaves, lacunarity 2, gain 0.5).
    ///
    /// coverage = clamp(c̄ + 2 min(c̄, 1 − c̄) × fBm(x / L, y / L), 0, 1), with
    /// c̄ = `mean_coverage` clamped to [0, 1] and L = `correlation_length_m`
    /// (the size of a typical cloud patch). A clear (0) or overcast (1) mean
    /// stays uniform; in between the field averages close to c̄. The same
    /// `seed` always gives the same field. A non-positive or non-finite L
    /// gives a uniform field. If `nx × ny` overflows or cannot be allocated,
    /// the map is empty with dimensions `[0, 0]`.
    #[must_use]
    pub fn from_noise(
        nx: usize,
        ny: usize,
        origin: [f32; 2],
        spacing: f32,
        mean_coverage: f32,
        correlation_length_m: f32,
        seed: u64,
    ) -> Self {
        let mean = mean_coverage.clamp(0.0, 1.0);
        let Some(mut coverage) = nx.checked_mul(ny).and_then(|n| try_filled(n, mean)) else {
            tracing::warn!("cloud coverage map {nx} × {ny} is too large; returning an empty map");
            return Self {
                coverage: Vec::new(),
                dimensions: [0, 0],
                origin,
                spacing,
            };
        };
        let amplitude = 2.0 * f64::from(mean.min(1.0 - mean));
        if amplitude > 0.0 && correlation_length_m > 0.0 && correlation_length_m.is_finite() {
            let [offset] = noise_offsets::<1>(seed);
            let inv_l = 1.0 / f64::from(correlation_length_m);
            for (i, c) in coverage.iter_mut().enumerate() {
                let (ix, iy) = ((i % nx) as f64, (i / nx) as f64);
                let x = (f64::from(origin[0]) + ix * f64::from(spacing)) * inv_l;
                let y = (f64::from(origin[1]) + iy * f64::from(spacing)) * inv_l;
                let value = f64::from(mean) + amplitude * fbm(x, y, offset);
                *c = value.clamp(0.0, 1.0) as f32;
            }
        }
        Self {
            coverage,
            dimensions: [nx, ny],
            origin,
            spacing,
        }
    }
}

// ── Wind vector field ──────────────────────────────────────────────────────

/// A 2D or 3D grid of wind velocity vectors for arrow/streamline rendering.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindVectorField {
    /// Wind velocity at each grid point `[u, v, w]` in m/s.
    /// Flattened: `vectors[z * ny * nx + y * nx + x]`.
    pub vectors: Vec<[f32; 3]>,
    /// Grid dimensions (nx, ny, nz). For 2D surface wind, nz = 1.
    pub dimensions: [usize; 3],
    /// World-space origin `[x, y, z]` in metres.
    pub origin: [f32; 3],
    /// Grid spacing in metres (horizontal).
    pub spacing_h: f32,
    /// Vertical spacing in metres (between levels).
    pub spacing_v: f32,
    /// Maximum wind speed in the field (m/s).
    pub max_speed: f32,
}

impl WindVectorField {
    /// Create a uniform surface wind field (2D, nz=1).
    ///
    /// If `nx × ny` overflows or cannot be allocated, the field is empty with
    /// dimensions `[0, 0, 0]`.
    #[must_use]
    pub fn uniform_surface(
        nx: usize,
        ny: usize,
        origin: [f32; 3],
        spacing: f32,
        wind_u: f32,
        wind_v: f32,
    ) -> Self {
        let (vectors, dimensions) = match nx
            .checked_mul(ny)
            .and_then(|count| try_filled(count, [wind_u, wind_v, 0.0]))
        {
            Some(vectors) => (vectors, [nx, ny, 1]),
            None => {
                tracing::warn!("wind field {nx} × {ny} is too large; returning an empty field");
                (Vec::new(), [0, 0, 0])
            }
        };
        let speed = wind_u.hypot(wind_v);
        Self {
            vectors,
            dimensions,
            origin,
            spacing_h: spacing,
            spacing_v: 0.0,
            max_speed: speed,
        }
    }
}

impl WindVectorField {
    /// Add procedural turbulence to the horizontal wind, from hisab's Perlin
    /// fractional Brownian motion (4 octaves, lacunarity 2, gain 0.5).
    ///
    /// Each cell's (u, v) gets two independent fBm perturbations scaled by
    /// `intensity` × its own horizontal speed, at noise coordinates
    /// (x / L, y / L) with L = `correlation_length_m` (eddy size); each level
    /// of a 3D field gets its own patch of noise. So a component moves by at
    /// most `intensity` × speed, calm cells stay calm, and the same `seed`
    /// always gives the same field. `max_speed` is updated. A non-positive or
    /// non-finite intensity or length, or vectors that do not match
    /// `dimensions`, leave the field unchanged.
    pub fn add_turbulence(&mut self, intensity: f32, correlation_length_m: f32, seed: u64) {
        let [nx, ny, nz] = self.dimensions;
        let matches = nx
            .checked_mul(ny)
            .and_then(|n| n.checked_mul(nz))
            .is_some_and(|n| n == self.vectors.len());
        if !(intensity > 0.0 && intensity.is_finite())
            || !(correlation_length_m > 0.0 && correlation_length_m.is_finite())
            || !matches
            || nx == 0
        {
            return;
        }
        let [off_u, off_v] = noise_offsets::<2>(seed);
        let inv_l = 1.0 / f64::from(correlation_length_m);
        let (ox, oy) = (f64::from(self.origin[0]), f64::from(self.origin[1]));
        let h = f64::from(self.spacing_h);
        let mut max_speed = 0.0_f32;
        for (i, vec) in self.vectors.iter_mut().enumerate() {
            let (ix, iy, iz) = (i % nx, (i / nx) % ny, i / (nx * ny));
            // A separate noise patch per level: shift by a non-integer step
            let level = iz as f64 * 37.31;
            let x = (ox + ix as f64 * h) * inv_l + level;
            let y = (oy + iy as f64 * h) * inv_l + level;
            let scale = f64::from(intensity) * f64::from(vec[0]).hypot(f64::from(vec[1]));
            vec[0] += (scale * fbm(x, y, off_u)) as f32;
            vec[1] += (scale * fbm(x, y, off_v)) as f32;
            max_speed = max_speed.max((vec[0] * vec[0] + vec[1] * vec[1] + vec[2] * vec[2]).sqrt());
        }
        self.max_speed = max_speed;
    }
}

// ── Precipitation map ──────────────────────────────────────────────────────

/// Precipitation intensity grid for particle system seeding.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrecipitationMap {
    /// Precipitation rate at each grid point (mm/hr).
    /// Flattened row-major: `rates[y * nx + x]`.
    pub rates: Vec<f32>,
    /// Grid dimensions (nx, ny).
    pub dimensions: [usize; 2],
    /// World-space origin `[x, z]` in metres (horizontal plane).
    pub origin: [f32; 2],
    /// Grid spacing in metres.
    pub spacing: f32,
    /// Precipitation type (0 = rain, 1 = snow, 2 = sleet, 3 = hail).
    pub precip_type: u8,
    /// Maximum rate in the field (mm/hr).
    pub max_rate: f32,
}

impl PrecipitationMap {
    /// Create a uniform precipitation field.
    ///
    /// A negative or NaN rate is stored as 0. If `nx × ny` overflows or
    /// cannot be allocated, the map is empty with dimensions `[0, 0]`.
    #[must_use]
    pub fn uniform(
        nx: usize,
        ny: usize,
        origin: [f32; 2],
        spacing: f32,
        rate_mm_hr: f32,
        precip_type: u8,
    ) -> Self {
        let rate_mm_hr = rate_mm_hr.max(0.0);
        let (rates, dimensions) = match nx
            .checked_mul(ny)
            .and_then(|count| try_filled(count, rate_mm_hr))
        {
            Some(rates) => (rates, [nx, ny]),
            None => {
                tracing::warn!(
                    "precipitation map {nx} × {ny} is too large; returning an empty map"
                );
                (Vec::new(), [0, 0])
            }
        };
        Self {
            rates,
            dimensions,
            origin,
            spacing,
            precip_type,
            max_rate: rate_mm_hr,
        }
    }
}

// ── Atmospheric cross-section ──────────────────────────────────────────────

/// Atmospheric cross-section data for contour/isobar rendering.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AtmosphericSection {
    /// Temperature values (K) at grid points.
    /// Flattened: `values[altitude_idx * nx + x_idx]`.
    pub temperature: Vec<f32>,
    /// Pressure values (Pa) at grid points.
    pub pressure: Vec<f32>,
    /// Grid dimensions (nx_horizontal, ny_altitude).
    pub dimensions: [usize; 2],
    /// Horizontal range (min_x, max_x) in metres.
    pub horizontal_range: [f32; 2],
    /// Altitude range (min_alt, max_alt) in metres.
    pub altitude_range: [f32; 2],
}

impl AtmosphericSection {
    /// Create an ISA standard atmosphere cross-section.
    ///
    /// `nx`: horizontal samples, `n_alt`: altitude samples.
    /// `max_altitude_m`: top of the section.
    ///
    /// If `nx × n_alt` overflows or cannot be allocated, the section is empty
    /// with dimensions `[0, 0]`.
    #[must_use]
    pub fn isa_section(x_range: [f32; 2], nx: usize, max_altitude_m: f32, n_alt: usize) -> Self {
        let mut temperature = Vec::new();
        let mut pressure = Vec::new();
        let fits = nx.checked_mul(n_alt).is_some_and(|count| {
            temperature.try_reserve_exact(count).is_ok()
                && pressure.try_reserve_exact(count).is_ok()
        });
        if !fits {
            tracing::warn!("ISA section {nx} × {n_alt} is too large; returning an empty section");
            return Self {
                temperature: Vec::new(),
                pressure: Vec::new(),
                dimensions: [0, 0],
                horizontal_range: x_range,
                altitude_range: [0.0, max_altitude_m],
            };
        }

        let alt_step = if n_alt > 1 {
            max_altitude_m / (n_alt - 1) as f32
        } else {
            0.0
        };

        for iy in 0..n_alt {
            let alt = iy as f32 * alt_step;
            let t = crate::atmosphere::standard_temperature(alt as f64) as f32;
            let p = crate::atmosphere::standard_pressure(alt as f64) as f32;
            for _ in 0..nx {
                temperature.push(t);
                pressure.push(p);
            }
        }

        Self {
            temperature,
            pressure,
            dimensions: [nx, n_alt],
            horizontal_range: x_range,
            altitude_range: [0.0, max_altitude_m],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloud_field_single_layer() {
        let field = CloudField::single_layer(2000.0, 500.0, 0.7, 3);
        assert_eq!(field.layers.len(), 1);
        assert!((field.layers[0].base_altitude_m - 2000.0).abs() < 0.1);
        assert!((field.layers[0].top_altitude_m - 2500.0).abs() < 0.1);
        assert!((field.layers[0].coverage - 0.7).abs() < 0.01);
    }

    #[test]
    fn cloud_field_coverage_clamps() {
        let field = CloudField::single_layer(1000.0, 200.0, 1.5, 0);
        assert!((field.layers[0].coverage - 1.0).abs() < 0.01);
    }

    #[test]
    fn wind_field_uniform() {
        let field = WindVectorField::uniform_surface(4, 4, [0.0; 3], 1000.0, 5.0, 3.0);
        assert_eq!(field.vectors.len(), 16);
        assert_eq!(field.dimensions, [4, 4, 1]);
        for v in &field.vectors {
            assert_eq!(v[0], 5.0);
            assert_eq!(v[1], 3.0);
            assert_eq!(v[2], 0.0);
        }
        assert!((field.max_speed - (5.0_f32.powi(2) + 3.0_f32.powi(2)).sqrt()).abs() < 0.01);
    }

    #[test]
    fn precipitation_map_uniform() {
        let map = PrecipitationMap::uniform(3, 3, [0.0, 0.0], 500.0, 10.0, 0);
        assert_eq!(map.rates.len(), 9);
        assert_eq!(map.precip_type, 0);
        assert!((map.max_rate - 10.0).abs() < 0.01);
    }

    #[test]
    fn atmospheric_section_isa() {
        let section = AtmosphericSection::isa_section([0.0, 10000.0], 5, 11000.0, 12);
        assert_eq!(section.temperature.len(), 60); // 5 × 12
        assert_eq!(section.pressure.len(), 60);
        // Sea level should be ~288K, ~101325 Pa
        assert!((section.temperature[0] - 288.15).abs() < 0.1);
        assert!((section.pressure[0] - 101325.0).abs() < 1.0);
        // 11km should be much colder
        let top_idx = 11 * 5; // last altitude row
        assert!(section.temperature[top_idx] < 230.0);
    }

    #[test]
    fn atmospheric_section_single_level() {
        let section = AtmosphericSection::isa_section([0.0, 1000.0], 3, 0.0, 1);
        assert_eq!(section.temperature.len(), 3);
    }

    #[test]
    fn cloud_field_negative_thickness() {
        let field = CloudField::single_layer(1000.0, -200.0, 0.5, 0);
        assert_eq!(
            field.layers[0].top_altitude_m,
            field.layers[0].base_altitude_m
        );
    }

    #[test]
    fn cloud_field_optical_depth_uses_clamped_coverage() {
        let field = CloudField::single_layer(1000.0, 200.0, 1.5, 0);
        assert!((field.layers[0].optical_depth - 5.0).abs() < 1e-6);
    }

    #[test]
    fn oversized_containers_are_empty_not_panics() {
        let wind = WindVectorField::uniform_surface(usize::MAX, 2, [0.0; 3], 1.0, 1.0, 0.0);
        assert!(wind.vectors.is_empty());
        assert_eq!(wind.dimensions, [0, 0, 0]);
        let precip = PrecipitationMap::uniform(usize::MAX, 2, [0.0; 2], 1.0, 1.0, 0);
        assert!(precip.rates.is_empty());
        assert_eq!(precip.dimensions, [0, 0]);
        let section = AtmosphericSection::isa_section([0.0, 1.0], usize::MAX, 1000.0, 2);
        assert!(section.temperature.is_empty());
        assert_eq!(section.dimensions, [0, 0]);
    }

    #[test]
    fn precipitation_map_negative_rate_is_zero() {
        let map = PrecipitationMap::uniform(2, 2, [0.0; 2], 1.0, -3.0, 0);
        assert!(map.rates.iter().all(|&r| r == 0.0));
        assert_eq!(map.max_rate, 0.0);
    }

    #[test]
    fn coverage_noise_is_deterministic_bounded_and_centred() {
        let a = CloudCoverageMap::from_noise(64, 64, [0.0; 2], 500.0, 0.5, 4_000.0, 7);
        let b = CloudCoverageMap::from_noise(64, 64, [0.0; 2], 500.0, 0.5, 4_000.0, 7);
        let c = CloudCoverageMap::from_noise(64, 64, [0.0; 2], 500.0, 0.5, 4_000.0, 8);
        assert_eq!(a, b, "same seed, same field");
        assert_ne!(a.coverage, c.coverage, "different seed, different field");
        assert_eq!(a.coverage.len(), 64 * 64);
        assert!(a.coverage.iter().all(|c| (0.0..=1.0).contains(c)));
        let mean = a.coverage.iter().map(|&c| f64::from(c)).sum::<f64>() / 4096.0;
        assert!((mean - 0.5).abs() < 0.1, "mean {mean}");
        let spread = a
            .coverage
            .iter()
            .fold(0.0_f32, |m, &c| m.max((c - 0.5).abs()));
        assert!(spread > 0.1, "field should vary, max deviation {spread}");
    }

    #[test]
    fn coverage_noise_is_spatially_correlated() {
        // Neighbouring cells (1/8 of a patch apart) differ far less than
        // cells several patches apart
        let m = CloudCoverageMap::from_noise(128, 1, [0.0; 2], 500.0, 0.5, 4_000.0, 3);
        let near: f32 = m
            .coverage
            .windows(2)
            .map(|w| (w[0] - w[1]).abs())
            .sum::<f32>()
            / 127.0;
        let far: f32 = (0..96)
            .map(|i| (m.coverage[i] - m.coverage[i + 32]).abs())
            .sum::<f32>()
            / 96.0;
        assert!(near * 2.0 < far, "near {near}, far {far}");
    }

    #[test]
    fn coverage_noise_clear_and_overcast_stay_uniform() {
        let clear = CloudCoverageMap::from_noise(16, 16, [0.0; 2], 500.0, 0.0, 4_000.0, 1);
        assert!(clear.coverage.iter().all(|&c| c == 0.0));
        let overcast = CloudCoverageMap::from_noise(16, 16, [0.0; 2], 500.0, 1.0, 4_000.0, 1);
        assert!(overcast.coverage.iter().all(|&c| c == 1.0));
        let flat = CloudCoverageMap::from_noise(4, 4, [0.0; 2], 500.0, 0.4, 0.0, 1);
        assert!(flat.coverage.iter().all(|&c| c == 0.4));
        let huge = CloudCoverageMap::from_noise(usize::MAX, 2, [0.0; 2], 1.0, 0.5, 1.0, 1);
        assert!(huge.coverage.is_empty() && huge.dimensions == [0, 0]);
    }

    #[test]
    fn turbulence_perturbs_within_intensity() {
        let mut field = WindVectorField::uniform_surface(32, 32, [0.0; 3], 250.0, 10.0, 0.0);
        let base = field.clone();
        field.add_turbulence(0.2, 2_000.0, 42);
        let mut again = base.clone();
        again.add_turbulence(0.2, 2_000.0, 42);
        assert_eq!(field, again, "deterministic per seed");
        let mut moved = 0;
        for (v, b) in field.vectors.iter().zip(&base.vectors) {
            assert!((v[0] - b[0]).abs() <= 2.0 + 1e-4 && (v[1] - b[1]).abs() <= 2.0 + 1e-4);
            if (v[0] - b[0]).abs() > 1e-3 {
                moved += 1;
            }
        }
        assert!(moved > 900, "most cells perturbed, got {moved}");
        let max = field
            .vectors
            .iter()
            .map(|v| v[0].hypot(v[1]))
            .fold(0.0_f32, f32::max);
        assert!((field.max_speed - max).abs() < 1e-5);
        // Mean wind is roughly preserved
        let mean_u = field.vectors.iter().map(|v| v[0]).sum::<f32>() / 1024.0;
        assert!((mean_u - 10.0).abs() < 1.0, "mean u {mean_u}");
    }

    #[test]
    fn turbulence_no_op_cases() {
        let base = WindVectorField::uniform_surface(8, 8, [0.0; 3], 250.0, 5.0, 5.0);
        for (i, l) in [(0.0, 1_000.0), (0.3, 0.0), (f32::NAN, 1_000.0)] {
            let mut f = base.clone();
            f.add_turbulence(i, l, 1);
            assert_eq!(f, base);
        }
        let mut calm = WindVectorField::uniform_surface(8, 8, [0.0; 3], 250.0, 0.0, 0.0);
        calm.add_turbulence(0.5, 1_000.0, 1);
        assert!(
            calm.vectors.iter().all(|v| v[0] == 0.0 && v[1] == 0.0),
            "calm stays calm"
        );
    }

    #[test]
    fn cloud_field_serializes() {
        let field = CloudField::single_layer(3000.0, 1000.0, 0.5, 2);
        let json = serde_json::to_string(&field);
        assert!(json.is_ok());
    }

    #[test]
    fn wind_field_serializes() {
        let field = WindVectorField::uniform_surface(2, 2, [0.0; 3], 100.0, 1.0, 0.0);
        let json = serde_json::to_string(&field);
        assert!(json.is_ok());
    }
}
