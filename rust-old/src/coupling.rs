//! Coupling between badal atmospheric state and pravash fluid solvers.
//!
//! Provides initialization, forcing, and conversion functions to drive
//! pravash grid-based Navier-Stokes and shallow water simulations with
//! atmospheric conditions from badal.
//!
//! A pravash grid is 2D, so pick one of two geometries (cells are indexed
//! `y * nx + x` in both):
//!
//! - **Vertical slice** — x horizontal, **+y up**: [`atmospheric_grid`] and
//!   [`grid_config`] for thermal convection. The density field carries the
//!   potential-temperature anomaly θ′ (K) — the departure from the
//!   hydrostatic background, which is not stored, so the column starts
//!   exactly at rest. Buoyancy is Boussinesq, g·θ′/θ_ref along +y: warm
//!   anomalies (a bubble, a heated surface patch) rise, cold ones sink. A
//!   parcel conserves θ′ as it moves, so the background behaves as neutrally
//!   stratified (no restoring force on lifted air). Do not apply
//!   [`apply_coriolis`] or [`apply_pressure_gradient`] to a vertical slice:
//!   they treat `vy` as northward wind.
//! - **Horizontal plane** — **x east, y north**: [`horizontal_grid_config`]
//!   (no buoyancy), a grid from `FluidGrid::new`, and [`apply_coriolis`],
//!   [`apply_pressure_gradient`], [`extract_wind_field`],
//!   [`extract_wind_speed_direction`]. Flood modeling
//!   ([`flood_from_rainfall`], [`add_rainfall`]) is also horizontal.
//!
//! Requires the `fluids` feature.

use crate::atmosphere::{self, AtmosphericState};
use crate::error::{BadalError, Result};
use hisab::DVec2;
use pravash::grid::{BoundaryCondition, FluidGrid, GridConfig};
use pravash::shallow::ShallowWater;

/// Configuration for atmospheric flow simulation on a pravash grid.
#[derive(Debug, Clone, Copy)]
pub struct AtmoFlowConfig {
    /// Grid cell size in meters. Default: 1000.0 (1 km).
    pub cell_size_m: f64,
    /// Simulation timestep in seconds. Default: 1.0.
    pub dt: f64,
    /// Kinematic viscosity (m²/s). Default: 1.5e-5 (air at 20°C).
    pub viscosity: f64,
    /// Vorticity confinement strength ε. Default: 0.0 (off).
    ///
    /// A non-physical detail-preserving term (Fedkiw et al. 2001): pravash
    /// adds ε·dx·(N × ω), which grows vortices at a rate of order ε per
    /// second. At atmospheric cell sizes and 1 s steps the old default of 0.3
    /// overwhelmed buoyancy (a rising warm bubble reversed within ~9 s). Keep
    /// it ≲ 0.05 if you want it for visual swirl.
    pub vorticity_confinement: f64,
    /// Smagorinsky turbulence coefficient. Default: 0.15.
    pub smagorinsky_cs: f64,
}

impl Default for AtmoFlowConfig {
    fn default() -> Self {
        Self {
            cell_size_m: 1000.0,
            dt: 1.0,
            viscosity: 1.5e-5,
            vorticity_confinement: 0.0,
            smagorinsky_cs: 0.15,
        }
    }
}

/// Reference potential temperature θ_ref (K) of a state: its own θ, or its
/// temperature if θ is undefined (zero pressure).
fn reference_theta(state: &AtmosphericState) -> f64 {
    let theta = atmosphere::potential_temperature(state.temperature_k(), state.pressure_pa());
    if theta > 0.0 && theta.is_finite() {
        theta
    } else {
        state.temperature_k()
    }
}

/// Common solver settings shared by both geometries.
fn base_grid_config(config: &AtmoFlowConfig) -> GridConfig {
    let mut gc = GridConfig::default();
    gc.dt = config.dt;
    gc.viscosity = config.viscosity;
    gc.boundary = BoundaryCondition::FreeSlip;
    gc.vorticity_confinement = config.vorticity_confinement;
    gc.use_bfecc = true;
    gc.smagorinsky_cs = config.smagorinsky_cs;
    gc.use_multigrid = true;
    gc
}

