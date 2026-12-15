use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn bench_standard_temperature(c: &mut Criterion) {
    c.bench_function("atmosphere/standard_temperature", |b| {
        b.iter(|| badal::atmosphere::standard_temperature(black_box(5000.0)));
    });
}

fn bench_standard_pressure(c: &mut Criterion) {
    c.bench_function("atmosphere/standard_pressure", |b| {
        b.iter(|| badal::atmosphere::standard_pressure(black_box(5000.0)));
    });
}

fn bench_air_density(c: &mut Criterion) {
    c.bench_function("atmosphere/air_density", |b| {
        b.iter(|| badal::atmosphere::air_density(black_box(101_325.0), black_box(288.15)));
    });
}

fn bench_saturation_vp(c: &mut Criterion) {
    c.bench_function("moisture/saturation_vapor_pressure", |b| {
        b.iter(|| badal::moisture::saturation_vapor_pressure(black_box(20.0)));
    });
}

fn bench_dew_point(c: &mut Criterion) {
    c.bench_function("moisture/dew_point", |b| {
        b.iter(|| badal::moisture::dew_point(black_box(20.0), black_box(50.0)));
    });
}

fn bench_heat_index(c: &mut Criterion) {
    c.bench_function("moisture/heat_index", |b| {
        b.iter(|| badal::moisture::heat_index(black_box(35.0), black_box(80.0)));
    });
}

fn bench_wet_bulb(c: &mut Criterion) {
    c.bench_function("moisture/wet_bulb_temperature", |b| {
        b.iter(|| badal::moisture::wet_bulb_temperature(black_box(30.0), black_box(50.0)));
    });
}

fn bench_coriolis(c: &mut Criterion) {
    c.bench_function("wind/coriolis_parameter", |b| {
        b.iter(|| badal::wind::coriolis_parameter(black_box(0.785)));
    });
}

fn bench_wind_chill(c: &mut Criterion) {
    c.bench_function("wind/wind_chill", |b| {
        b.iter(|| badal::wind::wind_chill(black_box(-10.0), black_box(30.0)));
    });
}

fn bench_cloud_base(c: &mut Criterion) {
    c.bench_function("cloud/cloud_base_altitude", |b| {
        b.iter(|| badal::cloud::cloud_base_altitude(black_box(25.0), black_box(15.0)));
    });
}

fn bench_beaufort(c: &mut Criterion) {
    c.bench_function("wind/beaufort_scale", |b| {
        b.iter(|| badal::wind::beaufort_scale(black_box(12.0)));
    });
}

fn bench_barometric_pressure(c: &mut Criterion) {
    c.bench_function("pressure/barometric_pressure", |b| {
        b.iter(|| {
            badal::pressure::barometric_pressure(
                black_box(5000.0),
                black_box(101_325.0),
                black_box(255.0),
            )
        });
    });
}

fn bench_classify_stability(c: &mut Criterion) {
    c.bench_function("stability/classify_stability", |b| {
        b.iter(|| badal::stability::classify_stability(black_box(0.008), black_box(true)));
    });
}

fn bench_cape_simple(c: &mut Criterion) {
    c.bench_function("stability/cape_simple", |b| {
        b.iter(|| {
            badal::stability::cape_simple(black_box(302.0), black_box(300.0), black_box(1000.0))
        });
    });
}

fn bench_rain_rate(c: &mut Criterion) {
    c.bench_function("precipitation/rain_rate", |b| {
        b.iter(|| {
            badal::precipitation::rain_rate(
                black_box(badal::cloud::CloudType::Cumulonimbus),
                black_box(2000.0),
            )
        });
    });
}

fn bench_precipitation_type(c: &mut Criterion) {
    c.bench_function("precipitation/precipitation_type", |b| {
        b.iter(|| {
            badal::precipitation::precipitation_type(
                black_box(badal::cloud::CloudType::Cumulonimbus),
                black_box(20.0),
                black_box(15.0),
                black_box(2000.0),
            )
        });
    });
}

fn bench_freezing_level(c: &mut Criterion) {
    c.bench_function("precipitation/freezing_level", |b| {
        b.iter(|| badal::precipitation::freezing_level(black_box(15.0)));
    });
}

fn bench_solar_zenith(c: &mut Criterion) {
    c.bench_function("radiation/solar_zenith_angle", |b| {
        b.iter(|| {
            badal::radiation::solar_zenith_angle(black_box(0.785), black_box(0.41), black_box(0.0))
        });
    });
}

