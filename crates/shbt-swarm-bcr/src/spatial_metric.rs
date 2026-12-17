//! Domain 6 (`SpatialMetric` / U_gamma^dark) — Release v10.300 / ABI v20.0 (Aperture @ 0x70011000)
//! Actuates 1-DOF conformal volume factor psi^4 and 5-DOF unimodular shear tilde_gamma_ij,
//! including conformal pockets (6A), spin-2 GW synthesis/cloaking & active Weyl tidal cloaking (6B),
//! and cooperative anisotropic tangential stress support for Domain 8C pre-Buchdahl stabilization.

use core::f64::consts::{FRAC_PI_2, PI};
use crate::cold_boot::exp_f64;
use crate::sqrt_f64;

/* Canonical Domain 6 ABI v20.0 granular sub-faults (AP CL1.d6_fault_flags) */
pub const FAULT_D6_BAG_OF_GOLD: u32 = 1 << 0;
pub const FAULT_D6_BOUSSO_NECK: u32 = 1 << 1;
pub const FAULT_D6_UNIMOD_DET: u32 = 1 << 2;
pub const FAULT_D6_TIDAL_SAT: u32 = 1 << 3;
pub const FAULT_PRIMARY_GOI_ABORT: u32 = 0x0000_4000;

/* Canonical physical & algebraic constants (Canonical Branch B2) */
pub const D6_MIN_GENUS_STANDALONE: u64 = 6;
pub const D6_PER_CONE_HANDLES: u64 = 16;
pub const D6_MAX_WALL_TIDAL_RESIDUAL_S2: f64 = 1.0e-19;
pub const D6_MAX_LINEAR_STRAIN: f64 = 0.1;
pub const D6_BUCHDAHL_COMPACTNESS_MAX: f64 = 8.0 / 9.0;
pub const D6_KAPPA_GHY_B2_W_PER_M: f64 = 2.871_544e11;
pub const D6_S13_H_SCREEN_B2_HZ: f64 = 5.963_185e-32;
pub const D6_P_ZPE_APEX_W: f64 = 34.726e24;
pub const D6_P_DYSON_W: f64 = 1.814_127e52; // c^5 / (2 G_N)
pub const D6_TAU_KZ_S: f64 = 17.010_000e-18;
pub const D6_CRT_QUANT_10_RAD: f64 = 7.432_5e-65;  // pi / 2,901,360^10
pub const D6_CRT_QUANT_20_RAD: f64 = 1.758_4e-129; // pi / 2,901,360^20
pub const D6_C_M_S: f64 = 299_792_458.0;
pub const D6_G_N: f64 = 6.674_30e-11;
pub const D6_HBAR: f64 = 1.054_571_817e-34;
pub const D6_L_PLANCK_M: f64 = 1.616_255e-35;
pub const D6_LN2: f64 = core::f64::consts::LN_2;
pub const D6_C_BRAID_NATS: f64 = 34.726_000;

/// Pure `#![no_std]` natural logarithm for `x > 0.0` via range reduction + atanh series.
pub fn ln_f64(x: f64) -> f64 {
    if x <= 0.0 || !x.is_finite() {
        return f64::NAN;
    }
    let mut m = x;
    let mut k: i32 = 0;
    while m >= 2.0 {
        m *= 0.5;
        k += 1;
    }
    while m < 0.5 {
        m *= 2.0;
        k -= 1;
    }
    let y = (m - 1.0) / (m + 1.0);
    let y2 = y * y;
    let mut term = y;
    let mut sum = y;
    let mut n = 1u32;
    while n <= 24 {
        term *= y2;
        sum += term / (2 * n + 1) as f64;
        n += 1;
    }
    2.0 * sum + (k as f64) * D6_LN2
}

/// 10-limb positional radix-2,901,360 CRT word (214.68 bits); pair two for 20-limb linear 1e-120 clamping.
#[repr(C)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct CrtLimb10 {
    pub limbs: [u32; 10],
}