/// Create a pravash [`GridConfig`] for a **vertical slice** (+y up) driven by
/// thermal buoyancy, for use with [`atmospheric_grid`].
///
/// Boussinesq buoyancy on the potential-temperature anomaly θ′ held in the
/// density field: dv/dt = g θ′ / θ_ref, i.e. `buoyancy_alpha` = g / θ_ref
/// and `ambient_density` = 0, with θ_ref the state's potential temperature.
/// Warm air rises. (Before 1.1.1 the coefficient was −0.01 on the absolute
/// temperature, so warm air sank and the lapse-rate background drove a
/// spurious circulation.)
#[must_use]
pub fn grid_config(state: &AtmosphericState, config: &AtmoFlowConfig) -> GridConfig {
    let mut gc = base_grid_config(config);
    gc.buoyancy_alpha = atmosphere::G / reference_theta(state);
    gc.ambient_density = 0.0;
    gc
}

/// Create a pravash [`GridConfig`] for a **horizontal plane** (x east,
/// y north): the solver settings of [`grid_config`] with buoyancy off, for
/// use with [`apply_coriolis`] and [`apply_pressure_gradient`].
#[must_use]
pub fn horizontal_grid_config(config: &AtmoFlowConfig) -> GridConfig {
    let mut gc = base_grid_config(config);
    gc.buoyancy_alpha = 0.0;
    gc.ambient_density = 0.0;
    gc
}

/// Create a pravash [`FluidGrid`] as a **vertical slice** (+y up) for
/// thermal convection with [`grid_config`].
///
/// Row `y` is at geopotential altitude `state.altitude_m() + y × cell_size_m`.
/// The density field holds the potential-temperature anomaly θ′ (K) and
/// starts at 0 everywhere, with the velocity at rest: the undisturbed column
/// is in hydrostatic balance and stays at rest. Add θ′ to cells (e.g. +2 K
/// for a thermal) to drive convection. The temperature of a cell at
/// altitude z is approximately T_ISA(z) + θ′ · T_ISA(z) / θ_ISA(z).
///
/// (Before 1.1.1 the field held the absolute ISA temperature, whose vertical
/// profile, read as a buoyancy anomaly, set a column at rest in motion.)
///
/// - `nx`, `ny`: grid dimensions (minimum 4x4)
/// - `_state`: unused since 1.1.1 (the reference θ enters through
///   [`grid_config`]); kept for compatibility
/// - `config`: flow simulation configuration (`cell_size_m`)
pub fn atmospheric_grid(
    nx: usize,
    ny: usize,
    _state: &AtmosphericState,
    config: &AtmoFlowConfig,
) -> Result<FluidGrid> {
    let mut grid = FluidGrid::new(nx, ny, config.cell_size_m).map_err(|e| {
        BadalError::ComputationError(format!("failed to create atmospheric grid: {e}"))
    })?;
    grid.density.fill(0.0);
    Ok(grid)
}

/// Apply Coriolis forcing to a **horizontal-plane** grid's velocity field
/// (`vx` eastward, `vy` northward).
///
/// In the Northern Hemisphere, Coriolis deflects flow to the right:
/// - du/dt = +f × v
/// - dv/dt = -f × u
///
/// Integrated exactly over `dt`: each velocity vector is rotated clockwise
/// (NH) by f·dt, so the speed is conserved at any timestep. (The previous
/// forward-Euler step grew the speed by √(1 + (f·dt)²) per step: +6.6% per
/// hour-long step at 45°N.)
///
/// - `grid`: fluid grid to modify
/// - `latitude_rad`: observer latitude (radians)
/// - `dt`: timestep (seconds)
pub fn apply_coriolis(grid: &mut FluidGrid, latitude_rad: f64, dt: f64) {
    let f = crate::wind::coriolis_parameter(latitude_rad);
    // Clockwise (NH) by f·dt = counter-clockwise by −f·dt
    let rotation = DVec2::from_angle(-f * dt);
    for (u, v) in grid.vx.iter_mut().zip(grid.vy.iter_mut()) {
        let rotated = rotation.rotate(DVec2::new(*u, *v));
        *u = rotated.x;
        *v = rotated.y;
    }
}