fn bench_clear_sky_irradiance(c: &mut Criterion) {
    c.bench_function("radiation/clear_sky_irradiance", |b| {
        b.iter(|| badal::radiation::clear_sky_irradiance(black_box(0.5), black_box(0.75)));
    });
}

fn bench_longwave_emission(c: &mut Criterion) {
    c.bench_function("radiation/longwave_emission", |b| {
        b.iter(|| badal::radiation::longwave_emission(black_box(0.95), black_box(288.15)));
    });
}

fn bench_equilibrium_temp(c: &mut Criterion) {
    c.bench_function("radiation/equilibrium_temperature", |b| {
        b.iter(|| badal::radiation::equilibrium_temperature(black_box(1361.0), black_box(0.3)));
    });
}

fn bench_sea_land_breeze(c: &mut Criterion) {
    c.bench_function("mesoscale/sea_land_breeze", |b| {
        b.iter(|| {
            badal::mesoscale::sea_land_breeze(black_box(298.0), black_box(293.0), black_box(1000.0))
        });
    });
}

fn bench_katabatic_wind(c: &mut Criterion) {
    c.bench_function("mesoscale/katabatic_wind", |b| {
        b.iter(|| {
            badal::mesoscale::katabatic_wind(
                black_box(0.175),
                black_box(2000.0),
                black_box(5.0),
                black_box(280.0),
            )
        });
    });
}

fn bench_urban_heat_island(c: &mut Criterion) {
    c.bench_function("mesoscale/urban_heat_island", |b| {
        b.iter(|| {
            badal::mesoscale::urban_heat_island(
                black_box(1_000_000.0),
                black_box(3.0),
                black_box(0.3),
            )
        });
    });
}

fn bench_supercell_composite(c: &mut Criterion) {
    c.bench_function("severe/supercell_composite", |b| {
        b.iter(|| {
            badal::severe::supercell_composite(black_box(2000.0), black_box(25.0), black_box(200.0))
        });
    });
}

fn bench_significant_tornado(c: &mut Criterion) {
    c.bench_function("severe/significant_tornado", |b| {
        b.iter(|| {
            badal::severe::significant_tornado(
                black_box(3000.0),
                black_box(30.0),
                black_box(300.0),
                black_box(800.0),
            )
        });
    });
}

fn bench_derecho_composite(c: &mut Criterion) {
    c.bench_function("severe/derecho_composite", |b| {
        b.iter(|| {
            badal::severe::derecho_composite(black_box(2000.0), black_box(25.0), black_box(20.0))
        });
    });
}

fn bench_standard_pressure_30km(c: &mut Criterion) {
    c.bench_function("atmosphere/standard_pressure_30km", |b| {
        b.iter(|| badal::atmosphere::standard_pressure(black_box(30_000.0)));
    });
}

fn bench_pressure_altitude(c: &mut Criterion) {
    c.bench_function("atmosphere/pressure_altitude", |b| {
        b.iter(|| badal::atmosphere::pressure_altitude(black_box(70_000.0)));
    });
}

fn bench_density_altitude(c: &mut Criterion) {
    c.bench_function("atmosphere/density_altitude", |b| {
        b.iter(|| badal::atmosphere::density_altitude(black_box(95_000.0), black_box(305.0)));
    });
}

fn bench_altimeter_setting(c: &mut Criterion) {
    c.bench_function("pressure/altimeter_setting", |b| {
        b.iter(|| {
            badal::pressure::altimeter_setting(
                black_box(95_000.0),
                black_box(500.0),
                black_box(280.0),
            )
        });
    });
}

fn bench_sea_level_correction(c: &mut Criterion) {
    c.bench_function("pressure/sea_level_correction", |b| {
        b.iter(|| {
            badal::pressure::sea_level_correction(
                black_box(85_000.0),
                black_box(1500.0),
                black_box(283.15),
            )
        });
    });
}

fn bench_heat_index_low_rh(c: &mut Criterion) {
    c.bench_function("moisture/heat_index_low_rh", |b| {
        b.iter(|| badal::moisture::heat_index(black_box(38.0), black_box(8.0)));
    });
}

fn bench_wind_direction(c: &mut Criterion) {
    c.bench_function("wind/wind_direction", |b| {
        b.iter(|| badal::wind::wind_direction(black_box(3.0), black_box(-4.0)));
    });
}

