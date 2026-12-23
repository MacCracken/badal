// Badal 1.1.1 on the arguments that scripts/oracle/truth.cpp drew: arguments.bin -> answers.bin, as scripts/oracle/run.cyr.
use badal::{atmosphere::*, bridge::*, cloud::*, coupling::*, integration::soorat::*, mesoscale::*, moisture::*, precipitation::*, pressure::*,
    radiation::*, severe::*, stability::*, thermal::*, wind::*, BadalError, DVec2};
type Out = Result<Vec<u64>, i64>;
fn code(e: BadalError) -> i64 {
    match e {
        BadalError::InvalidTemperature(_) => 1, BadalError::InvalidPressure(_) => 2, BadalError::InvalidHumidity(_) => 3,
        BadalError::InvalidAltitude(_) => 4, BadalError::ComputationError(_) => 5, BadalError::InvalidParameter(_) => 6, _ => 99,
    }
}
fn f(x: f64) -> Out { Ok(vec![x.to_bits()]) }
fn fs(x: &[f64]) -> Out { Ok(x.iter().map(|v| v.to_bits()).collect()) }
fn f32s(x: &[f32]) -> Out { Ok(x.iter().map(|v| v.to_bits() as u64).collect()) }
fn n(x: i64) -> Out { Ok(vec![x as u64]) }
fn r(x: Result<f64, BadalError>) -> Out { x.map_err(code).and_then(f) }
fn cloud(k: f64) -> CloudType {
    use CloudType::*;
    [Cumulus, Stratus, Cirrus, Cumulonimbus, Stratocumulus, Altostratus, Altocumulus, Nimbostratus, Cirrostratus, Cirrocumulus][k as usize]
}
fn state(a: &[f64]) -> Result<AtmosphericState, i64> { AtmosphericState::new(a[0], a[1], a[2], 0.0).map_err(code) }
fn call(name: &str, a: &[f64]) -> Option<Out> {
    let w = |k: usize| a[k] as i64;
    let s = |k: usize| a[k] as f32;
    Some(match name {
        "badal_standard_temperature" => f(standard_temperature(a[0])),
        "badal_standard_pressure" => f(standard_pressure(a[0])),
        "badal_standard_density" => f(standard_density(a[0])),
        "badal_geopotential_altitude" => f(geopotential_altitude(a[0])),
        "badal_geometric_altitude" => f(geometric_altitude(a[0])),
        "badal_air_density" => f(air_density(a[0], a[1])),
        "badal_virtual_temperature" => f(virtual_temperature(a[0], a[1])),
        "badal_potential_temperature" => f(potential_temperature(a[0], a[1])),
        "badal_pressure_altitude" => f(pressure_altitude(a[0])),
        "badal_density_altitude" => f(density_altitude(a[0], a[1])),
        "badal_atmospheric_state_new" => AtmosphericState::new(a[0], a[1], a[2], a[3]).map_err(code).and_then(|x| fs(&[x.density(), x.temperature_celsius()])),
        "badal_barometric_pressure" => f(barometric_pressure(a[0], a[1], a[2])),
        "badal_pressure_gradient_force" => f(pressure_gradient_force(a[0], a[1])),
        "badal_geostrophic_wind_speed" => f(geostrophic_wind_speed(a[0], a[1], a[2])),
        "badal_geostrophic_wind" => { let v = geostrophic_wind(DVec2::new(a[0], a[1]), a[2], a[3]); fs(&[v.x, v.y]) }
        "badal_sea_level_correction" => f(sea_level_correction(a[0], a[1], a[2])),
        "badal_altimeter_setting" => f(altimeter_setting(a[0], a[1], a[2])),
        "badal_saturation_vapor_pressure" => f(saturation_vapor_pressure(a[0])),
        "badal_dew_point" => match dew_point(a[0], a[1]) { Some(x) => Ok(vec![1, x.to_bits()]), None => Ok(vec![0]) },
        "badal_mixing_ratio" => f(mixing_ratio(a[0], a[1])),
        "badal_relative_humidity" => f(relative_humidity(a[0], a[1])),
        "badal_specific_humidity" => f(specific_humidity(a[0], a[1])),
        "badal_heat_index" => f(heat_index(a[0], a[1])),
        "badal_wet_bulb_temperature" => f(wet_bulb_temperature(a[0], a[1])),
        "badal_coriolis_parameter" => f(coriolis_parameter(a[0])),
        "badal_wind_chill" => f(wind_chill(a[0], a[1])),
        "badal_beaufort_scale" => n(beaufort_scale(a[0]) as i64),
        "badal_thermal_wind_shear" => f(thermal_wind_shear(a[0], a[1])),
        "badal_wind_direction" => f(wind_direction(a[0], a[1])),
        "badal_wind_vector" => { let v = wind_vector(a[0], a[1]); fs(&[v.x, v.y]) }
        "badal_thermal_wind" => { let v = thermal_wind(DVec2::new(a[0], a[1]), a[2], a[3]); fs(&[v.x, v.y]) }
        "badal_wind_speed" => f(wind_speed(a[0], a[1])),
        "badal_log_wind_profile" => f(log_wind_profile(a[0], a[1], a[2], a[3])),
        "badal_cloud_base_altitude" => f(cloud_base_altitude(a[0], a[1])),
        "badal_rain_rate" => f(rain_rate(cloud(a[0]), a[1])),
        "badal_precipitation_type" => n(precipitation_type(cloud(a[0]), a[1], a[2], a[3]) as i64),
        "badal_classify_intensity" => n(classify_intensity(a[0]) as i64),
        "badal_accumulation" => f(accumulation(a[0], a[1])),
        "badal_snow_accumulation" => f(snow_accumulation(a[0], a[1])),
        "badal_freezing_level" => f(freezing_level(a[0])),
        "badal_sounding_cape_cin" => {
            let k = a[0] as usize;
            match sounding_cape_cin(&a[2..2 + k], &a[15..15 + k], a[1]) {
                Err(e) => Err(code(e)),
                Ok(c) => {
                    let has = c.lfc_pressure_pa.is_some() as u64 + 2 * c.el_pressure_pa.is_some() as u64;
                    Ok(vec![c.cape.to_bits(), c.cin.to_bits(), c.lfc_pressure_pa.unwrap_or(0.0).to_bits(), c.el_pressure_pa.unwrap_or(0.0).to_bits(), has])
                }
            }
        }
        "badal_lifting_condensation_level_exact" | "badal_lcl_near_saturation" =>
            lifting_condensation_level_exact(a[0], a[1], a[2]).map_err(code).and_then(|l| fs(&[l.pressure_pa, l.temperature_k, l.height_m])),
        "badal_wet_bulb_temperature_psychrometric" | "badal_wet_bulb_near_saturation" => r(wet_bulb_temperature_psychrometric(a[0], a[1], a[2])),
        "badal_moist_adiabatic_lapse_rate" => f(moist_adiabatic_lapse_rate(a[0], a[1])),
        "badal_moist_adiabat_temperature" => r(moist_adiabat_temperature(a[0], a[1], a[2])),
        "badal_parcel_temperature" => r(parcel_temperature(a[0], a[1], a[2], a[3])),
        "badal_lifted_index_from_surface" => r(lifted_index_from_surface(a[0], a[1], a[2], a[3])),
        "badal_classify_stability" => n(classify_stability(a[0], a[1] != 0.0) as i64),
        "badal_cape_simple" => f(cape_simple(a[0], a[1], a[2])),
        "badal_cin_simple" => f(cin_simple(a[0], a[1], a[2])),
        "badal_lifted_index" => f(lifted_index(a[0], a[1])),
        "badal_k_index" => f(k_index(a[0], a[1], a[2], a[3], a[4])),
        "badal_total_totals" => f(total_totals(a[0], a[1], a[2])),
        "badal_brunt_vaisala_squared" => f(brunt_vaisala_squared(a[0], a[1])),
        "badal_solar_zenith_angle" | "badal_solar_zenith_angle_overhead" => f(solar_zenith_angle(a[0], a[1], a[2])),
        "badal_solar_declination" => f(solar_declination(w(0) as u16)),
        "badal_hour_angle" => f(hour_angle(a[0])),
        "badal_day_length" => f(day_length(a[0], a[1])),
        "badal_sunrise_sunset" | "badal_sunrise_sunset_grazing" => { let (u, d) = sunrise_sunset(a[0], a[1]); fs(&[u, d]) }
        "badal_clear_sky_irradiance" => f(clear_sky_irradiance(a[0], a[1])),
        "badal_cloud_attenuated_irradiance" => f(cloud_attenuated_irradiance(a[0], a[1])),
        "badal_longwave_emission" => f(longwave_emission(a[0], a[1])),
        "badal_net_radiation" => f(net_radiation(a[0], a[1], a[2], a[3])),
        "badal_diurnal_temperature_range" => f(diurnal_temperature_range(a[0], a[1])),
        "badal_equilibrium_temperature" => f(equilibrium_temperature(a[0], a[1])),
        "badal_extraterrestrial_radiation_daily" => f(extraterrestrial_radiation_daily(a[0], w(1) as u16)),
        "badal_air_mass" => f(air_mass(a[0])),
        "badal_clear_sky_insolation_daily" => f(clear_sky_insolation_daily(a[0], w(1) as u16, a[2])),
        "badal_sea_land_breeze" => f(sea_land_breeze(a[0], a[1], a[2])),
        "badal_sea_breeze_penetration_km" => f(sea_breeze_penetration_km(a[0], a[1])),
        "badal_katabatic_wind" => f(katabatic_wind(a[0], a[1], a[2], a[3])),
        "badal_valley_wind_phase" => f(valley_wind_phase(a[0])),
        "badal_urban_heat_island" => f(urban_heat_island(a[0], a[1], a[2])),
        "badal_canyon_temperature_excess" => f(canyon_temperature_excess(a[0], a[1])),
        "badal_supercell_composite" => f(supercell_composite(a[0], a[1], a[2])),
        "badal_significant_tornado" => f(significant_tornado(a[0], a[1], a[2], a[3])),
        "badal_derecho_composite" => f(derecho_composite(a[0], a[1], a[2])),
        "badal_derecho_composite_full" => f(derecho_composite_full(a[0], a[1], a[2], a[3])),
        "badal_bulk_richardson_number" => f(bulk_richardson_number(a[0], a[1])),
        "badal_energy_helicity_index" => f(energy_helicity_index(a[0], a[1])),
        "badal_classify_threat" => n(classify_threat(a[0], a[1]) as i64),
        "badal_altitude_to_isa" => { let (x, t, p) = altitude_to_isa(a[0]); fs(&[x, t, p]) }
        "badal_altitude_to_viscosity" => f(altitude_to_viscosity(a[0])),
        "badal_atmosphere_to_speed_of_sound" => f(atmosphere_to_speed_of_sound(a[0], a[1])),
        "badal_atmosphere_to_absorption_db_km" => f(atmosphere_to_absorption_db_km(a[0], a[1], a[2])),
        "badal_altitude_to_rayleigh_scale" => f(altitude_to_rayleigh_scale(a[0])),
        "badal_cloud_cover_to_radiation_split" => { let (x, y) = cloud_cover_to_radiation_split(a[0]); fs(&[x, y]) }
        "badal_atmosphere_to_growing_conditions" => { let (x, y, z) = atmosphere_to_growing_conditions(a[0], a[1], a[2]); fs(&[x, y, z]) }
        "badal_frost_risk" => f(frost_risk(a[0], w(1) as u16)),
        "badal_cloud_coverage_map_from_noise" => f32s(&CloudCoverageMap::from_noise(3, 2, [s(0), s(1)], s(2), s(3), s(4), w(5) as u64).coverage[..5]),
        "badal_wind_vector_field_add_turbulence" => {
            let mut x = WindVectorField::uniform_surface(2, 2, [s(0), s(1), 0.0], s(2), s(3), s(4));
            x.dimensions = [2, 1, 2];
            for v in &mut x.vectors { v[2] = s(5); }
            x.add_turbulence(s(6), s(7), w(8) as u64);
            f32s(&[x.vectors[0][0], x.vectors[0][1], x.vectors[3][0], x.vectors[3][1], x.max_speed])
        }
        "badal_wind_vector_field_uniform_surface" => f32s(&[WindVectorField::uniform_surface(1, 1, [0.0; 3], 1.0, s(0), s(1)).max_speed]),
        "badal_atmospheric_section_isa" => {
            let k = w(1) as usize;
            let x = AtmosphericSection::isa_section([0.0, 1.0], 1, s(0), k);
            let next = (k > 1) as usize;
            f32s(&[x.temperature[next], x.pressure[next], x.temperature[k - 1], x.pressure[k - 1]])
        }
        "badal_cloud_field_single_layer" => { let l = CloudField::single_layer(s(0), s(1), s(2), 1).layers[0]; f32s(&[l.top_altitude_m, l.coverage, l.optical_depth]) }
        "badal_surface_energy_balance" => { let b = surface_energy_balance(a[0], a[1], a[2]); fs(&[b.ground_heat_flux, b.sensible_heat_flux, b.latent_heat_flux, b.residual]) }
        "badal_penman_monteith_et0" => state(a).and_then(|x| f(penman_monteith_et0(&x, a[3], a[4], a[5]))),
        "badal_open_water_evaporation" => state(a).and_then(|x| f(open_water_evaporation(&x, a[3]))),
        "badal_sensible_heat_flux" => f(sensible_heat_flux(a[0], a[1], a[2], a[3])),
        "badal_latent_heat_flux" => state(a).and_then(|x| f(latent_heat_flux(&x, a[3], a[4], a[5]))),
        "badal_ground_heat_flux" => { let mut m = ushma::material::CONCRETE; m.conductivity = a[3]; r(ground_heat_flux(a[0], a[1], a[2], &m)) }
        "badal_radiative_cooling" => r(radiative_cooling(a[0], a[1], a[2])),
        "badal_air_thermal_diffusivity" => f(air_thermal_diffusivity(a[0])),
        "badal_atmospheric_htc" => f(atmospheric_htc(a[0], a[1])),
        "badal_grid_config" => AtmosphericState::new(a[0], a[1], 50.0, 0.0).map_err(code).and_then(|x| f(grid_config(&x, &AtmoFlowConfig::default()).buoyancy_alpha)),
        "badal_apply_coriolis" => {
            let mut g = pravash::grid::FluidGrid::new(4, 4, 1000.0).unwrap();
            g.vx[5] = a[2]; g.vy[5] = a[3];
            apply_coriolis(&mut g, a[0], a[1]);
            fs(&[g.vx[5], g.vy[5]])
        }
        "badal_apply_pressure_gradient" => {
            let mut g = pravash::grid::FluidGrid::new(4, 4, a[5]).unwrap();
            let mut p = [0.0; 16];
            p[4] = a[0]; p[6] = a[1]; p[1] = a[2]; p[9] = a[3];
            g.vx[5] = a[7]; g.vy[5] = a[8];
            match apply_pressure_gradient(&mut g, &p, a[4], a[6]) { Ok(()) => fs(&[g.vx[5], g.vy[5]]), Err(e) => Err(code(e)) }
        }
        "badal_flood_from_rainfall" => match flood_from_rainfall(3, 3, 100.0, &[a[0]; 9], a[1]) { Ok(x) => f(x.height[4]), Err(e) => Err(code(e)) },
        "badal_add_rainfall" => {
            let mut x = pravash::shallow::ShallowWater::new(3, 3, 100.0, 0.0).unwrap();
            x.height[4] = a[2]; x.ground[4] = a[3];
            match add_rainfall(&mut x, &[a[0]; 9], a[1]) { Ok(()) => f(x.height[4]), Err(e) => Err(code(e)) }
        }
        _ => return None,
    })
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let b = std::fs::read("arguments.bin").unwrap();
    let words: Vec<u64> = b.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let mut args = Vec::new();
    let mut answers: Vec<u64> = Vec::new();
    for row in words.chunks(34) {
        let name: Vec<u8> = row[..6].iter().flat_map(|w| w.to_le_bytes()).take_while(|c| *c != 0).collect();
        let name = String::from_utf8(name).unwrap();
        let a: Vec<f64> = row[6..].iter().map(|w| f64::from_bits(*w)).collect();
        let got = std::panic::catch_unwind(|| call(&name, &a)).unwrap_or(Some(Err(900)));
        let Some(got) = got else { continue };
        args.extend_from_slice(row);
        let (c, v) = match got { Ok(v) => (0, v), Err(c) => (c, vec![]) };
        let mut out = [0u64; 6];
        out[0] = c as u64;
        for (k, x) in v.iter().enumerate() { out[k + 1] = *x; }
        answers.extend_from_slice(&out);
    }
    let put = |p: &str, w: &[u64]| std::fs::write(p, w.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    put("asked.bin", &args);
    put("answers.bin", &answers);
    println!("{} rows", answers.len() / 6);
}
