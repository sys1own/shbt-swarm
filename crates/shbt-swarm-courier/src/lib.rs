//! `crates/shbt-swarm-courier/src/lib.rs`
//! `#![no_std]` Pure-Dark KdV Warp Soliton Information Transport Engine (`SHBT-COURIER-312Z`)
//! for Release v9.000 / ABI v16.0 (`sys1own/shbt-swarm`).

#![no_std]
#![forbid(unsafe_code)]
#![allow(unused_parens)]
#![allow(clippy::excessive_precision)]
#![allow(clippy::manual_range_contains)]

pub mod benchmarks;
pub mod capsule;
pub mod governor;
pub mod math;
pub mod thermal_fmea;

pub use benchmarks::{
    derive_rho_i_star_bits_per_ly, info_velocity_product_max, pendry_rate_bps,
    simulate_apex_mode_d2_benchmarks, simulate_corridor, simulate_corridor_branch,
    ApexBenchmarkSuite, CorridorTransitReport,
};
pub use capsule::{
    CapsuleModality, CapsuleProfileClass, LayeredUniversalCapsule, PAYLOAD_ECC_BYTES,
    PAYLOAD_ECC_CEILING_BYTES, REPEATER_BRAIDS_COUNT, REPEATER_VOID_UNFOLD_S,
    STINESPRING_FRAME_BYTES, STINESPRING_HYPERFRAME_BYTES,
};
pub use governor::{
    a_stab_for_branch, adm_bulk_energy_j, audit_atomic_ramp_stepping, audit_capsule_tidal_safety,
    benchmark_dark_omega_dominance, bulk_peak_shear_rate, kappa_ghy_first_principles,
    kp_zk_required_bcr_gain, simulate_autonomous_ramjet_mode_a, simulate_crt_native_mode_d1,
    single_tick_bluesheet_growth, solve_invariant_ramjet_equilibrium,
    super_kdv_safe_capsule_radius_m, true_white_horizon_kappa_wh, true_white_horizon_radius_m,
    verify_kdv_global_minimum, Bogoliubov12BandCompensator, BogoliubovLzAudit, CourierFaultBit,
    CourierPowerMode, CrtNativeModeD1Audit, DarkOmegaDominanceAudit, DarkOsCflAudit,
    ExtendedPowerBusArbiter, GhyBranch, HorizonBluesheetAudit, KdVSolitonGovernor,
    KdvOptimalityAudit, RamjetModeAAudit, RamjetRoot, RampAudit, A_STAB_KDV_W_PER_C2,
    A_STAB_SHELL_W_PER_C2, B_RAM_CANONICAL_SINGLE_FIBER_W_PER_C, C_BRAID_NATS, C_LIGHT,
    E_GH_SCREEN_J, FORD_ROMAN_DUAL_MARGIN_J_M3, FORD_ROMAN_WALL_QI_RATIO, G_NEWTON_SI,
    H0_PLANCK_SI_INV_S, HBAR_J_S, I_KDV_EXACT, J_GHY_LINEAR_K_0, KAPPA_1_CCZ4, KAPPA_H_0_INV_S,
    KAPPA_H_MAX_INV_S, K_J_INFO_BITS_C_PER_S_W, K_SUG_KDV_NATS_PER_C3, L_PLANCK_M, LY_METERS,
    LY_SECONDS, MAX_REGIME_III_W, MODE_A_POWER_W, MODE_A_VS_C, MODE_D1_POWER_W, MODE_D1_VS_C,
    MODE_D2_POWER_W, MODE_D2_VS_C, N_PRIM_DARK, N_SAT_DESITTER_BITS, PI_OVER_26_RAD,
    RHO_I_STAR_BITS_PER_LY, S_I_KDV_EXACT, S_KDV_EXACT, S_SHUNT_13_TRIALITY, TAU_KZ_S,
    TAU_PT_GOI_S,
};
pub use thermal_fmea::{
    audit_fracton_and_pure_dark_thermal, test_fmea_quench_and_x1_deflection, FmeaSuiteReport,
    FractonThermalAudit, CRYOSTAT_CEILING_W, FRENKEL_LIMIT_MPA, PHI_MERA_CLASS_X1_BITS,
    SCATTER_SUPPRESSION_S,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_naive_compact_rejection_and_no_go_suite() {
        let mut gov = KdVSolitonGovernor::new();
        let mask = gov.reject_naive_compact().unwrap();
        assert_ne!(mask & (CourierFaultBit::BlueSheetBreach as u32), 0);
        assert_ne!(mask & (CourierFaultBit::BogoliubovWzwSlip as u32), 0);
        assert_ne!(mask & (CourierFaultBit::FramingGenusOverflow as u32), 0);
        assert_ne!(mask & (CourierFaultBit::CflCcz4Instability as u32), 0);
        assert_eq!(gov.mode, CourierPowerMode::HolonomyQuenchFault);

        let mut bog = Bogoliubov12BandCompensator::new();
        let lz = bog.verify_lz_floor();
        assert!(lz.passed);
        assert!(lz.single_band_fails_before_ccz4);
        assert!(lz.parasitic_beta_sq <= 1.0e-120);

        let bh = gov.audit_horizon_bluesheet();
        assert!(bh.passed);

        let cfl = gov.verify_darkos_cfl_lock();
        assert!(cfl.passed);
    }

    #[test]
    fn test_kdv_global_minimum_and_powertrain_modes() {
        assert!(verify_kdv_global_minimum().passed);
        assert!(simulate_autonomous_ramjet_mode_a().passed);
        assert!(benchmark_dark_omega_dominance().passed);
        assert!(simulate_crt_native_mode_d1().passed);
        assert!(simulate_apex_mode_d2_benchmarks().passed);
    }

    #[test]
    fn test_thermal_capsule_and_fmea_suite() {
        assert!(audit_fracton_and_pure_dark_thermal().passed);
        assert!(test_fmea_quench_and_x1_deflection().passed);
        assert!(LayeredUniversalCapsule::new_nominal().verify_zero_drift_invariants());
        assert!(KdVSolitonGovernor::f_kdv(0.0, 3724.66) > 0.999_999);
    }

    #[test]
    fn test_thm_zpe_warp_13_to_16_closures() {
        let k_b1 = kappa_ghy_first_principles(GhyBranch::B1DarkOnlyHLambda);
        let k_b2 = kappa_ghy_first_principles(GhyBranch::B2CanonicalScreenNsat);
        assert!((k_b1 - 2.986_758e11).abs() / 2.986_758e11 < 1e-4);
        assert!((k_b2 - 2.871_544e11).abs() / 2.871_544e11 < 1e-4);
        assert!(adm_bulk_energy_j(MODE_D2_VS_C, 3_724.66) > 1.2e68);

        let d2_delta = KdVSolitonGovernor::optimal_wall_delta_m(MODE_D2_VS_C);
        let k_wh = true_white_horizon_kappa_wh(MODE_D2_VS_C, d2_delta);
        assert!((k_wh - 1.609_772e5).abs() / 1.609_772e5 < 1e-4);
        assert!(bulk_peak_shear_rate(MODE_D2_VS_C, d2_delta) > 4.4e15);
        assert!(single_tick_bluesheet_growth(k_wh) < 1.0e-11);
        assert!(kp_zk_required_bcr_gain(MODE_D2_VS_C, d2_delta) >= 2.9394e15);

        assert!(audit_capsule_tidal_safety(1.0, MODE_D2_VS_C, d2_delta, 1).is_err());
        assert!(audit_capsule_tidal_safety(4.0, MODE_D2_VS_C, d2_delta, 4).is_ok());

        let base = solve_invariant_ramjet_equilibrium(1, GhyBranch::B1DarkOnlyHLambda);
        let star = solve_invariant_ramjet_equilibrium(1_000, GhyBranch::B2CanonicalScreenNsat);
        assert!(!base.beats_legacy_config_c);
        assert!((base.equilibrium_vs_c - 1.8858e6).abs() / 1.8858e6 < 1e-3);
        assert!(star.beats_legacy_config_c);
        assert!((star.equilibrium_vs_c - 9.4905e8).abs() / 9.4905e8 < 1e-3);

        let ramp = audit_atomic_ramp_stepping(6, 738_732_805, 232.952e-6);
        assert!(ramp.atomic_single_handle);
        assert!(ramp.dg_peak_per_tick <= 1.02e-4);
    }
}
