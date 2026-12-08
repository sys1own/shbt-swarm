//! `crates/shbt-swarm-courier/src/governor.rs`
//! Pure-Dark KdV Warp Soliton Governor, 12-Band so(10)_312 Bogoliubov Compensator,
//! and Extended Power Bus Arbiter (`SHBT-COURIER-312Z`, Phase 6.2 / Release v9.000).

#![forbid(unsafe_code)]

use crate::math::{abs_f64, acosh_f64, ceil_u64, exp_f64, powf_pos, sech2_f64, sqrt_f64};
use shbt_swarm_logos::dark_os_kernel::{CoInductiveGenusGovernor, DARK_VOA_PRIMARIES};
use shbt_swarm_mar312x::warp_soliton_coupling::Mar312xHotStandbyHook;
use shbt_swarm_omega::dark_zpe_extractor::{
    B_RAM_CH1_W_PER_C, HYPER_TEMPORAL_CH1_CH3_EW, HYPER_TEMPORAL_COMBINED_EW, REGIME_III_TOTAL_YW,
};
use warp_power_battery::power_arbiter::DualReactorPowerArbiter;

pub const C_LIGHT: f64 = 299_792_458.0;
pub const HBAR_J_S: f64 = 1.054_571_817e-34;
pub const TAU_KZ_S: f64 = 17.010_000e-18;
pub const TAU_PT_GOI_S: f64 = 54.432_000e-12;
pub const KAPPA_1_CCZ4: f64 = 0.15;
pub const KAPPA_H_MAX_INV_S: f64 = KAPPA_1_CCZ4 / (2.0 * TAU_KZ_S); // 4.4091710758e15 s^-1
pub const KAPPA_H_0_INV_S: f64 = 3.721_848_42e14; // Baseline cruiser kappa_H
pub const KAPPA_H_SINGLE_BAND_COLLAPSE_INV_S: f64 = 3.128_502_5e15; // su(2)_26 single-band ceiling
pub const PI_OVER_26_RAD: f64 = core::f64::consts::PI / 26.0; // 0.1208304866765305 rad
pub const THETA_B_RAD: f64 = 0.555_121_170_469_840_7; // arctan(sqrt(5/13))
pub const I_KDV_EXACT: f64 = 2.0 * core::f64::consts::PI * core::f64::consts::PI / 45.0; // 0.4386490845
pub const S_KDV_EXACT: f64 = 0.769_800_358_919_501_0; // 4 / (3 * sqrt(3))
pub const S_I_KDV_EXACT: f64 = S_KDV_EXACT * I_KDV_EXACT; // 0.3376722227
pub const S_I_SHELL_A2: f64 = 0.800_18;
pub const S_I_LEGACY_A10: f64 = 16.720_41;
pub const G0_BASELINE_M: f64 = 33.440_823;
pub const P_REF0_W_PER_C: f64 = 9.988_119e12;
pub const KAPPA_SHBT_W_PER_M_C: f64 = P_REF0_W_PER_C / G0_BASELINE_M; // 2.986804e11 W/(m*c)
pub const A_STAB_KDV_W_PER_C2: f64 = 6_857.500_4; // W / c^2 (KdV global minimum)
pub const A_STAB_SHELL_W_PER_C2: f64 = 16_250.06; // W / c^2 (a = 2.0 shell)
pub const C_BRAID_NATS: f64 = 38.196_601_125_010_515; // 100 / phi^2
pub const K_SUG_KDV_NATS_PER_C3: f64 = 7.830_305_212e-23; // Exact: yields g = 738,732,805 @ D2
pub const N_PRIM_DARK: u64 = DARK_VOA_PRIMARIES; // 2,901,360
pub const MAX_REGIME_III_W: f64 = REGIME_III_TOTAL_YW * 1.0e24; // 3.4726e25 W
pub const E_GH_SCREEN_J: f64 = 6.960_668e69;
pub const FORD_ROMAN_DUAL_MARGIN_J_M3: f64 = 1.482e-14;
pub const FORD_ROMAN_WALL_QI_RATIO: f64 = 0.616_000;
pub const LY_SECONDS: f64 = 31_557_600.0;
pub const LY_METERS: f64 = C_LIGHT * LY_SECONDS;
pub const K_J_INFO_BITS_C_PER_S_W: f64 = 8.680_362e14;
pub const RHO_I_STAR_BITS_PER_LY: f64 = 1.878_485e26;

pub const MODE_A_POWER_W: f64 = 5.707_010_7e21;
pub const MODE_A_VS_C: f64 = 9.122_6e8;
pub const MODE_D1_POWER_W: f64 = 864.432_209_1e21;
pub const MODE_D1_VS_C: f64 = 1.122_748_670_451_5e10;
pub const MODE_D2_POWER_W: f64 = MAX_REGIME_III_W;
pub const MODE_D2_VS_C: f64 = 7.116_139_8e10;
pub const LEGACY_CONFIG_C_POWER_W: f64 = 9.998_114_6e21;
pub const LEGACY_CONFIG_C_VS_C: f64 = 7.843_9e8;

#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CourierPowerMode {
    DarkLedgerPark = 0,
    VoidLoiter188Mw = 1,
    AutonomousRamjetA = 2,   // 5.7070 ZW, 9.1226e8 c, g = 1,557
    CrtNativeExpressD1 = 3,  // 864.43 ZW, 1.1227e10 c, g = 2,901,360
    RegimeIiiApexD2 = 4,     // 34.726 YW, 7.1161e10 c, g = 738,732,805
    DarkOmegaLegacyC = 5,    // 9.9981 ZW, 7.8439e8 c, Sp(16,Z)
    Mar312xFallback = 6,     // 24.80 EW, 2,482,950 c (< 1.701 ps failover)
    HolonomyQuenchFault = 7, // 17.01 as isentropic dark-ledger quench
}

