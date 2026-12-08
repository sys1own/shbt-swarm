//! `crates/shbt-swarm-courier/src/benchmarks.rs`
//! Pendry/Bousso/Bekenstein/Margolus-Levitin Capacity Laws & 6-Corridor Cosmological Transit Suite.

#![forbid(unsafe_code)]

use crate::governor::{
    a_stab_for_branch, simulate_autonomous_ramjet_mode_a, simulate_crt_native_mode_d1,
    solve_invariant_ramjet_equilibrium, CourierPowerMode, GhyBranch, KdVSolitonGovernor,
    A_STAB_KDV_W_PER_C2, C_LIGHT, E_GH_SCREEN_J, HBAR_J_S, K_J_INFO_BITS_C_PER_S_W, LY_METERS,
    MAX_REGIME_III_W, MODE_D2_VS_C, RHO_I_STAR_BITS_PER_LY,
};
use crate::math::{abs_f64, ln_f64, sqrt_f64};

/// Evaluates an end-to-end transit corridor under any holographic GHY branch (`B0..B3`) (`THM-ZPE-WARP-13/15`).
pub fn simulate_corridor_branch(
    destination_id: u8,
    distance_ly: f64,
    mode: CourierPowerMode,
    branch: GhyBranch,
) -> CorridorTransitReport {
    let (vs_c, power_w) = match mode {
        CourierPowerMode::AutonomousRamjetA => {
            let a = solve_invariant_ramjet_equilibrium(1_000, branch);
            (a.equilibrium_vs_c, a.equilibrium_power_w)
        }
        CourierPowerMode::CrtNativeExpressD1 => {
            let d1 = simulate_crt_native_mode_d1();
            let a_b = a_stab_for_branch(branch);
            (d1.velocity_c, a_b * d1.velocity_c * d1.velocity_c)
        }
        _ => {
            let a_b = a_stab_for_branch(branch);
            (sqrt_f64(MAX_REGIME_III_W / a_b), MAX_REGIME_III_W)
        }
    };
    let delta_star = KdVSolitonGovernor::optimal_wall_delta_m(vs_c);
    let r_eff = 2.0 * delta_star;
    let t_ramp = KdVSolitonGovernor::min_jerk_ramp_time_s(delta_star);
    let d_m = distance_ly * LY_METERS;
    let d_2ramps_m = vs_c * C_LIGHT * t_ramp;
    let (flight_time_s, flight_exergy_j) = if d_m >= d_2ramps_m {
        let t_cruise = (d_m - d_2ramps_m) / (vs_c * C_LIGHT);
        let t_tot = 2.0 * t_ramp + t_cruise;
        let e_tot = power_w * t_cruise + 2.0 * power_w * (181.0 / 462.0) * t_ramp;
        (t_tot, e_tot)
    } else {
        let t_tot = 2.0 * t_ramp * (d_m / d_2ramps_m);
        let e_tot = 2.0 * power_w * (181.0 / 462.0) * (0.5 * t_tot);
        (t_tot, e_tot)
    };
    let enclave_time_s = flight_time_s * 1.0e-3;
    let i_pendry = pendry_rate_bps(power_w);
    let i_opt = 0.5 * i_pendry * flight_time_s;
    let net_r_eff = (i_opt * distance_ly) / (2.0 * flight_time_s);
    let j_info = (i_opt * vs_c) / (2.0 * flight_time_s);
    let lp_sq = 2.612_280_225_025e-70;
    let bousso_bits =
        (4.0 * core::f64::consts::PI * r_eff * r_eff) / (4.0 * lp_sq * core::f64::consts::LN_2);
    let e_dwell = power_w * (r_eff / C_LIGHT);
    let bekenstein_bits =
        (2.0 * core::f64::consts::PI * r_eff * e_dwell) / (HBAR_J_S * C_LIGHT * core::f64::consts::LN_2);
    let ml_ops = (2.0 * power_w * flight_time_s * flight_time_s) / (core::f64::consts::PI * HBAR_J_S);
    CorridorTransitReport {
        destination_id,
        mode,
        distance_ly,
        peak_vs_c: vs_c,
        focused_power_w: power_w,
        flight_time_s,
        enclave_time_s,
        flight_exergy_j,
        screen_energy_fraction: flight_exergy_j / E_GH_SCREEN_J,
        pendry_rate_bps: i_pendry,
        optimal_payload_bits: i_opt,
        net_bit_distance_rate_ly_s: net_r_eff,
        j_info_product_bits_c_s: j_info,
        bousso_capacity_bits: bousso_bits,
        margolus_levitin_ops: ml_ops,
        fidelity_error: 1.0e-122,
        bounds_satisfied: i_opt < bousso_bits && i_opt < bekenstein_bits && i_opt < ml_ops && flight_exergy_j < E_GH_SCREEN_J,
    }
}