/// Apply pressure gradient forcing from a horizontal pressure field to a
/// **horizontal-plane** grid (`vx` eastward, `vy` northward).
///
/// Computes -(1/ρ) × ∇P (central differences) and adds it to the velocity of
/// the interior cells. Not for vertical slices: a vertical pressure gradient
/// is balanced by gravity, which this does not apply.
///
/// - `grid`: fluid grid to modify
/// - `pressure_field`: pressure values per cell (Pa), row-major
/// - `density`: air density (kg/m³)
/// - `dt`: timestep (seconds)
pub fn apply_pressure_gradient(
    grid: &mut FluidGrid,
    pressure_field: &[f64],
    density: f64,
    dt: f64,
) -> Result<()> {
    let nx = grid.nx;
    let ny = grid.ny;
    let n = grid_cells(nx, ny)?;
    if pressure_field.len() != n {
        return Err(BadalError::ComputationError(format!(
            "pressure field size {} != grid size {n}",
            pressure_field.len(),
        )));
    }
    if grid.vx.len() != n || grid.vy.len() != n {
        return Err(BadalError::ComputationError(format!(
            "grid velocity arrays ({}, {}) do not match {nx}×{ny}",
            grid.vx.len(),
            grid.vy.len()
        )));
    }
    if !(density > 0.0 && density.is_finite()) {
        return Err(BadalError::InvalidParameter(format!(
            "density {density} kg/m³ must be positive and finite"
        )));
    }
    let dx = grid.dx;
    let inv_rho_dx = 1.0 / (density * dx);

    for y in 1..ny.saturating_sub(1) {
        for x in 1..nx.saturating_sub(1) {
            let i = y * nx + x;
            let dp_dx = (pressure_field[i + 1] - pressure_field[i - 1]) * 0.5;
            let dp_dy = (pressure_field[i + nx] - pressure_field[i - nx]) * 0.5;
            grid.vx[i] -= dp_dx * inv_rho_dx * dt;
            grid.vy[i] -= dp_dy * inv_rho_dx * dt;
        }
    }
    Ok(())
}

/// Initialize a shallow water simulation for flood modeling from precipitation.
///
/// Creates a flat terrain shallow water grid and adds water from rainfall.
///
/// - `nx`, `ny`: grid dimensions
/// - `cell_size_m`: grid cell size in meters
/// - `rain_rate_mm_hr`: rainfall rate per cell (mm/hr), row-major; negative
///   and NaN rates count as no rain
/// - `duration_hours`: duration of rainfall (finite, ≥ 0)
///
/// # Errors
///
/// [`BadalError::InvalidParameter`] for a negative or non-finite duration,
/// [`BadalError::ComputationError`] if the rain field does not match the grid
/// or pravash rejects the grid.
pub fn flood_from_rainfall(
    nx: usize,
    ny: usize,
    cell_size_m: f64,
    rain_rate_mm_hr: &[f64],
    duration_hours: f64,
) -> Result<ShallowWater> {
    check_duration(duration_hours)?;
    let n = grid_cells(nx, ny)?;
    if rain_rate_mm_hr.len() != n {
        return Err(BadalError::ComputationError(format!(
            "rain field size {} != grid size {n}",
            rain_rate_mm_hr.len(),
        )));
    }
    let mut sw = ShallowWater::new(nx, ny, cell_size_m, 0.0).map_err(|e| {
        BadalError::ComputationError(format!("failed to create shallow water grid: {e}"))
    })?;
    // Convert mm/hr × hours → meters of water
    for (h, &rate) in sw.height.iter_mut().zip(rain_rate_mm_hr.iter()) {
        *h = rate.max(0.0) * duration_hours / 1000.0;
    }
    Ok(sw)
}

