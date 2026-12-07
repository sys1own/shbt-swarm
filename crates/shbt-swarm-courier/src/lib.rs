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
    simulate_apex_mode_d2_benchmarks, simulate_corridor, ApexBenchmarkSuite, CorridorTransitReport,
};
pub use capsule::{
    CapsuleModality, LayeredUniversalCapsule, PAYLOAD_ECC_BYTES, PAYLOAD_ECC_CEILING_BYTES,
    REPEATER_BRAIDS_COUNT, REPEATER_VOID_UNFOLD_S, STINESPRING_FRAME_BYTES,
    STINESPRING_HYPERFRAME_BYTES,
};
pub use governor::{
    benchmark_dark_omega_dominance, simulate_autonomous_ramjet_mode_a, simulate_crt_native_mode_d1,
    verify_kdv_global_minimum, Bogoliubov12BandCompensator, BogoliubovLzAudit, CourierFaultBit,
    CourierPowerMode, CrtNativeModeD1Audit, DarkOmegaDominanceAudit, DarkOsCflAudit,
    ExtendedPowerBusArbiter, HorizonBluesheetAudit, KdVSolitonGovernor, KdvOptimalityAudit,
    RamjetModeAAudit, A_STAB_KDV_W_PER_C2, A_STAB_SHELL_W_PER_C2, C_BRAID_NATS, C_LIGHT,
    E_GH_SCREEN_J, FORD_ROMAN_DUAL_MARGIN_J_M3, FORD_ROMAN_WALL_QI_RATIO, HBAR_J_S, I_KDV_EXACT,
    KAPPA_1_CCZ4, KAPPA_H_0_INV_S, KAPPA_H_MAX_INV_S, K_J_INFO_BITS_C_PER_S_W,
    K_SUG_KDV_NATS_PER_C3, LY_METERS, LY_SECONDS, MAX_REGIME_III_W, MODE_A_POWER_W, MODE_A_VS_C,
    MODE_D1_POWER_W, MODE_D1_VS_C, MODE_D2_POWER_W, MODE_D2_VS_C, N_PRIM_DARK, PI_OVER_26_RAD,
    RHO_I_STAR_BITS_PER_LY, S_I_KDV_EXACT, S_KDV_EXACT, TAU_KZ_S, TAU_PT_GOI_S,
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
}