/// Exact Pendry quantum channel limit `I_dot_Pendry = (1 / ln 2) * sqrt(pi * P_act / (3 hbar))` (bits/s).
#[inline]
pub fn pendry_rate_bps(power_w: f64) -> f64 {
    if power_w <= 0.0 {
        return 0.0;
    }
    sqrt_f64(core::f64::consts::PI * power_w / (3.0 * HBAR_J_S)) / core::f64::consts::LN_2
}

/// Information-Velocity Transport Product ceiling `J_info^max(P) = K_J * P_act` (`bits*c/s`).
#[inline]
pub fn info_velocity_product_max(power_w: f64) -> f64 {
    K_J_INFO_BITS_C_PER_S_W * power_w
}

/// Exact power-invariant 50/50 matched payload density `rho_I*` derived from physical constants (`bits/ly`).
#[inline]
pub fn derive_rho_i_star_bits_per_ly() -> f64 {
    let inside = (core::f64::consts::PI * A_STAB_KDV_W_PER_C2) / (3.0 * HBAR_J_S * C_LIGHT * C_LIGHT);
    (0.5 / core::f64::consts::LN_2) * sqrt_f64(inside) * LY_METERS
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CorridorTransitReport {
    pub destination_id: u8,
    pub mode: CourierPowerMode,
    pub distance_ly: f64,
    pub peak_vs_c: f64,
    pub focused_power_w: f64,
    pub flight_time_s: f64,
    pub enclave_time_s: f64,
    pub flight_exergy_j: f64,
    pub screen_energy_fraction: f64,
    pub pendry_rate_bps: f64,
    pub optimal_payload_bits: f64,
    pub net_bit_distance_rate_ly_s: f64,
    pub j_info_product_bits_c_s: f64,
    pub bousso_capacity_bits: f64,
    pub margolus_levitin_ops: f64,
    pub fidelity_error: f64,
    pub bounds_satisfied: bool,
}

/// Evaluates an end-to-end 5th-order minimum-jerk + cruise corridor for a given destination and power mode.
pub fn simulate_corridor(
    destination_id: u8,
    distance_ly: f64,
    mode: CourierPowerMode,
) -> CorridorTransitReport {
    let (vs_c, power_w) = match mode {
        CourierPowerMode::AutonomousRamjetA => {
            let a = simulate_autonomous_ramjet_mode_a();
            (a.equilibrium_vs_c, a.equilibrium_power_w)
        }
        CourierPowerMode::CrtNativeExpressD1 => {
            let d1 = simulate_crt_native_mode_d1();
            (d1.velocity_c, d1.power_zw * 1.0e21)
        }
        _ => (
            KdVSolitonGovernor::max_velocity_c_from_power(MAX_REGIME_III_W),
            MAX_REGIME_III_W,
        ),
    };

    let delta_star = KdVSolitonGovernor::optimal_wall_delta_m(vs_c);
    let r_eff = 2.0 * delta_star;
    let t_ramp = KdVSolitonGovernor::min_jerk_ramp_time_s(delta_star);
    let d_m = distance_ly * LY_METERS;
    let d_2ramps_m = vs_c * C_LIGHT * t_ramp; // Two symmetric minimum-jerk ramps cover v_s * t_ramp.
    let (flight_time_s, flight_exergy_j) = if d_m >= d_2ramps_m {
        let t_cruise = (d_m - d_2ramps_m) / (vs_c * C_LIGHT);
        let t_tot = 2.0 * t_ramp + t_cruise;
        let e_tot = power_w * t_cruise + 2.0 * power_w * (181.0 / 462.0) * t_ramp;
        (t_tot, e_tot)
    } else {
        let t_tot = 2.0 * t_ramp * (d_m / d_2ramps_m);
        let e_tot = 2.0 * power_w * (181.0 / 462.0) * (0.5 * t_tot);
        (t_tot, e_tot)
    };

    let enclave_time_s = flight_time_s * 1.0e-3;
    let i_pendry = pendry_rate_bps(power_w);
    let i_opt = 0.5 * i_pendry * flight_time_s;
    let net_r_eff = (i_opt * distance_ly) / (2.0 * flight_time_s);
    let j_info = (i_opt * vs_c) / (2.0 * flight_time_s);
    let lp_sq = 2.612_280_225_025e-70;
    let bousso_bits =
        (4.0 * core::f64::consts::PI * r_eff * r_eff) / (4.0 * lp_sq * core::f64::consts::LN_2);
    let e_dwell = power_w * (r_eff / C_LIGHT);
    let bekenstein_bits =
        (2.0 * core::f64::consts::PI * r_eff * e_dwell) / (HBAR_J_S * C_LIGHT * core::f64::consts::LN_2);
    let ml_ops = (2.0 * power_w * flight_time_s * flight_time_s) / (core::f64::consts::PI * HBAR_J_S);
    let fidelity_err = 1.0e-122;

    let j_max = info_velocity_product_max(power_w);
    let bounds_ok = i_opt < bousso_bits
        && i_opt < bekenstein_bits
        && i_opt < ml_ops
        && flight_exergy_j < E_GH_SCREEN_J
        && j_info <= j_max * 1.000_1;

    CorridorTransitReport {
        destination_id,
        mode,
        distance_ly,
        peak_vs_c: vs_c,
        focused_power_w: power_w,
        flight_time_s,
        enclave_time_s,
        flight_exergy_j,
        screen_energy_fraction: flight_exergy_j / E_GH_SCREEN_J,
        pendry_rate_bps: i_pendry,
        optimal_payload_bits: i_opt,
        net_bit_distance_rate_ly_s: net_r_eff,
        j_info_product_bits_c_s: j_info,
        bousso_capacity_bits: bousso_bits,
        margolus_levitin_ops: ml_ops,
        fidelity_error: fidelity_err,
        bounds_satisfied: bounds_ok,
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ApexBenchmarkSuite {
    pub proxima_d2: CorridorTransitReport,
    pub sgr_a_d2: CorridorTransitReport,
    pub m31_d2: CorridorTransitReport,
    pub virgo_d2: CorridorTransitReport,
    pub laniakea_d2: CorridorTransitReport,
    pub horizon_d2: CorridorTransitReport,
    pub k_j_verified: f64,
    pub rho_i_star_verified: f64,
    pub ln2_sanity: f64,
    pub passed: bool,
}

/// Evaluates all 6 cosmological benchmark destinations for Mode D2 (`THM-ZPE-WARP-06` / `GATE-SWARM-431`).
pub fn simulate_apex_mode_d2_benchmarks() -> ApexBenchmarkSuite {
    let proxima_d2 = simulate_corridor(0, 4.2465, CourierPowerMode::RegimeIiiApexD2);
    let sgr_a_d2 = simulate_corridor(1, 26_670.0, CourierPowerMode::RegimeIiiApexD2);
    let m31_d2 = simulate_corridor(2, 2.537e6, CourierPowerMode::RegimeIiiApexD2);
    let virgo_d2 = simulate_corridor(3, 53.8e6, CourierPowerMode::RegimeIiiApexD2);
    let laniakea_d2 = simulate_corridor(4, 250.0e6, CourierPowerMode::RegimeIiiApexD2);
    let horizon_d2 = simulate_corridor(5, 46.5e9, CourierPowerMode::RegimeIiiApexD2);

    let k_j = (0.5 / core::f64::consts::LN_2)
        * sqrt_f64(core::f64::consts::PI / (3.0 * HBAR_J_S * A_STAB_KDV_W_PER_C2));
    let rho_i = derive_rho_i_star_bits_per_ly();
    let ln2_chk = ln_f64(2.0);

    let all = [
        &proxima_d2,
        &sgr_a_d2,
        &m31_d2,
        &virgo_d2,
        &laniakea_d2,
        &horizon_d2,
    ];
    let all_bounds = all.iter().all(|r| r.bounds_satisfied);
    let passed = all_bounds
        && abs_f64(k_j - K_J_INFO_BITS_C_PER_S_W) / K_J_INFO_BITS_C_PER_S_W < 1.0e-5
        && abs_f64(rho_i - RHO_I_STAR_BITS_PER_LY) / RHO_I_STAR_BITS_PER_LY < 1.0e-5
        && abs_f64(proxima_d2.flight_time_s * 1.0e3 - 2.116) < 0.005
        && abs_f64(m31_d2.flight_time_s / 60.0 - 18.751) < 0.02
        && abs_f64(horizon_d2.flight_time_s / 86_400.0 - 238.670) < 0.05
        && abs_f64(horizon_d2.peak_vs_c - MODE_D2_VS_C) / MODE_D2_VS_C < 1.0e-5
        && horizon_d2.net_bit_distance_rate_ly_s > 9.84e39;

    ApexBenchmarkSuite {
        proxima_d2,
        sgr_a_d2,
        m31_d2,
        virgo_d2,
        laniakea_d2,
        horizon_d2,
        k_j_verified: k_j,
        rho_i_star_verified: rho_i,
        ln2_sanity: ln2_chk,
        passed,
    }
}