/// Add rainfall to an existing shallow water simulation.
///
/// Accumulates water from precipitation rate over a timestep.
///
/// - `sw`: shallow water state to modify
/// - `rain_rate_mm_hr`: rainfall rate per cell (mm/hr), row-major; negative
///   and NaN rates count as no rain
/// - `dt_hours`: timestep duration (hours, finite, ≥ 0)
///
/// # Errors
///
/// [`BadalError::InvalidParameter`] for a negative or non-finite timestep
/// (a negative one used to remove water, down to negative depths);
/// [`BadalError::ComputationError`] if the rain field does not match the grid.
pub fn add_rainfall(sw: &mut ShallowWater, rain_rate_mm_hr: &[f64], dt_hours: f64) -> Result<()> {
    check_duration(dt_hours)?;
    let n = sw.height.len();
    if grid_cells(sw.nx, sw.ny)? != n || sw.ground.len() != n || rain_rate_mm_hr.len() != n {
        return Err(BadalError::ComputationError(format!(
            "rain field size {} != grid size {}",
            rain_rate_mm_hr.len(),
            n
        )));
    }
    // `height` is the water-surface elevation; rain lands on the ground in
    // a dry cell whose surface sits below it.
    for ((h, &ground), &rate) in sw.height.iter_mut().zip(&sw.ground).zip(rain_rate_mm_hr) {
        *h = h.max(ground) + rate.max(0.0) * dt_hours / 1000.0;
    }
    Ok(())
}

/// Number of cells in an `nx` × `ny` grid, or an error if it overflows.
fn grid_cells(nx: usize, ny: usize) -> Result<usize> {
    nx.checked_mul(ny)
        .ok_or_else(|| BadalError::ComputationError(format!("grid {nx}×{ny} overflows usize")))
}

/// A rainfall duration must be finite and non-negative.
fn check_duration(hours: f64) -> Result<()> {
    if hours >= 0.0 && hours.is_finite() {
        Ok(())
    } else {
        Err(BadalError::InvalidParameter(format!(
            "rainfall duration {hours} h must be finite and non-negative"
        )))
    }
}

/// Extract wind field (u, v components in m/s) from a pravash grid.
///
/// Returns `(u_field, v_field)` as flat vectors, row-major.
#[must_use]
pub fn extract_wind_field(grid: &FluidGrid) -> (Vec<f64>, Vec<f64>) {
    (grid.vx.clone(), grid.vy.clone())
}

/// Extract the wind field of a **horizontal-plane** grid as vectors
/// (x east, y north; m/s), row-major.
#[must_use]
pub fn extract_wind_vectors(grid: &FluidGrid) -> Vec<DVec2> {
    grid.vx
        .iter()
        .zip(&grid.vy)
        .map(|(&u, &v)| DVec2::new(u, v))
        .collect()
}