fn bench_moist_lapse_rate(c: &mut Criterion) {
    c.bench_function("stability/moist_adiabatic_lapse_rate", |b| {
        b.iter(|| {
            badal::stability::moist_adiabatic_lapse_rate(black_box(283.15), black_box(85_000.0))
        });
    });
}

fn bench_classify_intensity(c: &mut Criterion) {
    c.bench_function("precipitation/classify_intensity", |b| {
        b.iter(|| badal::precipitation::classify_intensity(black_box(8.0)));
    });
}

fn bench_absorption(c: &mut Criterion) {
    c.bench_function("bridge/absorption_db_km_1khz", |b| {
        b.iter(|| {
            badal::bridge::atmosphere_to_absorption_db_km(
                black_box(20.0),
                black_box(50.0),
                black_box(1000.0),
            )
        });
    });
}

fn bench_rayleigh_scale(c: &mut Criterion) {
    c.bench_function("bridge/rayleigh_scale_10km", |b| {
        b.iter(|| badal::bridge::altitude_to_rayleigh_scale(black_box(10_000.0)));
    });
}

fn bench_radiation_split(c: &mut Criterion) {
    c.bench_function("bridge/cloud_cover_radiation_split", |b| {
        b.iter(|| badal::bridge::cloud_cover_to_radiation_split(black_box(0.4)));
    });
}

#[cfg(feature = "fluids")]
fn bench_apply_coriolis(c: &mut Criterion) {
    let state = badal::atmosphere::AtmosphericState::sea_level();
    let config = badal::coupling::AtmoFlowConfig::default();
    let mut grid = badal::coupling::atmospheric_grid(64, 64, &state, &config).expect("64×64 grid");
    grid.vx.fill(10.0);
    grid.vy.fill(2.0);
    c.bench_function("coupling/apply_coriolis_64x64", |b| {
        b.iter(|| {
            badal::coupling::apply_coriolis(black_box(&mut grid), black_box(0.785), black_box(1.0))
        });
    });
}

#[cfg(feature = "thermo")]
fn bench_penman_monteith(c: &mut Criterion) {
    let state =
        badal::atmosphere::AtmosphericState::new(298.15, 101_325.0, 50.0, 0.0).expect("valid");
    c.bench_function("thermal/penman_monteith_et0", |b| {
        b.iter(|| {
            badal::thermal::penman_monteith_et0(
                black_box(&state),
                black_box(15.0),
                black_box(0.0),
                black_box(2.0),
            )
        });
    });
}

fn bench_standard_density(c: &mut Criterion) {
    c.bench_function("atmosphere/standard_density", |b| {
        b.iter(|| badal::atmosphere::standard_density(black_box(5000.0)));
    });
}

fn bench_derecho_composite_full(c: &mut Criterion) {
    c.bench_function("severe/derecho_composite_full", |b| {
        b.iter(|| {
            badal::severe::derecho_composite_full(
                black_box(1000.0),
                black_box(2500.0),
                black_box(20.0),
                black_box(15.0),
            )
        });
    });
}

fn bench_wind_vector(c: &mut Criterion) {
    c.bench_function("wind/wind_vector", |b| {
        b.iter(|| badal::wind::wind_vector(black_box(12.0), black_box(225.0)));
    });
}

fn bench_geostrophic_wind_vector(c: &mut Criterion) {
    c.bench_function("pressure/geostrophic_wind_vector", |b| {
        b.iter(|| {
            badal::pressure::geostrophic_wind(
                black_box(badal::DVec2::new(0.002, -0.008)),
                black_box(1.1),
                black_box(1e-4),
            )
        });
    });
}

fn bench_lcl_exact(c: &mut Criterion) {
    c.bench_function("cloud/lcl_exact", |b| {
        b.iter(|| {
            badal::cloud::lifting_condensation_level_exact(
                black_box(30.0),
                black_box(20.0),
                black_box(100_000.0),
            )
        });
    });
}

fn bench_moist_adiabat(c: &mut Criterion) {
    c.bench_function("stability/moist_adiabat_1000_500", |b| {
        b.iter(|| {
            badal::stability::moist_adiabat_temperature(
                black_box(293.15),
                black_box(100_000.0),
                black_box(50_000.0),
            )
        });
    });
}

fn bench_parcel_temperature(c: &mut Criterion) {
    c.bench_function("stability/parcel_temperature_500", |b| {
        b.iter(|| {
            badal::stability::parcel_temperature(
                black_box(30.0),
                black_box(20.0),
                black_box(100_000.0),
                black_box(50_000.0),
            )
        });
    });
}