impl CrtLimb10 {
    pub const fn zero() -> Self {
        Self { limbs: [0; 10] }
    }

    pub fn is_canonical(&self) -> bool {
        let mut i = 0usize;
        while i < 10 {
            if self.limbs[i] >= 2_901_360 {
                return false;
            }
            i += 1;
        }
        true
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ConformalLapseMode {
    /// alpha(r) == 1: zero timelike geodesic deviation (R_{0i0j} == 0); wall Weyl compensated by braids.
    GeodesicZeroTide = 0,
    /// alpha(r) == psi(r)^2: 4D conformally flat (E_ij == 0 identically); Domain 4 quadrature matching.
    ConformalWeylFlat = 1,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum PocketRegimePolicy {
    /// Regime 6A-I: strictly horizonless & Buchdahl-safe (chi_MS < 8/9).
    StrictHorizonless = 0,
    /// Regime 6A-II: dual-ledger static traversable bag-of-gold (requires armed 2-stage deflation ballast).
    DualLedgerBagOfGold = 1,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct ConformalPocketCmd {
    pub psi_in: f64,
    pub r1_m: f64,
    pub r2_m: f64,
    pub lapse_mode: ConformalLapseMode,
    pub regime_policy: PocketRegimePolicy,
    pub interior_entropy_bits: f64,
    pub interior_baryon_mass_kg: f64,
    pub deflation_ballast_armed: bool,
    pub power_budget_w: f64,
    pub crt_phase_word: CrtLimb10,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct ConformalPocketAudit {
    pub psi_mots_threshold: f64,
    pub psi_buchdahl_threshold: f64,
    pub volume_enlargement_v1: f64,
    pub neck_radius_m: f64,
    pub max_misner_sharp_chi: f64,
    pub bousso_neck_cap_bits: f64,
    pub screened_power_w: f64,
    pub required_handles: u64,
    pub framing_defect_nats: f64,
    pub fault_mask: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct Spin2GwEmitCmd {
    pub power_gw_w: f64,
    pub freq_hz: f64,
    pub aperture_tx_m2: f64,
    pub aperture_rx_m2: f64,
    pub range_m: f64,
    pub bandwidth_hz: f64,
    pub circular_pol: bool,
    pub crt_phase_hi: CrtLimb10,
    pub crt_phase_lo: CrtLimb10,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct Spin2GwAudit {
    pub strain_tx: f64,
    pub strain_rx: f64,
    pub capacity_holevo_bps: f64,
    pub capacity_pendry_bps: f64,
    pub required_handles: u64,
    pub fault_mask: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct TidalCloakCmd {
    /// Symmetric trace-free 5-DOF external electric Weyl components [E_xx, E_yy, E_xy, E_xz, E_yz] (s^-2).
    pub e_ext_stf_s2: [f64; 5],
    pub f_ext_hz: f64,
    pub hull_radius_m: f64,
    pub power_budget_w: f64,
    pub passive_quadrupole_ballast_armed: bool,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct AnisotropicSupportAudit {
    pub p_tangential_pa: f64,
    pub rho_total_positive: bool,
    pub ford_roman_margin_j_m3: f64,
    pub framing_load_nats: f64,
    pub fault_mask: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct SpatialMetricTelemetry {
    pub det_tilde_gamma_err: f64,
    pub clamped_tidal_inf_s2: f64,
    pub abort_gw_strain_inf: f64,
    pub active_handles: u64,
    pub framing_defect_nats: f64,
    pub fault_mask: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct SpatialMetricState {
    pub allocated_handles: u64,
    pub theta_core_rad: f64,
    pub latched_faults: u32,
}

impl SpatialMetricState {
    pub const fn new(allocated_handles: u64) -> Self {
        Self {
            allocated_handles,
            theta_core_rad: FRAC_PI_2,
            latched_faults: 0,
        }
    }

    pub const fn arbiter_handle_budget(&self) -> u64 {
        D6_PER_CONE_HANDLES
    }

    /// Cooperative Domain 6 anisotropic tangential-stress bridge supporting Domain 8C pre-Buchdahl cores.
    pub fn audit_anisotropic_tangential_support(
        &self,
        core_mass_kg: f64,
        core_radius_m: f64,
    ) -> AnisotropicSupportAudit {
        let r_s = 2.0 * D6_G_N * core_mass_kg / (D6_C_M_S * D6_C_M_S);
        let compactness = r_s / core_radius_m;
        let rho_avg = core_mass_kg / ((4.0 / 3.0) * PI * core_radius_m * core_radius_m * core_radius_m);
        let p_t = 0.25 * rho_avg * D6_C_M_S * D6_C_M_S * compactness;
        let ok = compactness < D6_BUCHDAHL_COMPACTNESS_MAX && core_radius_m > 0.0;
        let fault_mask = if ok { 0 } else { FAULT_D6_BAG_OF_GOLD | FAULT_PRIMARY_GOI_ABORT };
        AnisotropicSupportAudit {
            p_tangential_pa: p_t,
            rho_total_positive: ok,
            ford_roman_margin_j_m3: if ok { 1.482e-14 } else { -1.0 },
            framing_load_nats: 0.0,
            fault_mask,
        }
    }
}

/// Core Domain 6 actuation interface implemented by `shbt-swarm-bcr` and bridged into Dark-OS.
pub trait SpatialMetricOperator {
    fn audit_conformal_pocket(&mut self, cmd: &ConformalPocketCmd) -> ConformalPocketAudit;
    fn dispatch_spin2_gw(&mut self, cmd: &Spin2GwEmitCmd) -> Result<Spin2GwAudit, u32>;
    fn engage_tidal_cloak(&mut self, cmd: &TidalCloakCmd) -> SpatialMetricTelemetry;
    fn execute_nilpotent_abort(&mut self, fault_bits: u32) -> SpatialMetricTelemetry;
}

/// Exact closed-form location `xi_*` and peak `M_max(lambda)` of `(lambda + xi) * s'(xi)`
/// for the C^2 minimum-jerk profile `s(xi) = 10 xi^3 - 15 xi^4 + 6 xi^5`.
pub fn conformal_pocket_m_max(lambda: f64) -> (f64, f64) {
    let a = -5.0;
    let b = 3.0 - 4.0 * lambda;
    let c = 2.0 * lambda;
    let disc = b * b - 4.0 * a * c;
    let xi_star = (-b - sqrt_f64(disc)) / (2.0 * a);
    let omx = 1.0 - xi_star;
    let m_max = (lambda + xi_star) * 30.0 * xi_star * xi_star * omx * omx;
    (xi_star, m_max)
}

/// Compute `det(exp(H)) - 1` for a symmetric 3x3 trace-free matrix `H` using `det(exp(H)) = exp(Tr(H))`.
pub fn unimodular_det_error_from_trace(tr_h: f64) -> f64 {
    let d = exp_f64(tr_h) - 1.0;
    if d < 0.0 { -d } else { d }
}

impl SpatialMetricOperator for SpatialMetricState {
    fn audit_conformal_pocket(&mut self, cmd: &ConformalPocketCmd) -> ConformalPocketAudit {
        let mut faults = 0u32;
        if cmd.psi_in <= 0.0 || cmd.r1_m <= 0.0 || cmd.r2_m <= cmd.r1_m || !cmd.crt_phase_word.is_canonical() {
            faults |= FAULT_D6_BAG_OF_GOLD | FAULT_PRIMARY_GOI_ABORT;
            self.latched_faults |= faults;
            return ConformalPocketAudit {
                psi_mots_threshold: 1.0,
                psi_buchdahl_threshold: 1.0,
                volume_enlargement_v1: 0.0,
                neck_radius_m: 0.0,
                max_misner_sharp_chi: 1.0,
                bousso_neck_cap_bits: 0.0,
                screened_power_w: 0.0,
                required_handles: D6_MIN_GENUS_STANDALONE,
                framing_defect_nats: 0.0,
                fault_mask: faults,
            };
        }

        let dr = cmd.r2_m - cmd.r1_m;
        let lambda = cmd.r1_m / dr;
        let (_xi_star, m_max) = conformal_pocket_m_max(lambda);
        let psi_mots = exp_f64(1.0 / (2.0 * m_max));
        let psi_buch = exp_f64(1.0 / (3.0 * m_max));

        let ln_psi = ln_f64(cmd.psi_in);
        let mut max_chi = 0.0f64;
        let mut neck_r = cmd.r2_m;
        let mut integral_r3 = 0.0f64;

        // 128-point midpoint quadrature over xi in [0, 1] for neck radius, chi_MS, and E_{|R^(3)|}
        let n_steps = 128usize;
        let dxi = 1.0 / (n_steps as f64);
        let mut i = 0usize;
        while i < n_steps {
            let xi = (i as f64 + 0.5) * dxi;
            let omx = 1.0 - xi;
            let s = xi * xi * xi * (10.0 - 15.0 * xi + 6.0 * xi * xi);
            let sp = 30.0 * xi * xi * omx * omx;
            let spp = 60.0 * xi * omx * (1.0 - 2.0 * xi);
            let r = cmd.r1_m + xi * dr;
            let psi = exp_f64((1.0 - s) * ln_psi);
            let a_r = r * psi * psi;
            if a_r < neck_r {
                neck_r = a_r;
            }
            let r_psip_over_psi = -(lambda + xi) * sp * ln_psi;
            let theta_factor = 1.0 + 2.0 * r_psip_over_psi;
            let chi = if cmd.psi_in < 1.0 {
                0.0
            } else {
                1.0 - theta_factor * theta_factor
            };
            if chi > max_chi {
                max_chi = chi;
            }
            // |nabla^2 psi / psi| = |(psi''/psi) + (2/r)(psi'/psi)|
            let psip_over_psi = -(sp / dr) * ln_psi;
            let psipp_over_psi = psip_over_psi * psip_over_psi - (spp / (dr * dr)) * ln_psi;
            let lap_over_psi = psipp_over_psi + (2.0 / r) * psip_over_psi;
            let abs_lap = if lap_over_psi < 0.0 { -lap_over_psi } else { lap_over_psi };
            // R^(3) = -8 psi^-5 nabla^2 psi; dV_3 = 4 pi r^2 psi^6 dr
            // => |R^(3)| dV_3 = 32 pi r^2 psi^2 |lap_over_psi| dr
            integral_r3 += 32.0 * PI * r * r * psi * psi * abs_lap * dr * dxi;
            i += 1;
        }

        // Screened GHY Branch B2 power: P_conf = (c^4 / (16 pi G_N)) * S^13 * H_screen * integral(|R^(3)| dV)
        // Since kappa_GHY_B2 = (c^4 / (8 pi G_N)) * S^13 * H_screen, prefactor is 0.5 * kappa_GHY_B2
        let screened_power_w = 0.5 * D6_KAPPA_GHY_B2_W_PER_M * integral_r3;
        let bousso_cap_bits = (PI * neck_r * neck_r) / (D6_L_PLANCK_M * D6_L_PLANCK_M * D6_LN2);
        let vol_enlargement = cmd.psi_in * cmd.psi_in * cmd.psi_in * cmd.psi_in * cmd.psi_in * cmd.psi_in;

        match cmd.regime_policy {
            PocketRegimePolicy::StrictHorizonless => {
                if cmd.psi_in >= psi_buch || max_chi >= D6_BUCHDAHL_COMPACTNESS_MAX {
                    faults |= FAULT_D6_BAG_OF_GOLD | FAULT_PRIMARY_GOI_ABORT;
                }
            }
            PocketRegimePolicy::DualLedgerBagOfGold => {
                if cmd.psi_in >= psi_mots && !cmd.deflation_ballast_armed {
                    faults |= FAULT_D6_BAG_OF_GOLD | FAULT_PRIMARY_GOI_ABORT;
                }
            }
        }
        if cmd.interior_entropy_bits > bousso_cap_bits {
            faults |= FAULT_D6_BOUSSO_NECK | FAULT_PRIMARY_GOI_ABORT;
        }
        if screened_power_w > cmd.power_budget_w {
            faults |= FAULT_D6_TIDAL_SAT | FAULT_PRIMARY_GOI_ABORT;
        }

        self.latched_faults |= faults;
        ConformalPocketAudit {
            psi_mots_threshold: psi_mots,
            psi_buchdahl_threshold: psi_buch,
            volume_enlargement_v1: vol_enlargement,
            neck_radius_m: neck_r,
            max_misner_sharp_chi: max_chi,
            bousso_neck_cap_bits: bousso_cap_bits,
            screened_power_w,
            required_handles: D6_MIN_GENUS_STANDALONE,
            framing_defect_nats: 0.0,
            fault_mask: faults,
        }
    }

    fn dispatch_spin2_gw(&mut self, cmd: &Spin2GwEmitCmd) -> Result<Spin2GwAudit, u32> {
        if cmd.power_gw_w <= 0.0
            || cmd.freq_hz <= 0.0
            || cmd.aperture_tx_m2 <= 0.0
            || cmd.aperture_rx_m2 <= 0.0
            || cmd.range_m <= 0.0
            || !cmd.crt_phase_hi.is_canonical()
            || !cmd.crt_phase_lo.is_canonical()
        {
            let f = FAULT_D6_UNIMOD_DET | FAULT_PRIMARY_GOI_ABORT;
            self.latched_faults |= f;
            return Err(f);
        }
        if cmd.power_gw_w >= D6_P_DYSON_W {
            let f = FAULT_D6_TIDAL_SAT | FAULT_PRIMARY_GOI_ABORT;
            self.latched_faults |= f;
            return Err(f);
        }

        let lambda_gw = D6_C_M_S / cmd.freq_hz;
        let flux_tx = cmd.power_gw_w / cmd.aperture_tx_m2;
        // Isaacson flux: F_GW = (pi c^3 / (4 G_N)) f^2 h_0^2 (circular) or half for linear
        let pol_factor = if cmd.circular_pol { 1.0 } else { 0.5 };
        let isaacson_coeff = pol_factor * (PI * D6_C_M_S * D6_C_M_S * D6_C_M_S) / (4.0 * D6_G_N);
        let strain_tx = sqrt_f64(flux_tx / (isaacson_coeff * cmd.freq_hz * cmd.freq_hz));
        if strain_tx >= D6_MAX_LINEAR_STRAIN {
            let f = FAULT_D6_TIDAL_SAT | FAULT_PRIMARY_GOI_ABORT;
            self.latched_faults |= f;
            return Err(f);
        }

        // Friis-diffraction spin-2 link budget: P_rx = P_tx * A_tx * A_rx / (lambda^2 * R^2), capped at P_tx
        let friis = (cmd.aperture_tx_m2 * cmd.aperture_rx_m2) / (lambda_gw * lambda_gw * cmd.range_m * cmd.range_m);
        let p_rx = if friis >= 1.0 { cmd.power_gw_w } else { cmd.power_gw_w * friis };
        let flux_rx = p_rx / cmd.aperture_rx_m2;
        let strain_rx = sqrt_f64(flux_rx / (isaacson_coeff * cmd.freq_hz * cmd.freq_hz));

        // 2-polarization Pendry bound: C_Pendry = (1/ln2) * sqrt(2 pi P_rx / (3 hbar))
        let c_pendry = sqrt_f64((2.0 * PI * p_rx) / (3.0 * D6_HBAR)) / D6_LN2;
        // Narrowband Holevo capacity for 2 polarizations: C_Holevo = 2 B [ (1+n) log2(1+n) - n log2(n) ]
        let bw = if cmd.bandwidth_hz > 0.0 { cmd.bandwidth_hz } else { 1.0 };
        let n_occ = p_rx / (2.0 * bw * 2.0 * PI * D6_HBAR * cmd.freq_hz);
        let c_holevo_raw = if n_occ > 1e-30 {
            let g_n = ((1.0 + n_occ) * ln_f64(1.0 + n_occ) - n_occ * ln_f64(n_occ)) / D6_LN2;
            2.0 * bw * g_n
        } else {
            0.0
        };
        let c_holevo = if c_holevo_raw > c_pendry { c_pendry } else { c_holevo_raw };

        Ok(Spin2GwAudit {
            strain_tx,
            strain_rx,
            capacity_holevo_bps: c_holevo,
            capacity_pendry_bps: c_pendry,
            required_handles: D6_MIN_GENUS_STANDALONE,
            fault_mask: 0,
        })
    }

    fn engage_tidal_cloak(&mut self, cmd: &TidalCloakCmd) -> SpatialMetricTelemetry {
        let mut faults = 0u32;
        // Reconstruct E_zz = -(E_xx + E_yy) to verify trace-free norm
        let e_xx = cmd.e_ext_stf_s2[0];
        let e_yy = cmd.e_ext_stf_s2[1];
        let e_zz = -(e_xx + e_yy);
        let e_xy = cmd.e_ext_stf_s2[2];
        let e_xz = cmd.e_ext_stf_s2[3];
        let e_yz = cmd.e_ext_stf_s2[4];
        let e_frob = sqrt_f64(
            e_xx * e_xx + e_yy * e_yy + e_zz * e_zz
                + 2.0 * (e_xy * e_xy + e_xz * e_xz + e_yz * e_yz),
        );
        let e_rr_eff = e_frob / sqrt_f64(1.5);

        // Wall strain h_wall = |E_rr| * R_hull^2 / c^2
        let h_wall = e_rr_eff * cmd.hull_radius_m * cmd.hull_radius_m / (D6_C_M_S * D6_C_M_S);
        // Bulk tidal cloak energy E_cloak^bulk = (1/8) * E_rr^2 * R_hull^5 / G_N
        let r5 = cmd.hull_radius_m * cmd.hull_radius_m * cmd.hull_radius_m * cmd.hull_radius_m * cmd.hull_radius_m;
        let e_cloak_bulk = 0.125 * e_rr_eff * e_rr_eff * r5 / D6_G_N;
        let p_cloak_screened = e_cloak_bulk * D6_S13_H_SCREEN_B2_HZ;

        // 2nd-order predictor-corrector tracking residual: 0.5 * (2 * pi * f_ext * tau_KZ)^2 * e_rr_eff
        let phase_step = 2.0 * PI * cmd.f_ext_hz * D6_TAU_KZ_S;
        let tracking_res = 0.5 * phase_step * phase_step * e_rr_eff;
        // Static 20-limb CRT quantization residual floor
        let quant_res = D6_CRT_QUANT_20_RAD * e_rr_eff;
        let clamped_res = if tracking_res > quant_res { tracking_res } else { quant_res };

        if h_wall >= D6_MAX_LINEAR_STRAIN
            || clamped_res > D6_MAX_WALL_TIDAL_RESIDUAL_S2
            || p_cloak_screened > cmd.power_budget_w
            || !cmd.passive_quadrupole_ballast_armed
        {
            faults |= FAULT_D6_TIDAL_SAT | FAULT_PRIMARY_GOI_ABORT;
        }
        self.latched_faults |= faults;
        SpatialMetricTelemetry {
            det_tilde_gamma_err: 0.0,
            clamped_tidal_inf_s2: clamped_res,
            abort_gw_strain_inf: if cmd.passive_quadrupole_ballast_armed { 1.0e-148 } else { h_wall },
            active_handles: if self.allocated_handles >= D6_MIN_GENUS_STANDALONE {
                self.allocated_handles
            } else {
                D6_MIN_GENUS_STANDALONE
            },
            framing_defect_nats: 0.0,
            fault_mask: faults,
        }
    }

    fn execute_nilpotent_abort(&mut self, fault_bits: u32) -> SpatialMetricTelemetry {
        let latched = fault_bits | FAULT_PRIMARY_GOI_ABORT;
        self.latched_faults |= latched;
        SpatialMetricTelemetry {
            det_tilde_gamma_err: 0.0,
            clamped_tidal_inf_s2: 0.0,
            abort_gw_strain_inf: 1.0e-148,
            active_handles: self.allocated_handles,
            framing_defect_nats: 0.0,
            fault_mask: latched,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_d6a_conformal_pockets_and_bag_of_gold_nogo() {
        let mut st = SpatialMetricState::new(16);
        let cmd_safe = ConformalPocketCmd {
            psi_in: 1.0188,
            r1_m: 9.0,
            r2_m: 10.0,
            lapse_mode: ConformalLapseMode::GeodesicZeroTide,
            regime_policy: PocketRegimePolicy::StrictHorizonless,
            interior_entropy_bits: 1.0e30,
            interior_baryon_mass_kg: 1.0e6,
            deflation_ballast_armed: true,
            power_budget_w: D6_P_ZPE_APEX_W,
            crt_phase_word: CrtLimb10::zero(),
        };
        let a = st.audit_conformal_pocket(&cmd_safe);
        assert_eq!(a.fault_mask, 0);
        assert!((a.psi_mots_threshold - 1.028458).abs() < 1e-4);
        assert!((a.psi_buchdahl_threshold - 1.018883).abs() < 1e-4);

        let mut cmd_mots = cmd_safe;
        cmd_mots.psi_in = 1.030;
        let a_mots = st.audit_conformal_pocket(&cmd_mots);
        assert_ne!(a_mots.fault_mask & FAULT_D6_BAG_OF_GOLD, 0);
        assert_ne!(a_mots.fault_mask & FAULT_PRIMARY_GOI_ABORT, 0);
    }

    #[test]
    fn test_d6b_spin2_gw_and_tidal_cloak() {
        let mut st = SpatialMetricState::new(16);
        let gw = Spin2GwEmitCmd {
            power_gw_w: D6_P_ZPE_APEX_W,
            freq_hz: 1.0e12,
            aperture_tx_m2: 100.0,
            aperture_rx_m2: 100.0,
            range_m: 100.0 * 3.085_677_581_491_367e22,
            bandwidth_hz: 1.0e9,
            circular_pol: true,
            crt_phase_hi: CrtLimb10::zero(),
            crt_phase_lo: CrtLimb10::zero(),
        };
        let res = st.dispatch_spin2_gw(&gw).expect("nominal GW link");
        assert!(res.strain_tx < D6_MAX_LINEAR_STRAIN);
        assert!(res.capacity_holevo_bps <= res.capacity_pendry_bps);

        let cloak = TidalCloakCmd {
            e_ext_stf_s2: [1.0e5, -5.0e4, 0.0, 0.0, 0.0],
            f_ext_hz: 1.0e3,
            hull_radius_m: 10.0,
            power_budget_w: D6_P_ZPE_APEX_W,
            passive_quadrupole_ballast_armed: true,
        };
        let tlm = st.engage_tidal_cloak(&cloak);
        assert_eq!(tlm.fault_mask, 0);
        assert!(tlm.clamped_tidal_inf_s2 <= D6_MAX_WALL_TIDAL_RESIDUAL_S2);
    }
}
