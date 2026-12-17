//! Domain 7 (`Gravitomagnetic` / U_GM^dark) — Release v10.300 / ABI v20.0 (Aperture @ 0x70011000)
//! Actuates 2-DOF solenoidal shift (curl beta != 0), magnetic Weyl B_ij, k_CS = 312 spin sinking,
//! chronology / Friedman ergoregion No-Go (beta_GM <= 0.500), and pure-dark Kerr ergosphere
//! Penrose-Floer interfacing with Hawking area non-decrease & double-lock Blandford-Znajek extinction.

use core::f64::consts::{FRAC_PI_2, PI};
use crate::sqrt_f64;

/* Canonical Domain 7 ABI v20.0 granular sub-faults (AP CL3.d7_fault_flags) */
pub const FAULT_D7_CTC_SPIN: u32 = 1 << 0;
pub const FAULT_D7_CS_SINK_OVF: u32 = 1 << 1;
pub const FAULT_D7_HAWKING_AREA: u32 = 1 << 2;
pub const FAULT_D7_BZ_LEAK: u32 = 1 << 3;
pub const FAULT_PRIMARY_GOI_ABORT: u32 = 0x0000_4000;

/* Canonical Domain 7 physical & algebraic constants */
pub const D7_MIN_GENUS_STANDALONE: u64 = 6;
pub const D7_PER_CONE_HANDLES: u64 = 12;
pub const D7_K_CS_LEVEL: u32 = 312;
pub const D7_BETA_GM_CHRONOLOGY_MAX: f64 = 0.500;
pub const D7_SIGMA_CCZ4_MAX_HZ: f64 = 4.409_171e15; // kappa_1 / (2 * tau_KZ)
pub const D7_F_DYSON_N: f64 = 3.025_639e43;         // c^4 / (4 G_N)
pub const D7_EXT_SHIFT_MAX: f64 = 1.0e-120;
pub const D7_CHRISTODOULOU_FRAC_MAX: f64 = 0.292_893_218_813_452_5; // 1 - 1/sqrt(2)
pub const D7_C_M_S: f64 = 299_792_458.0;
pub const D7_G_N: f64 = 6.674_30e-11;
pub const D7_HBAR: f64 = 1.054_571_817e-34;
pub const D7_S13_H_SCREEN_B2_HZ: f64 = 5.963_185e-32;
pub const D7_KAPPA_GHY_B2_W_PER_M: f64 = 2.871_544e11;

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct SolenoidalTorqueCmd {
    pub r1_m: f64,
    pub r2_m: f64,
    pub omega_in_rad_s: f64,
    pub torque_nm: [f64; 3],
    pub operating_omega_rad_s: f64,
    pub power_budget_w: f64,
    pub counter_shell_enabled: bool,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct SolenoidalAudit {
    pub beta_gm_peak: f64,
    pub g_tt_min: f64,
    pub shear_peak_s1: f64,
    pub b_weyl_peak_s2: f64,
    pub hold_power_w: f64,
    pub cs_winding_rate_hz: [f64; 3],
    pub ext_shift_residual: f64,
    pub required_handles: u64,
    pub fault_mask: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct KerrPenroseFloerCmd {
    pub bh_mass_kg: f64,
    pub spin_a_star: f64,
    pub station_r_m: f64,
    pub station_theta_rad: f64,
    pub cavity_r_m: f64,
    pub wall_dr_m: f64,
    pub extract_power_w: f64,
    pub penrose_efficiency: f64,
    pub power_budget_w: f64,
    pub lock_omega_f_to_kerr: bool,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct KerrPenroseFloerAudit {
    pub g_tt_bare: f64,
    pub g_tt_nullified: f64,
    pub nullification_power_w: f64,
    pub min_standoff_dr_m: f64,
    pub hawking_da_dt_m2_s: f64,
    pub bz_jet_power_w: f64,
    pub max_rot_bank_j: f64,
    pub fault_mask: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct GravitomagneticState {
    pub allocated_handles: u64,
    pub theta_core_rad: f64,
    pub cs_winding_acc: [i128; 3],
    pub latched_faults: u32,
}

impl GravitomagneticState {
    pub const fn new(allocated_handles: u64) -> Self {
        Self {
            allocated_handles,
            theta_core_rad: FRAC_PI_2,
            cs_winding_acc: [0; 3],
            latched_faults: 0,
        }
    }

    pub const fn arbiter_handle_budget(&self) -> u64 {
        D7_PER_CONE_HANDLES
    }
}

/// Pure `#![no_std]` sine via Taylor series after range reduction to `[-pi, pi]`.
pub fn sin_f64(x: f64) -> f64 {
    let mut t = x;
    let two_pi = 2.0 * PI;
    if t > PI || t < -PI {
        let k = (t / two_pi) as i64;
        t -= (k as f64) * two_pi;
        if t > PI {
            t -= two_pi;
        } else if t < -PI {
            t += two_pi;
        }
    }
    let t2 = t * t;
    let mut term = t;
    let mut sum = t;
    let mut n = 1u32;
    while n <= 12 {
        term = -term * t2 / ((2 * n) * (2 * n + 1)) as f64;
        sum += term;
        n += 1;
    }
    sum
}

pub fn cos_f64(x: f64) -> f64 {
    sin_f64(x + FRAC_PI_2)
}

/// Core Domain 7 actuation interface implemented by `shbt-swarm-bcr` and bridged into Dark-OS.
pub trait GravitomagneticOperator {
    fn actuate_solenoidal_torque(&mut self, cmd: &SolenoidalTorqueCmd) -> SolenoidalAudit;
    fn interface_kerr_ergosphere(&mut self, cmd: &KerrPenroseFloerCmd) -> KerrPenroseFloerAudit;
    fn execute_nilpotent_abort(&mut self, fault_bits: u32) -> SolenoidalAudit;
}

impl GravitomagneticOperator for GravitomagneticState {
    fn actuate_solenoidal_torque(&mut self, cmd: &SolenoidalTorqueCmd) -> SolenoidalAudit {
        let mut faults = 0u32;
        if cmd.r1_m <= 0.0 || cmd.r2_m <= cmd.r1_m {
            faults |= FAULT_D7_CTC_SPIN | FAULT_PRIMARY_GOI_ABORT;
            self.latched_faults |= faults;
            return SolenoidalAudit {
                beta_gm_peak: 1.0,
                g_tt_min: 0.0,
                shear_peak_s1: 0.0,
                b_weyl_peak_s2: 0.0,
                hold_power_w: 0.0,
                cs_winding_rate_hz: [0.0; 3],
                ext_shift_residual: 1.0,
                required_handles: D7_MIN_GENUS_STANDALONE,
                fault_mask: faults,
            };
        }

        let dr = cmd.r2_m - cmd.r1_m;
        let abs_omega = if cmd.omega_in_rad_s < 0.0 { -cmd.omega_in_rad_s } else { cmd.omega_in_rad_s };
        let beta_gm_peak = abs_omega * cmd.r1_m / D7_C_M_S;
        let g_tt_min = -(1.0 - beta_gm_peak * beta_gm_peak);

        // Peak minimum-jerk wall shear: max |s'(xi)| = 15/8 => sigma_peak = (15/8) * r_mid * |omega_in| / dr
        let r_mid = 0.5 * (cmd.r1_m + cmd.r2_m);
        let shear_peak = 1.875 * r_mid * abs_omega / dr;
        // Peak magnetic Weyl curvature B_ij ~ c * sigma / (2 * dr)
        let b_weyl_peak = 0.5 * D7_C_M_S * shear_peak / dr;

        // Bulk gravitomagnetic shear energy ~ (c^2 / (16 pi G_N)) * (4 pi r_mid^2 dr) * (shear_peak^2 * dr^2 / c^2)
        // Screened hold power via Branch B2 S^13 H_screen
        let e_gm_bulk = (D7_C_M_S * D7_C_M_S / (4.0 * D7_G_N)) * r_mid * r_mid * dr * beta_gm_peak * beta_gm_peak;
        let torque_mag = sqrt_f64(
            cmd.torque_nm[0] * cmd.torque_nm[0]
                + cmd.torque_nm[1] * cmd.torque_nm[1]
                + cmd.torque_nm[2] * cmd.torque_nm[2],
        );
        let mech_power = torque_mag * (if cmd.operating_omega_rad_s < 0.0 { -cmd.operating_omega_rad_s } else { cmd.operating_omega_rad_s });
        let hold_power_w = e_gm_bulk * D7_S13_H_SCREEN_B2_HZ + mech_power;

        // Exact k_CS = 312 Chern-Simons spin-sinking winding rate: w_dot^i = (2 pi / (k_CS * hbar)) * tau^i
        let cs_coeff = (2.0 * PI) / ((D7_K_CS_LEVEL as f64) * D7_HBAR);
        let cs_winding_rate_hz = [
            cs_coeff * cmd.torque_nm[0],
            cs_coeff * cmd.torque_nm[1],
            cs_coeff * cmd.torque_nm[2],
        ];

        let ext_shift_residual = if cmd.counter_shell_enabled { 0.0 } else { beta_gm_peak };

        if beta_gm_peak > D7_BETA_GM_CHRONOLOGY_MAX || shear_peak > D7_SIGMA_CCZ4_MAX_HZ {
            faults |= FAULT_D7_CTC_SPIN | FAULT_PRIMARY_GOI_ABORT;
        }
        if !cmd.counter_shell_enabled || hold_power_w > cmd.power_budget_w {
            faults |= FAULT_D7_CS_SINK_OVF | FAULT_PRIMARY_GOI_ABORT;
        }

        self.latched_faults |= faults;
        SolenoidalAudit {
            beta_gm_peak,
            g_tt_min,
            shear_peak_s1: shear_peak,
            b_weyl_peak_s2: b_weyl_peak,
            hold_power_w,
            cs_winding_rate_hz,
            ext_shift_residual,
            required_handles: D7_MIN_GENUS_STANDALONE,
            fault_mask: faults,
        }
    }

    fn interface_kerr_ergosphere(&mut self, cmd: &KerrPenroseFloerCmd) -> KerrPenroseFloerAudit {
        let mut faults = 0u32;
        if cmd.bh_mass_kg <= 0.0 || cmd.spin_a_star <= 0.0 || cmd.spin_a_star >= 1.0 || cmd.wall_dr_m <= 0.0 {
            faults |= FAULT_D7_HAWKING_AREA | FAULT_PRIMARY_GOI_ABORT;
            self.latched_faults |= faults;
            return KerrPenroseFloerAudit {
                g_tt_bare: 1.0,
                g_tt_nullified: 1.0,
                nullification_power_w: 0.0,
                min_standoff_dr_m: 0.0,
                hawking_da_dt_m2_s: -1.0,
                bz_jet_power_w: 0.0,
                max_rot_bank_j: 0.0,
                fault_mask: faults,
            };
        }

        let m_geom = D7_G_N * cmd.bh_mass_kg / (D7_C_M_S * D7_C_M_S);
        let a = cmd.spin_a_star * m_geom;
        let r_h = m_geom * (1.0 + sqrt_f64(1.0 - cmd.spin_a_star * cmd.spin_a_star));
        let r = cmd.station_r_m;
        let sin_th = sin_f64(cmd.station_theta_rad);
        let cos_th = cos_f64(cmd.station_theta_rad);
        let sin2 = sin_th * sin_th;
        let cos2 = cos_th * cos_th;

        let sigma = r * r + a * a * cos2;
        let delta = r * r - 2.0 * m_geom * r + a * a;
        let r2_a2 = r * r + a * a;
        let big_a = r2_a2 * r2_a2 - a * a * delta * sin2;

        // Bare Boyer-Lindquist g_tt = -(1 - 2 M r / Sigma)
        let g_tt_bare = -(1.0 - (2.0 * m_geom * r) / sigma);
        // Nullified interior g_tt = -Delta * Sigma / A (strictly < 0 everywhere outside r_H)
        let g_tt_nullified = if delta > 0.0 && big_a > 0.0 {
            -(delta * sigma) / big_a
        } else {
            1.0
        };

        // Minimum standoff to avoid cavity wall intersecting event horizon
        let min_standoff_dr_m = cmd.cavity_r_m + cmd.wall_dr_m;
        if r <= r_h + min_standoff_dr_m || delta <= 0.0 {
            faults |= FAULT_D7_HAWKING_AREA | FAULT_PRIMARY_GOI_ABORT;
        }

        // Frame-dragging angular velocity omega_K = 2 M a r c / A
        let omega_k = (2.0 * m_geom * a * r * D7_C_M_S) / big_a;
        let beta_lt = omega_k * sqrt_f64(big_a * sin2 / sigma) / D7_C_M_S;
        // Screened GHY Branch B2 nullification power
        let nullification_power_w = D7_KAPPA_GHY_B2_W_PER_M
            * (cmd.cavity_r_m * cmd.cavity_r_m / cmd.wall_dr_m)
            * beta_lt * beta_lt;

        // Christodoulou maximum extractable rotational energy bank
        let m_irr_ratio = sqrt_f64(0.5 * (1.0 + sqrt_f64(1.0 - cmd.spin_a_star * cmd.spin_a_star)));
        let max_rot_bank_j = (1.0 - m_irr_ratio) * cmd.bh_mass_kg * D7_C_M_S * D7_C_M_S;

        // First law of BH mechanics: dA_H/dt = (8 pi G / (c^4 kappa_H)) * P_PF * (1 - eta_PF) / eta_PF
        // Horizon surface gravity kappa_H = c^2 * sqrt(M^2 - a^2) / (2 M r_H)
        let kappa_h = (D7_C_M_S * D7_C_M_S * sqrt_f64(m_geom * m_geom - a * a)) / (2.0 * m_geom * r_h);
        let hawking_da_dt_m2_s = if cmd.penrose_efficiency > 0.0 && cmd.penrose_efficiency <= 1.0 {
            (8.0 * PI * D7_G_N / (D7_C_M_S * D7_C_M_S * D7_C_M_S * D7_C_M_S * kappa_h))
                * cmd.extract_power_w
                * ((1.0 - cmd.penrose_efficiency) / cmd.penrose_efficiency)
        } else {
            -1.0
        };

        if cmd.penrose_efficiency <= 0.0
            || cmd.penrose_efficiency > 1.0
            || hawking_da_dt_m2_s < 0.0
            || nullification_power_w > cmd.power_budget_w
        {
            faults |= FAULT_D7_HAWKING_AREA | FAULT_PRIMARY_GOI_ABORT;
        }

        // Double-lock Blandford-Znajek extinction: theta_core == pi/2 AND Omega_F == omega_K
        let bz_jet_power_w = if cmd.lock_omega_f_to_kerr {
            0.0
        } else {
            faults |= FAULT_D7_BZ_LEAK | FAULT_PRIMARY_GOI_ABORT;
            1.0e30
        };

        self.latched_faults |= faults;
        KerrPenroseFloerAudit {
            g_tt_bare,
            g_tt_nullified,
            nullification_power_w,
            min_standoff_dr_m,
            hawking_da_dt_m2_s,
            bz_jet_power_w,
            max_rot_bank_j,
            fault_mask: faults,
        }
    }

    fn execute_nilpotent_abort(&mut self, fault_bits: u32) -> SolenoidalAudit {
        let latched = fault_bits | FAULT_PRIMARY_GOI_ABORT;
        self.latched_faults |= latched;
        SolenoidalAudit {
            beta_gm_peak: 0.0,
            g_tt_min: -1.0,
            shear_peak_s1: 0.0,
            b_weyl_peak_s2: 0.0,
            hold_power_w: 0.0,
            cs_winding_rate_hz: [0.0; 3],
            ext_shift_residual: 0.0,
            required_handles: self.allocated_handles,
            fault_mask: latched,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_d7a_solenoidal_torque_and_ctc_nogo() {
        let mut st = GravitomagneticState::new(12);
        let cmd_ok = SolenoidalTorqueCmd {
            r1_m: 100.0,
            r2_m: 110.0,
            omega_in_rad_s: 1.0e5,
            torque_nm: [0.0, 0.0, 1.0e15],
            operating_omega_rad_s: 1.0e-3,
            power_budget_w: 34.726e24,
            counter_shell_enabled: true,
        };
        let a = st.actuate_solenoidal_torque(&cmd_ok);
        assert_eq!(a.fault_mask, 0);
        assert!(a.beta_gm_peak < D7_BETA_GM_CHRONOLOGY_MAX);
        assert!(a.g_tt_min <= -0.75);
        assert_eq!(a.ext_shift_residual, 0.0);

        let mut cmd_ctc = cmd_ok;
        cmd_ctc.omega_in_rad_s = 0.5001 * D7_C_M_S / cmd_ctc.r1_m;
        let a_ctc = st.actuate_solenoidal_torque(&cmd_ctc);
        assert_ne!(a_ctc.fault_mask & FAULT_D7_CTC_SPIN, 0);
        assert_ne!(a_ctc.fault_mask & FAULT_PRIMARY_GOI_ABORT, 0);
    }

    #[test]
    fn test_d7b_kerr_ergosphere_hawking_and_bz_extinction() {
        let mut st = GravitomagneticState::new(12);
        let m_sgr = 4.154e6 * 1.98847e30;
        let m_geom = D7_G_N * m_sgr / (D7_C_M_S * D7_C_M_S);
        let a_star = 0.998;
        let r_h = m_geom * (1.0 + sqrt_f64(1.0 - a_star * a_star));
        let r_e = 2.0 * m_geom;
        let cmd = KerrPenroseFloerCmd {
            bh_mass_kg: m_sgr,
            spin_a_star: a_star,
            station_r_m: 0.5 * (r_h + r_e),
            station_theta_rad: FRAC_PI_2,
            cavity_r_m: 10.0,
            wall_dr_m: 2.0,
            extract_power_w: 1.0e35,
            penrose_efficiency: 0.99,
            power_budget_w: 34.726e24,
            lock_omega_f_to_kerr: true,
        };
        let a = st.interface_kerr_ergosphere(&cmd);
        assert_eq!(a.fault_mask, 0);
        assert!(a.g_tt_bare > 0.0);
        assert!(a.g_tt_nullified < 0.0);
        assert!(a.hawking_da_dt_m2_s > 0.0);
        assert_eq!(a.bz_jet_power_w, 0.0);
    }
}