/// Compute wind speed and direction fields from a **horizontal-plane** grid
/// (`vx` eastward, `vy` northward).
///
/// Returns `(speed_ms, direction_deg)` as flat vectors, row-major.
/// Direction follows meteorological convention (degrees, wind FROM; see
/// [`crate::wind::wind_direction`]).
#[must_use]
pub fn extract_wind_speed_direction(grid: &FluidGrid) -> (Vec<f64>, Vec<f64>) {
    grid.vx
        .iter()
        .zip(&grid.vy)
        .map(|(&u, &v)| {
            (
                crate::wind::wind_speed(u, v),
                crate::wind::wind_direction(u, v),
            )
        })
        .unzip()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sea_level() -> AtmosphericState {
        AtmosphericState::sea_level()
    }

    /// A horizontal-plane grid (x east, y north), velocity at rest.
    fn horizontal_grid(n: usize) -> FluidGrid {
        FluidGrid::new(n, n, 1000.0).unwrap()
    }

    fn max_speed(grid: &FluidGrid) -> f64 {
        grid.vx
            .iter()
            .zip(&grid.vy)
            .map(|(u, v)| u.hypot(*v))
            .fold(0.0, f64::max)
    }

    // -- grid_config --

    #[test]
    fn grid_config_creates_valid() {
        let state = sea_level();
        let cfg = grid_config(&state, &AtmoFlowConfig::default());
        assert_eq!(cfg.dt, 1.0);
        assert!(cfg.use_multigrid);
        assert!(cfg.use_bfecc);
    }

    #[test]
    fn grid_config_buoyancy_is_boussinesq() {
        // α = g / θ_ref > 0 (warm rises) on the anomaly, ambient 0.
        // θ_ref at 1013.25 hPa / 288.15 K is 287.07 K (relative to 1000 hPa).
        let state = sea_level();
        let theta = atmosphere::potential_temperature(288.15, 101_325.0);
        assert!((theta - 287.07).abs() < 0.01);
        let cfg = grid_config(&state, &AtmoFlowConfig::default());
        assert_eq!(cfg.ambient_density, 0.0);
        assert!((cfg.buoyancy_alpha - atmosphere::G / theta).abs() < 1e-15);
        assert!(cfg.buoyancy_alpha > 0.0);
    }

    #[test]
    fn horizontal_grid_config_has_no_buoyancy() {
        let cfg = horizontal_grid_config(&AtmoFlowConfig::default());
        assert_eq!(cfg.buoyancy_alpha, 0.0);
        assert_eq!(cfg.dt, 1.0);
        assert!(cfg.use_multigrid);
    }

    // -- atmospheric_grid --

    #[test]
    fn atmospheric_grid_creates_valid() {
        let state = sea_level();
        let grid = atmospheric_grid(16, 16, &state, &AtmoFlowConfig::default()).unwrap();
        assert_eq!(grid.nx, 16);
        assert_eq!(grid.ny, 16);
        // θ′ = 0 and at rest
        assert!(grid.density.iter().all(|&d| d == 0.0));
        assert_eq!(max_speed(&grid), 0.0);
    }

    #[test]
    fn cold_bubble_sinks() {
        let state = sea_level();
        let config = AtmoFlowConfig::default();
        let mut grid = atmospheric_grid(16, 16, &state, &config).unwrap();
        let cfg = grid_config(&state, &config);
        for y in 8..11 {
            for x in 6..10 {
                grid.density[y * 16 + x] -= 2.0;
            }
        }
        for _ in 0..10 {
            grid.step(&cfg).unwrap();
        }
        let centre = grid.vy[9 * 16 + 8];
        assert!(centre < -0.1, "cold bubble must sink, vy = {centre}");
    }

    #[test]
    fn warm_bubble_ascends() {
        // +2 K thermal in a 32 km × 32 km slice, 10 s steps for 10 minutes:
        // g′ ≈ 0.068 m/s², so the anomaly's centroid must climb several cells.
        let state = sea_level();
        let config = AtmoFlowConfig {
            dt: 10.0,
            ..AtmoFlowConfig::default()
        };
        let mut grid = atmospheric_grid(32, 32, &state, &config).unwrap();
        let cfg = grid_config(&state, &config);
        for y in 6..10 {
            for x in 14..18 {
                grid.density[y * 32 + x] += 2.0;
            }
        }
        let centroid = |g: &FluidGrid| {
            let (mut m, mut my) = (0.0, 0.0);
            for (i, &d) in g.density.iter().enumerate() {
                if d > 0.0 {
                    m += d;
                    my += d * (i / 32) as f64;
                }
            }
            my / m
        };
        let start = centroid(&grid);
        for _ in 0..60 {
            grid.step(&cfg).unwrap();
        }
        let end = centroid(&grid);
        assert!(
            end - start > 2.0,
            "centroid rose only {:.2} cells",
            end - start
        );
    }

    #[test]
    fn isa_slice_stays_at_rest() {
        // The height-only background buoyancy is balanced by the projection.
        let state = sea_level();
        let config = AtmoFlowConfig::default();
        let mut grid = atmospheric_grid(16, 16, &state, &config).unwrap();
        let cfg = grid_config(&state, &config);
        for _ in 0..20 {
            grid.step(&cfg).unwrap();
        }
        let v = max_speed(&grid);
        assert!(
            v < 1e-12,
            "column at rest should stay at rest, max |v| = {v}"
        );
    }

    #[test]
    fn warm_bubble_rises() {
        // +2 K θ bubble in the middle of a 16 km × 16 km slice
        let state = sea_level();
        let config = AtmoFlowConfig::default();
        let mut grid = atmospheric_grid(16, 16, &state, &config).unwrap();
        let cfg = grid_config(&state, &config);
        for y in 5..8 {
            for x in 6..10 {
                grid.density[y * 16 + x] += 2.0;
            }
        }
        for _ in 0..10 {
            grid.step(&cfg).unwrap();
        }
        let centre = grid.vy[6 * 16 + 8];
        assert!(centre > 0.1, "warm bubble must rise, vy = {centre}");
    }

    #[test]
    fn atmospheric_grid_too_small_errors() {
        let state = sea_level();
        assert!(atmospheric_grid(2, 2, &state, &AtmoFlowConfig::default()).is_err());
    }

    // -- coriolis --

    #[test]
    fn coriolis_deflects_velocity() {
        let mut grid = horizontal_grid(8);
        // Set uniform eastward wind
        grid.vx.fill(10.0);
        grid.vy.fill(0.0);
        let vy_before = grid.vy[0];
        apply_coriolis(&mut grid, 45.0_f64.to_radians(), 1.0);
        // Coriolis should deflect to the right (negative vy in NH for eastward flow)
        assert!(
            grid.vy[0] < vy_before,
            "Coriolis should deflect eastward wind southward in NH"
        );
    }

    #[test]
    fn coriolis_conserves_speed_and_rotates_by_f_dt() {
        let mut grid = horizontal_grid(8);
        grid.vx.fill(10.0);
        grid.vy.fill(0.0);
        let lat = 45.0_f64.to_radians();
        let f = crate::wind::coriolis_parameter(lat);
        // 24 one-hour steps: forward Euler would have grown the speed ×2.2
        for _ in 0..24 {
            apply_coriolis(&mut grid, lat, 3600.0);
        }
        let speed = grid.vx[0].hypot(grid.vy[0]);
        assert!((speed - 10.0).abs() < 1e-9, "speed drifted to {speed}");
        // Clockwise rotation by f·t (inertial oscillation)
        let angle = (-grid.vy[0]).atan2(grid.vx[0]);
        let expected = (f * 24.0 * 3600.0).rem_euclid(std::f64::consts::TAU);
        let got = angle.rem_euclid(std::f64::consts::TAU);
        assert!(
            (got - expected).abs() < 1e-9,
            "rotated {got} rad, expected {expected}"
        );
    }

    #[test]
    fn coriolis_southern_hemisphere_deflects_left() {
        let mut grid = horizontal_grid(8);
        grid.vx.fill(10.0);
        grid.vy.fill(0.0);
        apply_coriolis(&mut grid, (-45.0_f64).to_radians(), 1.0);
        assert!(grid.vy[0] > 0.0, "eastward flow turns north in the SH");
    }

    // -- pressure gradient --

    #[test]
    fn pressure_gradient_rejects_bad_density() {
        let mut grid = horizontal_grid(8);
        let pfield = vec![101_325.0; 64];
        for rho in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                apply_pressure_gradient(&mut grid, &pfield, rho, 1.0),
                Err(BadalError::InvalidParameter(_))
            ));
        }
    }

    #[test]
    fn pressure_gradient_magnitude() {
        // Uniform 100 Pa per cell (1 km) gradient: a = 0.1 / 1.225 m/s² per second
        let mut grid = horizontal_grid(8);
        let mut pfield = vec![0.0; 64];
        for y in 0..8 {
            for x in 0..8 {
                pfield[y * 8 + x] = 101_325.0 - (x as f64) * 100.0;
            }
        }
        grid.vx.fill(0.0);
        apply_pressure_gradient(&mut grid, &pfield, 1.225, 1.0).unwrap();
        let interior = grid.vx[4 * 8 + 4];
        assert!((interior - 0.1 / 1.225).abs() < 1e-12, "got {interior}");
    }

    #[test]
    fn pressure_gradient_accelerates_flow() {
        let mut grid = horizontal_grid(8);
        let nx = grid.nx;
        let ny = grid.ny;
        // Create east-west pressure gradient (high west, low east)
        let mut pfield = vec![0.0; nx * ny];
        for y in 0..ny {
            for x in 0..nx {
                pfield[y * nx + x] = 101_325.0 - (x as f64) * 100.0;
            }
        }
        let vx_before = grid.vx[grid.nx / 2 + (grid.ny / 2) * grid.nx];
        apply_pressure_gradient(&mut grid, &pfield, 1.225, 1.0).unwrap();
        let vx_after = grid.vx[grid.nx / 2 + (grid.ny / 2) * grid.nx];
        assert!(
            vx_after > vx_before,
            "pressure gradient should accelerate flow from high to low pressure"
        );
    }

    #[test]
    fn pressure_gradient_wrong_size_errors() {
        let mut grid = horizontal_grid(8);
        let pfield = vec![0.0; 10]; // wrong size
        assert!(apply_pressure_gradient(&mut grid, &pfield, 1.225, 1.0).is_err());
    }

    // -- shallow water / flood --

    #[test]
    fn flood_from_rainfall_creates_valid() {
        let rain = vec![10.0; 16]; // 10 mm/hr
        let sw = flood_from_rainfall(4, 4, 100.0, &rain, 2.0).unwrap();
        // 10 mm/hr × 2 hr = 20 mm = 0.02 m
        assert!((sw.height[0] - 0.02).abs() < 1e-6);
    }

    #[test]
    fn flood_wrong_size_errors() {
        let rain = vec![10.0; 10]; // wrong size for 4x4
        assert!(flood_from_rainfall(4, 4, 100.0, &rain, 1.0).is_err());
    }

    #[test]
    fn flood_rejects_bad_duration() {
        let rain = vec![10.0; 16];
        for d in [-1.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                flood_from_rainfall(4, 4, 100.0, &rain, d),
                Err(BadalError::InvalidParameter(_))
            ));
        }
        assert!(flood_from_rainfall(usize::MAX, 2, 100.0, &rain, 1.0).is_err());
    }

    #[test]
    fn add_rainfall_rejects_negative_timestep() {
        let mut sw = ShallowWater::new(4, 4, 100.0, 0.0).unwrap();
        let rain = vec![5.0; 16];
        add_rainfall(&mut sw, &rain, 1.0).unwrap();
        // A negative timestep used to subtract water (to negative depths)
        assert!(add_rainfall(&mut sw, &rain, -2.0).is_err());
        assert!(
            (sw.height[0] - 0.005).abs() < 1e-12,
            "height unchanged on error"
        );
    }

    #[test]
    fn add_rainfall_on_dry_raised_ground() {
        // Surface below a 0.5 m ground (dry cell): rain lands on the ground
        let mut sw = ShallowWater::new(4, 4, 100.0, 0.0).unwrap();
        sw.ground.fill(0.5);
        let rain = vec![10.0; 16];
        add_rainfall(&mut sw, &rain, 1.0).unwrap();
        assert!((sw.height[0] - 0.51).abs() < 1e-12, "got {}", sw.height[0]);
    }

    #[test]
    fn add_rainfall_accumulates() {
        let mut sw = ShallowWater::new(4, 4, 100.0, 0.0).unwrap();
        let rain = vec![5.0; 16]; // 5 mm/hr
        add_rainfall(&mut sw, &rain, 1.0).unwrap();
        // 5 mm/hr × 1 hr = 5 mm = 0.005 m
        assert!((sw.height[0] - 0.005).abs() < 1e-6);
        // Add more
        add_rainfall(&mut sw, &rain, 1.0).unwrap();
        assert!((sw.height[0] - 0.01).abs() < 1e-6);
    }

    // -- wind extraction --

    #[test]
    fn extract_wind_vectors_matches_components() {
        let mut grid = horizontal_grid(8);
        grid.vx.fill(3.0);
        grid.vy.fill(-4.0);
        let v = extract_wind_vectors(&grid);
        assert_eq!(v.len(), 64);
        assert!(v.iter().all(|w| *w == DVec2::new(3.0, -4.0)));
    }

    #[test]
    fn extract_wind_field_returns_correct_size() {
        let grid = horizontal_grid(8);
        let (u, v) = extract_wind_field(&grid);
        assert_eq!(u.len(), 64);
        assert_eq!(v.len(), 64);
    }

    #[test]
    fn extract_wind_speed_direction_works() {
        let mut grid = horizontal_grid(8);
        grid.vx.fill(5.0); // eastward
        grid.vy.fill(0.0);
        let (speed, dir) = extract_wind_speed_direction(&grid);
        assert!((speed[0] - 5.0).abs() < f64::EPSILON);
        // Eastward flow = wind FROM west = 270°
        assert!((dir[0] - 270.0).abs() < 1.0);
    }
}