fn bench_sounding_cape_cin(c: &mut Criterion) {
    // 41 levels, 1000 → 200 hPa: ISA-like lapse with a moist surface parcel
    let p: Vec<f64> = (0..=40)
        .map(|i| 100_000.0 - 2_000.0 * f64::from(i))
        .collect();
    let t: Vec<f64> = p
        .iter()
        .map(|&pp| 303.15 * (pp / 100_000.0).powf(0.19))
        .collect();
    c.bench_function("stability/sounding_cape_cin_41", |b| {
        b.iter(|| {
            badal::stability::sounding_cape_cin(black_box(&p), black_box(&t), black_box(295.15))
        });
    });
}

fn bench_wet_bulb_psychrometric(c: &mut Criterion) {
    c.bench_function("moisture/wet_bulb_psychrometric", |b| {
        b.iter(|| {
            badal::moisture::wet_bulb_temperature_psychrometric(
                black_box(30.0),
                black_box(50.0),
                black_box(101_325.0),
            )
        });
    });
}

fn bench_extraterrestrial_radiation(c: &mut Criterion) {
    c.bench_function("radiation/extraterrestrial_radiation_daily", |b| {
        b.iter(|| {
            badal::radiation::extraterrestrial_radiation_daily(black_box(0.785), black_box(172))
        });
    });
}

fn bench_clear_sky_insolation(c: &mut Criterion) {
    c.bench_function("radiation/clear_sky_insolation_daily", |b| {
        b.iter(|| {
            badal::radiation::clear_sky_insolation_daily(
                black_box(0.785),
                black_box(172),
                black_box(0.75),
            )
        });
    });
}

#[cfg(feature = "soorat-compat")]
fn bench_soorat(c: &mut Criterion) {
    use badal::integration::soorat::{CloudCoverageMap, WindVectorField};
    c.bench_function("soorat/cloud_coverage_noise_64x64", |b| {
        b.iter(|| {
            CloudCoverageMap::from_noise(
                64,
                64,
                [0.0; 2],
                500.0,
                black_box(0.5),
                4_000.0,
                black_box(7),
            )
        });
    });
    let base = WindVectorField::uniform_surface(64, 64, [0.0; 3], 250.0, 10.0, 2.0);
    c.bench_function("soorat/wind_turbulence_64x64", |b| {
        b.iter(|| {
            let mut field = base.clone();
            field.add_turbulence(black_box(0.2), 2_000.0, black_box(42));
            field
        });
    });
}

/// Benchmarks for the optional features, run when the feature is enabled.
#[allow(unused_variables)]
fn bench_features(c: &mut Criterion) {
    #[cfg(feature = "fluids")]
    bench_apply_coriolis(c);
    #[cfg(feature = "thermo")]
    bench_penman_monteith(c);
    #[cfg(feature = "soorat-compat")]
    bench_soorat(c);
}

criterion_group!(
    benches,
    bench_standard_temperature,
    bench_standard_pressure,
    bench_air_density,
    bench_saturation_vp,
    bench_dew_point,
    bench_heat_index,
    bench_wet_bulb,
    bench_coriolis,
    bench_wind_chill,
    bench_cloud_base,
    bench_beaufort,
    bench_barometric_pressure,
    bench_classify_stability,
    bench_cape_simple,
    bench_rain_rate,
    bench_precipitation_type,
    bench_freezing_level,
    bench_solar_zenith,
    bench_clear_sky_irradiance,
    bench_longwave_emission,
    bench_equilibrium_temp,
    bench_sea_land_breeze,
    bench_katabatic_wind,
    bench_urban_heat_island,
    bench_supercell_composite,
    bench_significant_tornado,
    bench_derecho_composite,
    bench_standard_pressure_30km,
    bench_pressure_altitude,
    bench_density_altitude,
    bench_altimeter_setting,
    bench_sea_level_correction,
    bench_heat_index_low_rh,
    bench_wind_direction,
    bench_moist_lapse_rate,
    bench_classify_intensity,
    bench_absorption,
    bench_rayleigh_scale,
    bench_radiation_split,
    bench_standard_density,
    bench_derecho_composite_full,
    bench_wind_vector,
    bench_geostrophic_wind_vector,
    bench_lcl_exact,
    bench_moist_adiabat,
    bench_parcel_temperature,
    bench_sounding_cape_cin,
    bench_wet_bulb_psychrometric,
    bench_extraterrestrial_radiation,
    bench_clear_sky_insolation,
    bench_features
);
criterion_main!(benches);