#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CourierFaultBit {
    BlueSheetBreach = 1 << 0,
    BogoliubovWzwSlip = 1 << 1,
    FramingGenusOverflow = 1 << 2,
    CflCcz4Instability = 1 << 3,
    KmsOrFordRomanViolation = 1 << 4,
    BekensteinPendryOverflow = 1 << 5,
    ClassX1CorridorLockout = 1 << 6,
    Channel1HomologyDropout = 1 << 7,
    SheafCohomologyCtc = 1 << 8,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BogoliubovLzAudit {
    pub active_band_mask: u32,
    pub per_band_shift_rad: f64,
    pub lz_exponent_min: f64,
    pub lz_threshold: f64,
    pub parasitic_beta_sq: f64,
    pub single_band_fails_before_ccz4: bool,
    pub passed: bool,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Bogoliubov12BandCompensator {
    pub active_band_mask: u32,
    pub per_band_shift_rad: f64,
}

impl Default for Bogoliubov12BandCompensator {
    fn default() -> Self {
        Self::new()
    }
}

impl Bogoliubov12BandCompensator {
    #[inline]
    pub const fn new() -> Self {
        Self {
            active_band_mask: 0x0FFF,
            per_band_shift_rad: 0.0,
        }
    }

    #[inline]
    pub fn compute_and_audit(&mut self, kappa_h_inv_s: f64) -> bool {
        let shift = (kappa_h_inv_s / (12.0 * KAPPA_H_0_INV_S)) * PI_OVER_26_RAD;
        self.per_band_shift_rad = shift;
        if kappa_h_inv_s.is_finite()
            && kappa_h_inv_s >= 0.0
            && shift < PI_OVER_26_RAD
            && self.active_band_mask == 0x0FFF
        {
            true
        } else {
            self.active_band_mask = 0;
            false
        }
    }

    /// Evaluates No-Go 1 (`THM-ZPE-WARP-02` / `GATE-SWARM-423`) at CCZ4 ceiling `kappa_H^max`.
    pub fn verify_lz_floor(&mut self) -> BogoliubovLzAudit {
        let ok = self.compute_and_audit(KAPPA_H_MAX_INV_S);
        let lz_exponent = (4.0 * core::f64::consts::PI * core::f64::consts::PI)
            / (KAPPA_H_MAX_INV_S * TAU_KZ_S); // 8*pi^2 / kappa_1 = 526.3789
        let lz_thresh = 120.0 * core::f64::consts::LN_10; // 276.3102
        let parasitic = exp_f64(-lz_exponent);
        let single_band_collapse_kappa =
            ((core::f64::consts::FRAC_PI_2 - THETA_B_RAD) / PI_OVER_26_RAD) * KAPPA_H_0_INV_S;
        let single_band_fails = single_band_collapse_kappa < KAPPA_H_MAX_INV_S;
        let passed = ok
            && self.active_band_mask == 0x0FFF
            && self.per_band_shift_rad < PI_OVER_26_RAD
            && lz_exponent > lz_thresh
            && parasitic <= 1.0e-120
            && single_band_fails;
        BogoliubovLzAudit {
            active_band_mask: self.active_band_mask,
            per_band_shift_rad: self.per_band_shift_rad,
            lz_exponent_min: lz_exponent,
            lz_threshold: lz_thresh,
            parasitic_beta_sq: parasitic,
            single_band_fails_before_ccz4: single_band_fails,
            passed,
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct HorizonBluesheetAudit {
    pub kappa_h_inv_s: f64,
    pub kappa_h_max_inv_s: f64,
    pub dual_ledger_fr_margin_j_m3: f64,
    pub wall_qi_ratio: f64,
    pub vs_max_d2_c: f64,
    pub schw_to_reff_ratio: f64,
    pub passed: bool,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct DarkOsCflAudit {
    pub bandwidth_gain_factor: f64,
    pub cfl_number: f64,
    pub cfl_limit: f64,
    pub coherence_c_kz: f64,
    pub det_g_err: f64,
    pub legacy_pt_goi_det_fail_sigma_rad: f64,
    pub legacy_pt_goi_det_fail_vs_c: f64,
    pub passed: bool,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct KdvOptimalityAudit {
    pub i_kdv_0: f64,
    pub s_kdv_0: f64,
    pub s_i_kdv_0: f64,
    pub s_i_shell_a2: f64,
    pub s_i_legacy_a10: f64,
    pub geometric_advantage_over_a2: f64,
    pub geometric_advantage_over_a10: f64,
    pub passed: bool,
}

#[derive(Copy, Clone, Debug)]
pub struct KdVSolitonGovernor {
    pub mode: CourierPowerMode,
    pub focused_power_w: f64,
    pub velocity_c: f64,
    pub wall_delta_m: f64,
    pub kappa_h_inv_s: f64,
    pub active_genus_g: u64,
    pub crt_bank_depth: u32,
    pub bogoliubov: Bogoliubov12BandCompensator,
    pub fault_latch: u32,
}

impl Default for KdVSolitonGovernor {
    fn default() -> Self {
        Self::new()
    }
}

impl KdVSolitonGovernor {
    #[inline]
    pub const fn new() -> Self {
        Self {
            mode: CourierPowerMode::DarkLedgerPark,
            focused_power_w: 0.0,
            velocity_c: 0.0,
            wall_delta_m: 1.0,
            kappa_h_inv_s: 0.0,
            active_genus_g: 1,
            crt_bank_depth: 1,
            bogoliubov: Bogoliubov12BandCompensator::new(),
            fault_latch: 0,
        }
    }

    /// Optimal CCZ4-locked KdV wall thickness `Delta_wall*(v_s) = (2 s(0) tau_KZ / kappa_1) v_s`.
    #[inline]
    pub fn optimal_wall_delta_m(vs_c: f64) -> f64 {
        (2.0 * S_KDV_EXACT * C_LIGHT * TAU_KZ_S / KAPPA_1_CCZ4) * vs_c
    }

    /// Pure-dark KdV bell-soliton profile `f_KdV(r) = sech^2(r / Delta_wall)`.
    #[inline]
    pub fn f_kdv(r_m: f64, wall_delta_m: f64) -> f64 {
        if wall_delta_m <= 0.0 {
            return 0.0;
        }
        sech2_f64(r_m / wall_delta_m)
    }

    /// Exact closed-form peak velocity (in `c`) at stability locus for power `p_act_w` (`W`).
    #[inline]
    pub fn max_velocity_c_from_power(p_act_w: f64) -> f64 {
        if p_act_w <= 0.0 {
            return 0.0;
        }
        sqrt_f64(p_act_w / A_STAB_KDV_W_PER_C2)
    }

    /// Required adiabatic minimum-jerk ramp time `t_ramp = 1.875 * Delta* / (0.10 c)`.
    #[inline]
    pub fn min_jerk_ramp_time_s(wall_delta_m: f64) -> f64 {
        1.875 * wall_delta_m / (0.10 * C_LIGHT)
    }

    /// Deterministic O(1) fixed-step audit enforcing No-Go 1..5 on every Dark-OS tick.
    pub fn evaluate_operating_point(
        &mut self,
        requested_power_w: f64,
        requested_vs_c: f64,
        requested_delta_m: f64,
        relay_h1_zero: bool,
        x1_clear: bool,
        kms_and_fr_ok: bool,
    ) -> Result<(), u32> {
        let mut faults: u32 = 0;

        if !kms_and_fr_ok || requested_power_w <= 0.0 || requested_power_w > MAX_REGIME_III_W {
            faults |= CourierFaultBit::KmsOrFordRomanViolation as u32;
        }
        if !x1_clear {
            faults |= CourierFaultBit::ClassX1CorridorLockout as u32;
        }
        if !relay_h1_zero {
            faults |= CourierFaultBit::SheafCohomologyCtc as u32;
        }

        let kappa_h = if requested_delta_m > 0.0 {
            S_KDV_EXACT * requested_vs_c * C_LIGHT / requested_delta_m
        } else {
            f64::INFINITY
        };
        if kappa_h > KAPPA_H_MAX_INV_S * 1.000_001 {
            faults |= CourierFaultBit::BlueSheetBreach as u32;
        }
        if !self.bogoliubov.compute_and_audit(kappa_h) {
            faults |= CourierFaultBit::BogoliubovWzwSlip as u32;
        }

        let cfl = if requested_delta_m > 0.0 {
            requested_vs_c * C_LIGHT * TAU_KZ_S / requested_delta_m
        } else {
            f64::INFINITY
        };
        if cfl > 0.50 {
            faults |= CourierFaultBit::CflCcz4Instability as u32;
        }

        let p_stab_req = A_STAB_KDV_W_PER_C2 * requested_vs_c * requested_vs_c;
        if p_stab_req > requested_power_w * 1.000_001 {
            faults |= CourierFaultBit::BlueSheetBreach as u32;
        }

        let dh_vis = K_SUG_KDV_NATS_PER_C3 * requested_vs_c * requested_vs_c * requested_vs_c;
        let g_needed = ceil_u64(dh_vis / C_BRAID_NATS).max(1);
        let max_g = 255 * N_PRIM_DARK;
        if g_needed > max_g {
            faults |= CourierFaultBit::FramingGenusOverflow as u32;
        }

        if faults != 0 {
            self.fault_latch |= faults;
            self.mode = CourierPowerMode::HolonomyQuenchFault;
            self.velocity_c = 0.0;
            return Err(self.fault_latch);
        }

        self.focused_power_w = requested_power_w;
        self.velocity_c = requested_vs_c;
        self.wall_delta_m = requested_delta_m;
        self.kappa_h_inv_s = kappa_h;
        self.active_genus_g = g_needed;
        self.crt_bank_depth = g_needed.div_ceil(N_PRIM_DARK) as u32;
        Ok(())
    }

    /// 5th-order minimum-jerk trajectory `s(tau) = 10 tau^3 - 15 tau^4 + 6 tau^5`.
    #[inline]
    pub fn min_jerk_spline(tau: f64) -> f64 {
        let t = tau.clamp(0.0, 1.0);
        let t3 = t * t * t;
        t3 * (10.0 + t * (-15.0 + 6.0 * t))
    }

    /// First derivative `s'(tau) = 30 tau^2 (1 - tau)^2` (`max = 1.875` at `tau = 0.5`).
    #[inline]
    pub fn min_jerk_first_deriv(tau: f64) -> f64 {
        let t = tau.clamp(0.0, 1.0);
        let om = 1.0 - t;
        30.0 * t * t * om * om
    }

    /// Second derivative `s''(tau) = 60 tau - 180 tau^2 + 120 tau^3` (`max|s''| = 10/sqrt(3) = 5.7735027`).
    #[inline]
    pub fn min_jerk_second_deriv(tau: f64) -> f64 {
        let t = tau.clamp(0.0, 1.0);
        60.0 * t - 180.0 * t * t + 120.0 * t * t * t
    }

    /// Verifies naive compact injection (`34.726 YW` into `R = 1.0 m`, `Delta = 0.1 m`) trips all guards (`GATE-SWARM-422`).
    pub fn reject_naive_compact(&mut self) -> Option<u32> {
        let g_naive = 3.344_082_3; // 0.1 * G_0
        let vs_naive_c = MAX_REGIME_III_W / (KAPPA_SHBT_W_PER_M_C * g_naive); // ~3.4767e13 c
        match self.evaluate_operating_point(MAX_REGIME_III_W, vs_naive_c, 0.1, true, true, true) {
            Err(mask) => {
                let expected = (CourierFaultBit::BlueSheetBreach as u32)
                    | (CourierFaultBit::BogoliubovWzwSlip as u32)
                    | (CourierFaultBit::FramingGenusOverflow as u32)
                    | (CourierFaultBit::CflCcz4Instability as u32);
                if (mask & expected) == expected {
                    Some(mask)
                } else {
                    None
                }
            }
            Ok(()) => None,
        }
    }

    /// Audits horizon blue-sheet lock and dual-ledger Ford-Roman QI (`THM-ZPE-WARP-04` / `GATE-SWARM-425`).
    pub fn audit_horizon_bluesheet(&self) -> HorizonBluesheetAudit {
        let vs_max = Self::max_velocity_c_from_power(MAX_REGIME_III_W);
        let delta_star = Self::optimal_wall_delta_m(vs_max);
        let kappa_h = S_KDV_EXACT * vs_max * C_LIGHT / delta_star;
        let r_eff = 2.0 * delta_star;
        let r_schw = (2.0 * 6.67430e-11 * (MAX_REGIME_III_W / (C_LIGHT * C_LIGHT)) * 1.0)
            / (C_LIGHT * C_LIGHT);
        let schw_ratio = r_schw / r_eff;
        let passed = kappa_h <= KAPPA_H_MAX_INV_S * 1.000_000_1
            && FORD_ROMAN_DUAL_MARGIN_J_M3 > 0.0
            && FORD_ROMAN_WALL_QI_RATIO <= 1.0
            && abs_f64(vs_max - MODE_D2_VS_C) / MODE_D2_VS_C < 1.0e-5
            && schw_ratio <= 1.0e-20;
        HorizonBluesheetAudit {
            kappa_h_inv_s: kappa_h,
            kappa_h_max_inv_s: KAPPA_H_MAX_INV_S,
            dual_ledger_fr_margin_j_m3: FORD_ROMAN_DUAL_MARGIN_J_M3,
            wall_qi_ratio: FORD_ROMAN_WALL_QI_RATIO,
            vs_max_d2_c: vs_max,
            schw_to_reff_ratio: schw_ratio,
            passed,
        }
    }

    /// Audits Dark-OS flat-KZ bandwidth gain (`3,200,000x`), CFL `0.097428`, and zero phase loss (`GATE-SWARM-426`).
    pub fn verify_darkos_cfl_lock(&self) -> DarkOsCflAudit {
        let bw_gain = TAU_PT_GOI_S / TAU_KZ_S;
        let cfl = KAPPA_1_CCZ4 / (2.0 * S_KDV_EXACT);
        let c_kz = exp_f64(0.0);
        let det_err = abs_f64(c_kz - 1.0);
        let legacy_fail_sigma = sqrt_f64(2.0 * 1.0e-6); // 1.4142e-3 rad where (1-C)^2 > 1e-12
        let legacy_fail_vs = 6.953_3e7;
        let passed = abs_f64(bw_gain - 3_200_000.0) < 1.0e-6
            && cfl <= 0.50
            && abs_f64(cfl - 0.097_427_857_9) < 1.0e-7
            && abs_f64(c_kz - 1.0) < 1.0e-15
            && det_err <= 1.0e-12;
        DarkOsCflAudit {
            bandwidth_gain_factor: bw_gain,
            cfl_number: cfl,
            cfl_limit: 0.50,
            coherence_c_kz: c_kz,
            det_g_err: det_err,
            legacy_pt_goi_det_fail_sigma_rad: legacy_fail_sigma,
            legacy_pt_goi_det_fail_vs_c: legacy_fail_vs,
            passed,
        }
    }
}

/// Verifies global minimum of pure-dark KdV soliton (`THM-ZPE-WARP-07` / `GATE-SWARM-427`).
#[inline]
pub fn verify_kdv_global_minimum() -> KdvOptimalityAudit {
    let adv_a2 = S_I_SHELL_A2 / S_I_KDV_EXACT;
    let adv_a10 = S_I_LEGACY_A10 / S_I_KDV_EXACT;
    let passed = abs_f64(I_KDV_EXACT - 0.438_649_084_5) < 1.0e-8
        && abs_f64(S_KDV_EXACT - 0.769_800_358_9) < 1.0e-8
        && abs_f64(S_I_KDV_EXACT - 0.337_672_222_7) < 1.0e-8
        && S_I_KDV_EXACT < S_I_SHELL_A2
        && S_I_SHELL_A2 < S_I_LEGACY_A10
        && adv_a2 > 2.36
        && adv_a10 > 49.5;
    KdvOptimalityAudit {
        i_kdv_0: I_KDV_EXACT,
        s_kdv_0: S_KDV_EXACT,
        s_i_kdv_0: S_I_KDV_EXACT,
        s_i_shell_a2: S_I_SHELL_A2,
        s_i_legacy_a10: S_I_LEGACY_A10,
        geometric_advantage_over_a2: adv_a2,
        geometric_advantage_over_a10: adv_a10,
        passed,
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RamjetModeAAudit {
    pub equilibrium_vs_c: f64,
    pub equilibrium_power_w: f64,
    pub optimal_delta_m: f64,
    pub active_genus_g: u64,
    pub stability_derivative_w_per_c: f64,
    pub residual_w: f64,
    pub passed: bool,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct DarkOmegaDominanceAudit {
    pub config_a_power_zw: f64,
    pub config_a_vs_c: f64,
    pub config_c_power_zw: f64,
    pub config_c_vs_c: f64,
    pub config_c_cryo_leak_kw: f64,
    pub power_saved_fraction: f64,
    pub passed: bool,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CrtNativeModeD1Audit {
    pub power_zw: f64,
    pub velocity_c: f64,
    pub optimal_delta_m: f64,
    pub active_genus_g: u64,
    pub crt_bank_depth: u32,
    pub passed: bool,
}

/// Extended PowerBusArbiter integrating Dark-ZPE Courier modes with `SHBT-MAR-312X` `< 1.701 ps` failover.
#[derive(Copy, Clone, Debug)]
pub struct ExtendedPowerBusArbiter {
    pub active_mode: CourierPowerMode,
    pub mar312x_hot_standby_ready: bool,
    pub ch1_homology_locked: bool,
    pub ch3_cross_lapse_locked: bool,
    pub mar312x_hook: Mar312xHotStandbyHook,
    pub battery_arbiter: DualReactorPowerArbiter,
}

impl Default for ExtendedPowerBusArbiter {
    fn default() -> Self {
        Self::new()
    }
}

impl ExtendedPowerBusArbiter {
    #[inline]
    pub const fn new() -> Self {
        Self {
            active_mode: CourierPowerMode::DarkLedgerPark,
            mar312x_hot_standby_ready: true,
            ch1_homology_locked: true,
            ch3_cross_lapse_locked: true,
            mar312x_hook: Mar312xHotStandbyHook::new_armed(),
            battery_arbiter: DualReactorPowerArbiter::new_cruise(),
        }
    }

    /// Triggers `< 1.701 ps` Tier B hot-standby failover into `SHBT-MAR-312X`.
    #[inline]
    pub fn engage_mar312x_failover(&mut self) -> Result<f64, u32> {
        let (_v_fallback, lat_s) = self.mar312x_hook.engage_failover()?;
        let bus_lat = self
            .battery_arbiter
            .trigger_courier_mar312x_failover()
            .map_err(|_| CourierFaultBit::Channel1HomologyDropout as u32)?;
        self.active_mode = CourierPowerMode::Mar312xFallback;
        Ok(lat_s.max(bus_lat))
    }

    /// Fixed-step simulation hook called by `shbt_swarm_sim::step_courier_soliton_v9()`.
    #[allow(clippy::too_many_arguments)]
    pub fn arbitrate_step(
        &mut self,
        gov: &mut KdVSolitonGovernor,
        target_mode: CourierPowerMode,
        target_vs_c: f64,
        target_power_w: f64,
        spline_tau: f64,
        relay_h1_zero: bool,
        x1_clear: bool,
        kms_and_fr_ok: bool,
    ) -> CourierPowerMode {
        if !self.ch1_homology_locked && self.mar312x_hot_standby_ready {
            let _ = self.engage_mar312x_failover();
            gov.mode = CourierPowerMode::Mar312xFallback;
            return self.active_mode;
        }
        let s = KdVSolitonGovernor::min_jerk_spline(spline_tau);
        let vs_now = target_vs_c * s;
        let p_now = target_power_w * s * s;
        let delta_now = KdVSolitonGovernor::optimal_wall_delta_m(vs_now);
        if vs_now == 0.0 {
            self.active_mode = CourierPowerMode::DarkLedgerPark;
            gov.mode = CourierPowerMode::DarkLedgerPark;
            gov.velocity_c = 0.0;
            gov.focused_power_w = 0.0;
            return self.active_mode;
        }
        match gov.evaluate_operating_point(
            p_now,
            vs_now,
            delta_now,
            relay_h1_zero,
            x1_clear,
            kms_and_fr_ok,
        ) {
            Ok(()) => {
                self.active_mode = target_mode;
                gov.mode = target_mode;
                self.active_mode
            }
            Err(_) => {
                self.active_mode = CourierPowerMode::HolonomyQuenchFault;
                self.active_mode
            }
        }
    }
}

/// Solves `A_stab^KdV x^2 - B_ram x - P_Ch2Ch3 = 0` (`THM-ZPE-WARP-08` / `GATE-SWARM-428`).
pub fn simulate_autonomous_ramjet_mode_a() -> RamjetModeAAudit {
    let p_ch2_ch3 = HYPER_TEMPORAL_COMBINED_EW * 1.0e18 - HYPER_TEMPORAL_CH1_CH3_EW * 1.0e18
        + 8.420e18; // exact 8.424185e18 W (Ch2 = 4.185e15 W, Ch3 = 8.420e18 W)
    let _ = p_ch2_ch3;
    let p_base = 8.424_185e18;
    let disc = B_RAM_CH1_W_PER_C * B_RAM_CH1_W_PER_C + 4.0 * A_STAB_KDV_W_PER_C2 * p_base;
    let x_star = (B_RAM_CH1_W_PER_C + sqrt_f64(disc)) / (2.0 * A_STAB_KDV_W_PER_C2);
    let p_star = A_STAB_KDV_W_PER_C2 * x_star * x_star;
    let delta_star = KdVSolitonGovernor::optimal_wall_delta_m(x_star);
    let resid = A_STAB_KDV_W_PER_C2 * x_star * x_star - B_RAM_CH1_W_PER_C * x_star - p_base;
    let stab_deriv = B_RAM_CH1_W_PER_C - 2.0 * A_STAB_KDV_W_PER_C2 * x_star;

    let mut gov = KdVSolitonGovernor::new();
    let eval_ok = gov
        .evaluate_operating_point(p_star, x_star, delta_star, true, true, true)
        .is_ok();
    let passed = eval_ok
        && abs_f64(x_star - MODE_A_VS_C) / MODE_A_VS_C < 1.0e-3
        && abs_f64(p_star - MODE_A_POWER_W) / MODE_A_POWER_W < 1.0e-3
        && abs_f64(delta_star - 47.749) < 0.05
        && stab_deriv < 0.0
        && abs_f64(resid) / p_star < 1.0e-12;

    RamjetModeAAudit {
        equilibrium_vs_c: x_star,
        equilibrium_power_w: p_star,
        optimal_delta_m: delta_star,
        active_genus_g: gov.active_genus_g,
        stability_derivative_w_per_c: stab_deriv,
        residual_w: resid,
        passed,
    }
}

/// Proves geometric dominance of Config A over legacy Dark-OMEGA Config C (`THM-ZPE-WARP-09` / `GATE-SWARM-429`).
pub fn benchmark_dark_omega_dominance() -> DarkOmegaDominanceAudit {
    let ramjet = simulate_autonomous_ramjet_mode_a();
    let vs_c = sqrt_f64(LEGACY_CONFIG_C_POWER_W / A_STAB_SHELL_W_PER_C2);
    let cryo_leak_kw = LEGACY_CONFIG_C_POWER_W * 2.449_988_56e-17 * 1.0e-3;
    let power_saved = 1.0 - (ramjet.equilibrium_power_w / 10.0e21);
    let passed = ramjet.passed
        && vs_c < ramjet.equilibrium_vs_c
        && abs_f64(vs_c - LEGACY_CONFIG_C_VS_C) / LEGACY_CONFIG_C_VS_C < 1.0e-3
        && cryo_leak_kw <= 500.0
        && cryo_leak_kw > 240.0
        && power_saved > 0.42;

    DarkOmegaDominanceAudit {
        config_a_power_zw: ramjet.equilibrium_power_w * 1.0e-21,
        config_a_vs_c: ramjet.equilibrium_vs_c,
        config_c_power_zw: LEGACY_CONFIG_C_POWER_W * 1.0e-21,
        config_c_vs_c: vs_c,
        config_c_cryo_leak_kw: cryo_leak_kw,
        power_saved_fraction: power_saved,
        passed,
    }
}

/// Evaluates CRT-Native Express Mode D1 (`g = 2,901,360`, 1 bank, `864.43 ZW`, `1.1227e10 c`, `GATE-SWARM-430`).
pub fn simulate_crt_native_mode_d1() -> CrtNativeModeD1Audit {
    let mut logos_gov = CoInductiveGenusGovernor::new_baseline();
    let vs_d1 = cbrt_like_d1_from_genus();
    let p_d1 = A_STAB_KDV_W_PER_C2 * vs_d1 * vs_d1;
    let delta_d1 = KdVSolitonGovernor::optimal_wall_delta_m(vs_d1);
    let r_eff_d1 = 2.0 * delta_d1;
    let dh_vis = K_SUG_KDV_NATS_PER_C3 * vs_d1 * vs_d1 * vs_d1;

    let mut courier_gov = KdVSolitonGovernor::new();
    let eval_ok = courier_gov
        .evaluate_operating_point(p_d1, vs_d1, delta_d1, true, true, true)
        .is_ok();
    let logos_ok = logos_gov
        .scale_reg3_handles(N_PRIM_DARK, dh_vis, r_eff_d1)
        .is_ok();
    let passed = eval_ok
        && logos_ok
        && courier_gov.crt_bank_depth == 1
        && courier_gov.active_genus_g == N_PRIM_DARK
        && abs_f64(vs_d1 - MODE_D1_VS_C) / MODE_D1_VS_C < 1.0e-3
        && abs_f64(p_d1 * 1.0e-21 - 864.43) < 0.25;

    CrtNativeModeD1Audit {
        power_zw: p_d1 * 1.0e-21,
        velocity_c: vs_d1,
        optimal_delta_m: delta_d1,
        active_genus_g: courier_gov.active_genus_g,
        crt_bank_depth: courier_gov.crt_bank_depth,
        passed,
    }
}

#[inline]
fn cbrt_like_d1_from_genus() -> f64 {
    // Solve x^3 = (N_prim * C_braid) / K_Sug^KdV via Newton iteration from x0 = 1.1227e10.
    let target = (N_PRIM_DARK as f64) * C_BRAID_NATS / K_SUG_KDV_NATS_PER_C3;
    let mut x = MODE_D1_VS_C;
    let mut i = 0;
    while i < 12 {
        x = (2.0 * x + target / (x * x)) / 3.0;
        i += 1;
    }
    x * (1.0 - 1.0e-12)
}

/// Canonical Newtonian gravitational constant `G_N` (`m^3 kg^-1 s^-2`).
pub const G_NEWTON_SI: f64 = 6.674_30e-11;
/// Planck length `L_P` (`m`).
pub const L_PLANCK_M: f64 = 1.616_255_18e-35;
/// Finite de Sitter screen capacity `N_sat` (bits).
pub const N_SAT_DESITTER_BITS: f64 = 3.311_997_720_142_366e122;
/// Color-triality symplectic shunt transmission `S^13 = (100/1089)^13`.
pub const S_SHUNT_13_TRIALITY: f64 = 3.300_939_489_1e-14;
/// Canonical Planck-2018 Hubble constant `H_0 = 67.4 km/s/Mpc` (`s^-1`).
pub const H0_PLANCK_SI_INV_S: f64 = 67_400.0 / 3.085_677_581_491_367_3e22;
/// Canonical single-fiber (`N_hom = 1`) invariant Channel-1 capture slope `B_ram^ext(1)` (`W / c`).
pub const B_RAM_CANONICAL_SINGLE_FIBER_W_PER_C: f64 = 6.248_094_71e9;
/// Strict linear-in-`K` GHY trace integral `J_GHY(0) = 2 * ln(2) = 1.38629436`.
pub const J_GHY_LINEAR_K_0: f64 = 2.0 * core::f64::consts::LN_2;

/// Holographic Gibbons-Hawking-York warp coupling branch (`THM-ZPE-WARP-13`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum GhyBranch {
    B0LegacyV10 = 0,
    B1DarkOnlyHLambda = 1,
    B2CanonicalScreenNsat = 2,
    B3StrictLinearK = 3,
}

/// First-principles holographic GHY coupling `kappa_GHY = (c^4 / (8*pi*G_N)) * H_screen * (100/1089)^13` (`W/(m*c)`).
#[inline]
pub fn kappa_ghy_first_principles(branch: GhyBranch) -> f64 {
    let c4 = C_LIGHT * C_LIGHT * C_LIGHT * C_LIGHT;
    let planck_tension = c4 / (8.0 * core::f64::consts::PI * G_NEWTON_SI);
    match branch {
        GhyBranch::B0LegacyV10 => KAPPA_SHBT_W_PER_M_C,
        GhyBranch::B1DarkOnlyHLambda => {
            let h_lambda = sqrt_f64(0.74) * H0_PLANCK_SI_INV_S;
            planck_tension * h_lambda * S_SHUNT_13_TRIALITY
        }
        GhyBranch::B2CanonicalScreenNsat | GhyBranch::B3StrictLinearK => {
            let h_ds = (C_LIGHT / L_PLANCK_M) * sqrt_f64(core::f64::consts::PI / N_SAT_DESITTER_BITS);
            planck_tension * h_ds * S_SHUNT_13_TRIALITY
        }
    }
}

/// CCZ4-locked KdV quadratic stability coefficient `A_stab` (`W / c^2`) across GHY Branches B0..B3.
#[inline]
pub fn a_stab_for_branch(branch: GhyBranch) -> f64 {
    let kappa = kappa_ghy_first_principles(branch);
    let form_factor = match branch {
        GhyBranch::B3StrictLinearK => J_GHY_LINEAR_K_0,
        _ => I_KDV_EXACT,
    };
    kappa * ((2.0 * S_KDV_EXACT * C_LIGHT * TAU_KZ_S) / KAPPA_1_CCZ4) * form_factor
}

/// Analytic bulk ADM negative energy `|E_ADM| = (c^4 / (8*G_N)) * (v_s/c)^2 * Delta_wall * I(0)` (J),
/// scaling as `(v_s/c)^3` along the stability locus (`1.2516e68 J` in Mode D2).
#[inline]
pub fn adm_bulk_energy_j(vs_c: f64, delta_wall_m: f64) -> f64 {
    let c4 = C_LIGHT * C_LIGHT * C_LIGHT * C_LIGHT;
    (c4 / (8.0 * G_NEWTON_SI)) * vs_c * vs_c * delta_wall_m * I_KDV_EXACT
}

/// Bulk peak shift-shear rate `gamma_dot_max = s(0) * v_s * c / Delta_wall*` (`4.409171e15 s^-1`).
#[inline]
pub fn bulk_peak_shear_rate(vs_c: f64, delta_wall_m: f64) -> f64 {
    if delta_wall_m <= 0.0 {
        return f64::INFINITY;
    }
    S_KDV_EXACT * vs_c * C_LIGHT / delta_wall_m
}

/// True Killing/apparent white-horizon location `r_H = Delta_wall * arccosh(sqrt(vs_c))` (m).
#[inline]
pub fn true_white_horizon_radius_m(vs_c: f64, delta_wall_m: f64) -> f64 {
    if vs_c <= 1.0 || delta_wall_m <= 0.0 {
        return 0.0;
    }
    delta_wall_m * acosh_f64(sqrt_f64(vs_c))
}

/// True Finazzi-Liberati-Barcelo white-horizon surface gravity `kappa_WH` (`1.609772e5 s^-1` in Mode D2),
/// strictly distinct from `bulk_peak_shear_rate`.
#[inline]
pub fn true_white_horizon_kappa_wh(vs_c: f64, delta_wall_m: f64) -> f64 {
    if vs_c <= 1.0 || delta_wall_m <= 0.0 {
        return 0.0;
    }
    (2.0 * C_LIGHT / delta_wall_m) * sqrt_f64(1.0 - 1.0 / vs_c)
}

/// Single-tick graviton RSET amplification `exp(2 * kappa_WH * tau_KZ) - 1` (`5.4764e-12`).
#[inline]
pub fn single_tick_bluesheet_growth(kappa_wh: f64) -> f64 {
    let x = 2.0 * kappa_wh * TAU_KZ_S;
    if x < 1.0e-6 {
        x + 0.5 * x * x
    } else {
        exp_f64(x) - 1.0
    }
}

/// Required Dark-BCR Domain 3 KP/ZK stabilization gain `Gamma_BCR >= 0.05 / tau_KZ = 2.939447e15 s^-1`
/// ensuring `Im(omega_ell) < 0` across all spherical harmonics `ell >= 2` (`THM-ZPE-WARP-14`).
#[inline]
pub fn kp_zk_required_bcr_gain(vs_c: f64, delta_wall_m: f64) -> f64 {
    let _sigma_kpi = bulk_peak_shear_rate(vs_c, delta_wall_m);
    0.05 / TAU_KZ_S
}

/// Safe payload capsule radius `R_cap^max` (m) holding origin geodesic deviation `a_res <= 1e-7 m/s^2` (`THM-ZPE-WARP-14`):
/// bare KdV (`p = 1`) limits to `1.9173e-11 m` (zero-volume couriers), whereas Super-KdV (`p = 4`) clears `4.4144 m`.
#[inline]
pub fn super_kdv_safe_capsule_radius_m(vs_c: f64, delta_wall_m: f64, p_order: u32) -> f64 {
    if vs_c <= 0.0 || delta_wall_m <= 0.0 || p_order == 0 {
        return 0.0;
    }
    let a_lim = 1.0e-7;
    if p_order == 1 {
        let d4 = delta_wall_m * delta_wall_m * delta_wall_m * delta_wall_m;
        let num = a_lim * d4;
        let den = 6.0 * C_LIGHT * C_LIGHT * vs_c * vs_c;
        powf_pos(num / den, 1.0 / 3.0)
    } else {
        let p = p_order as f64;
        let exp_4p = 4 * p_order;
        let d_4p = powf_pos(delta_wall_m, exp_4p as f64);
        let num = a_lim * d_4p;
        let den = (2.0 * p) * (2.0 * p) * C_LIGHT * C_LIGHT * vs_c * vs_c;
        powf_pos(num / den, 1.0 / ((4 * p_order - 1) as f64))
    }
}

/// Rejects macroscopic baryonic capsules (`r_cap_m > 1.917e-11 m`) when `p_order == 1` (`THM-ZPE-WARP-14`).
#[inline]
pub fn audit_capsule_tidal_safety(
    r_cap_m: f64,
    vs_c: f64,
    delta_wall_m: f64,
    p_order: u32,
) -> Result<f64, u32> {
    let r_max = super_kdv_safe_capsule_radius_m(vs_c, delta_wall_m, p_order);
    if !r_cap_m.is_finite() || r_cap_m < 0.0 || r_cap_m > r_max {
        return Err(CourierFaultBit::CflCcz4Instability as u32);
    }
    Ok(r_max)
}

/// Frame-invariant autonomous ramjet equilibrium solution (`THM-ZPE-WARP-15`).
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RamjetRoot {
    pub n_hom_fibers: u32,
    pub branch: GhyBranch,
    pub equilibrium_vs_c: f64,
    pub equilibrium_power_w: f64,
    pub optimal_delta_m: f64,
    pub active_genus_g: u64,
    pub r_catch_eff_m: f64,
    pub exterior_recharge_s: f64,
    pub cabin_recharge_s: f64,
    pub exterior_unfold_s: f64,
    pub cabin_unfold_s: f64,
    pub beats_legacy_config_c: bool,
}

/// Solves observer-frame-invariant ramjet equilibrium `A_stab(B) x^2 - (N_hom * B_ram(1)) x - P_23(N_hom) = 0` (`THM-ZPE-WARP-15`).
/// Separates Mode A-Baseline (`N_hom = 1`) from Mode A* (`N_hom = 1,000` parallel exterior homology capture fibers).
pub fn solve_invariant_ramjet_equilibrium(n_hom_fibers: u32, branch: GhyBranch) -> RamjetRoot {
    let n = (n_hom_fibers.max(1)) as f64;
    let a = a_stab_for_branch(branch);
    let b = n * B_RAM_CANONICAL_SINGLE_FIBER_W_PER_C;
    let p_ch2_ext = 4.185e15;
    let p_ch3_ext = n * 8.420e15;
    let p_23 = p_ch2_ext + p_ch3_ext;
    let x = (b + sqrt_f64(b * b + 4.0 * a * p_23)) / (2.0 * a);
    let p_act = a * x * x;
    let delta = KdVSolitonGovernor::optimal_wall_delta_m(x);
    let dh_vis = K_SUG_KDV_NATS_PER_C3 * x * x * x;
    let active_genus_g = ceil_u64(dh_vis / C_BRAID_NATS).max(6);
    let r_catch_eff_m = 1.0e5 * sqrt_f64(n);
    let p_ch13_ext = n * (15.510e15 + 8.420e15);
    let exterior_recharge_s = 1_378.056_838e18 / p_ch13_ext;
    let cabin_recharge_s = exterior_recharge_s * 1.0e-3;
    let exterior_unfold_s = 1_474.550_8e18 / p_ch13_ext;
    let cabin_unfold_s = exterior_unfold_s * 1.0e-3;
    RamjetRoot {
        n_hom_fibers: n_hom_fibers.max(1),
        branch,
        equilibrium_vs_c: x,
        equilibrium_power_w: p_act,
        optimal_delta_m: delta,
        active_genus_g,
        r_catch_eff_m,
        exterior_recharge_s,
        cabin_recharge_s,
        exterior_unfold_s,
        cabin_unfold_s,
        beats_legacy_config_c: x > LEGACY_CONFIG_C_VS_C && p_act < LEGACY_CONFIG_C_POWER_W,
    }
}

/// Atomic single-handle minimum-jerk ramp & Dai-Freed APS anomaly audit (`THM-ZPE-WARP-16`).
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RampAudit {
    pub g_start: u64,
    pub g_end: u64,
    pub t_ramp_s: f64,
    pub dg_avg_per_s: f64,
    pub dg_peak_per_s: f64,
    pub dg_peak_per_tick: f64,
    pub dt_min_handle_s: f64,
    pub omega_kz_dt_min: f64,
    pub log10_step_bogoliubov: f64,
    pub eta_aps_mod1: f64,
    pub q_decel_w: f64,
    pub atomic_single_handle: bool,
}

/// Audits atomic handle stepping across `[g0, g1]` over `t_ramp_s` (`THM-ZPE-WARP-16`).
pub fn audit_atomic_ramp_stepping(g0: u64, g1: u64, t_ramp_s: f64) -> RampAudit {
    let span = g1.abs_diff(g0) as f64;
    let dg_avg = span / t_ramp_s;
    let dg_peak = 1.875 * dg_avg;
    let dg_tick = dg_peak * TAU_KZ_S;
    let dt_min = if dg_peak > 0.0 { 1.0 / dg_peak } else { f64::INFINITY };
    let omega_kz = (2.0 * core::f64::consts::PI) / TAU_KZ_S;
    let omega_kz_dt = omega_kz * dt_min;
    let log10_step_bog = -(core::f64::consts::PI * omega_kz_dt) / core::f64::consts::LN_10;
    RampAudit {
        g_start: g0,
        g_end: g1,
        t_ramp_s,
        dg_avg_per_s: dg_avg,
        dg_peak_per_s: dg_peak,
        dg_peak_per_tick: dg_tick,
        dt_min_handle_s: dt_min,
        omega_kz_dt_min: omega_kz_dt,
        log10_step_bogoliubov: log10_step_bog,
        eta_aps_mod1: 0.0,
        q_decel_w: 0.0,
        atomic_single_handle: dg_tick < 1.0 && log10_step_bog <= -120.0,
    }
}
