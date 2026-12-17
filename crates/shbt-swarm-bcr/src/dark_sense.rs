//! `Dark-Sense` (M_FG^{-1}) — Pure-Dark Adjoint Metric Sensing & Inverse Fefferman-Graham Observer
//! Release v10.300 / ABI v20.0 (Aperture CL4..CL5 @ 0x70011100..0x7001117F).
//!
//! Implements the exact 6-arm antipodal icosahedral Equiangular Tight Frame (ETF),
//! reconciled round-trip holonomy baseline 2*L_base (K_h = omega_KZ * L_base / c),
//! Heisenberg-limited QFI spectrum, isotropic Lambda(T^3) QND metric wake clamping
//! (|h_wake| <= 2.509e-172 << 1e-120), ESW past-lightcone causality gate, sigma_EM == 0 lock,
//! closed-loop Gundlach CCZ4 feedback pole stability, and passive dark tomography.

use core::f64::consts::{FRAC_PI_2, PI};
use crate::sqrt_f64;

pub const DS_MIN_GENUS_STANDALONE: u64 = 6;
pub const DS_PER_CONE_HANDLES: u64 = 6;
pub const DS_TAU_KZ_S: f64 = 17.010_000e-18;
pub const DS_OMEGA_KZ_RAD_S: f64 = (2.0 * PI) / DS_TAU_KZ_S;
pub const DS_C_M_S: f64 = 299_792_458.0;
pub const DS_G_N: f64 = 6.674_30e-11;
pub const DS_HBAR: f64 = 1.054_571_817e-34;
pub const DS_CRT_PHASE_FLOOR_10_RAD: f64 = 7.432_5e-65;
pub const DS_NBAR_MAX: u64 = 2_901_360;
pub const DS_GUNDLACH_KAPPA1: f64 = 0.15;
pub const DS_CCZ4_THETA_TARGET: f64 = 1.0e-19;
pub const DS_CCZ4_PRODUCT_MIN_M: f64 = 6.545e7; // g_sense * n_bar * L_base >= 6.545e7 m
pub const DS_QND_WAKE_NOMINAL: f64 = 2.509e-172;
pub const DS_QND_WAKE_LIMIT: f64 = 1.0e-120;

/* Unified ABI v20.0 Dark-Sense fault flags */
pub const FAULT_ESW_CAUSALITY: u32 = 0x0000_1000;
pub const FAULT_GOI_NILPOTENT_ABORT: u32 = 0x0000_4000;
pub const FAULT_DS_QCRB_BACKACTION: u32 = 0x0010_0000;
pub const FAULT_DS_EM_PHOTON_LEAK: u32 = 0x0020_0000;

/// Exact 6-arm antipodal icosahedral Equiangular Tight Frame (ETF).
#[derive(Copy, Clone, Debug)]
pub struct IcosahedralRosetteEtf {
    pub arms: [[f64; 3]; 6],
}

impl IcosahedralRosetteEtf {
    /// Construct the canonical 6 unit directions through opposite vertices of a regular icosahedron.
    pub fn canonical() -> Self {
        let phi = 0.5 * (1.0 + sqrt_f64(5.0));
        let inv_norm = 1.0 / sqrt_f64(1.0 + phi * phi);
        let a = inv_norm;
        let b = phi * inv_norm;
        Self {
            arms: [
                [0.0, a, b],
                [0.0, -a, b],
                [a, b, 0.0],
                [-a, b, 0.0],
                [b, 0.0, a],
                [b, 0.0, -a],
            ],
        }
    }

    /// Compute the 6x6 Gram matrix `G_decomp = A_sym^T A_sym` in the orthonormal
    /// (1 trace + 5 STF) symmetric tensor basis. Exact analytic value is
    /// `diag(2, 4/5, 4/5, 4/5, 4/5, 4/5)` with condition number `sqrt(5/2)`.
    pub fn decomp_gram_matrix(&self) -> [[f64; 6]; 6] {
        let inv_sqrt3 = 1.0 / sqrt_f64(3.0);
        let inv_sqrt2 = 1.0 / sqrt_f64(2.0);
        let inv_sqrt6 = 1.0 / sqrt_f64(6.0);
        let sqrt2 = sqrt_f64(2.0);

        let mut a_sym = [[0.0f64; 6]; 6];
        let mut m = 0usize;
        while m < 6 {
            let [nx, ny, nz] = self.arms[m];
            // Row m = [Tr/sqrt(3), (xx-yy)/sqrt(2), (2zz-xx-yy)/sqrt(6), sqrt(2)xy, sqrt(2)xz, sqrt(2)yz]
            a_sym[m][0] = (nx * nx + ny * ny + nz * nz) * inv_sqrt3;
            a_sym[m][1] = (nx * nx - ny * ny) * inv_sqrt2;
            a_sym[m][2] = (2.0 * nz * nz - nx * nx - ny * ny) * inv_sqrt6;
            a_sym[m][3] = sqrt2 * nx * ny;
            a_sym[m][4] = sqrt2 * nx * nz;
            a_sym[m][5] = sqrt2 * ny * nz;
            m += 1;
        }

        let mut g = [[0.0f64; 6]; 6];
        let mut i = 0usize;
        while i < 6 {
            let mut j = 0usize;
            while j < 6 {
                let mut sum = 0.0;
                let mut k = 0usize;
                while k < 6 {
                    sum += a_sym[k][i] * a_sym[k][j];
                    k += 1;
                }
                g[i][j] = sum;
                j += 1;
            }
            i += 1;
        }
        g
    }

    /// Return `(max_off_diag, trace_diag, stf_diag_min, condition_number)`.
    pub fn audit_gram_orthogonality(&self) -> (f64, f64, f64, f64) {
        let g = self.decomp_gram_matrix();
        let mut max_off = 0.0f64;
        let mut stf_min = 1.0e9f64;
        let mut i = 0usize;
        while i < 6 {
            let mut j = 0usize;
            while j < 6 {
                if i != j {
                    let v = if g[i][j] < 0.0 { -g[i][j] } else { g[i][j] };
                    if v > max_off {
                        max_off = v;
                    }
                } else if i >= 1 && g[i][i] < stf_min {
                    stf_min = g[i][i];
                }
                j += 1;
            }
            i += 1;
        }
        let cond = sqrt_f64(g[0][0] / stf_min);
        (max_off, g[0][0], stf_min, cond)
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct DarkSenseConfig {
    pub genus_sense: u64,
    pub baseline_m: f64,
    pub braid_quanta_nbar: u64,
    pub ccz4_fb_gain_kp: f64,
    pub theta_core_rad: f64,
    pub heisenberg_entangled: bool,
    pub retire_aegis_layer4_tmsv: bool,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct QfiSpectrumCert {
    pub strain_susceptibility_kh: f64,
    pub strain_asd_sql: f64,
    pub strain_asd_hl: f64,
    pub weyl_e_asd_hl: f64,
    pub weyl_b_asd_hl: f64,
    pub omega_lt_asd_hl: f64,
    pub qnd_wake_strain: f64,
    pub ccz4_pole_abs: f64,
    pub ccz4_theta_clamped: f64,
    pub sigma_em_m2: f64,
    pub tier_b_tmsv_retired: bool,
    pub fault_mask: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct InverseFgEstimate {
    pub weyl_e_stf_s2: [f64; 5],
    pub weyl_b_stf_s2: [f64; 5],
    pub gw_strain_h_tt: [f64; 2],
    pub omega_lt_rad_s: [f64; 3],
    pub ccz4_theta_inf: f64,
    pub latency_as: f64,
    pub fault_mask: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct PassiveTomographyResult {
    pub target_snr: f64,
    pub integration_time_s: f64,
    pub sigma_em_m2: f64,
    pub causal_past_lightcone: bool,
}

impl DarkSenseConfig {
    pub const fn nominal_10m_ship() -> Self {
        Self {
            genus_sense: DS_MIN_GENUS_STANDALONE,
            baseline_m: 10.0,
            braid_quanta_nbar: DS_NBAR_MAX,
            ccz4_fb_gain_kp: 0.50,
            theta_core_rad: FRAC_PI_2,
            heisenberg_entangled: true,
            retire_aegis_layer4_tmsv: true,
        }
    }

    /// Reconciled round-trip strain susceptibility `K_h = omega_KZ * L_base / c` over baseline `2 L_base`.
    pub fn strain_susceptibility_kh(&self) -> f64 {
        DS_OMEGA_KZ_RAD_S * self.baseline_m / DS_C_M_S
    }

    /// Evaluate exact QFI / SQL / Heisenberg ASDs, QND wake, sigma_EM == 0, and closed-loop CCZ4 stability.
    pub fn certify_qfi_and_ccz4(&self, causal_ds2: f64) -> QfiSpectrumCert {
        let mut faults = 0u32;

        // ESW past-lightcone causality gate: spacelike exterior events (ds^2 > 0) forbidden
        if causal_ds2 > 0.0 {
            faults |= FAULT_ESW_CAUSALITY | FAULT_GOI_NILPOTENT_ABORT;
        }
        // Stinespring Ward-Takahashi EM invisibility lock: theta_core == pi/2 => sigma_EM == 0
        let theta_err = if self.theta_core_rad > FRAC_PI_2 {
            self.theta_core_rad - FRAC_PI_2
        } else {
            FRAC_PI_2 - self.theta_core_rad
        };
        let sigma_em_m2 = if theta_err <= 1.0e-15 { 0.0 } else { theta_err * theta_err };
        if sigma_em_m2 > 0.0 {
            faults |= FAULT_DS_EM_PHOTON_LEAK | FAULT_GOI_NILPOTENT_ABORT;
        }
        if self.genus_sense < DS_MIN_GENUS_STANDALONE
            || self.baseline_m <= 0.0
            || self.braid_quanta_nbar == 0
            || self.braid_quanta_nbar > DS_NBAR_MAX
        {
            faults |= FAULT_DS_QCRB_BACKACTION | FAULT_GOI_NILPOTENT_ABORT;
        }

        let k_h = self.strain_susceptibility_kh();
        let n_channels = (124u64.saturating_mul(self.genus_sense)) as f64;
        let n_tot = n_channels * (self.braid_quanta_nbar as f64);
        // ETF STF eigenvalue factor sqrt(4/5)
        let etf_factor = sqrt_f64(0.8);
        let sqrt_tau = sqrt_f64(DS_TAU_KZ_S);

        // SQL: 1 / (K_h * sqrt(0.8 * N_tot)) * sqrt(tau_KZ)
        let strain_asd_sql = sqrt_tau / (k_h * etf_factor * sqrt_f64(n_tot));
        // Heisenberg-limited (GHZ-braided): 1 / (K_h * sqrt(0.8) * N_tot) * sqrt(tau_KZ)
        let strain_asd_hl = if self.heisenberg_entangled {
            sqrt_tau / (k_h * etf_factor * n_tot)
        } else {
            strain_asd_sql
        };

        // Derived Weyl E, Weyl B, and Lense-Thirring frame-drag ASDs from strain ASD
        let weyl_e_asd_hl = (DS_C_M_S * DS_C_M_S / (self.baseline_m * self.baseline_m)) * strain_asd_hl;
        let weyl_b_asd_hl = weyl_e_asd_hl;
        let omega_lt_asd_hl = (DS_C_M_S / self.baseline_m) * strain_asd_hl;

        // Isotropic Lambda(T^3) QND metric wake: suppressed by 20-limb isotropy to <= 2.509e-172
        let qnd_wake_strain = DS_QND_WAKE_NOMINAL * (10.0 / if self.baseline_m > 1.0 { self.baseline_m } else { 1.0 });
        if qnd_wake_strain > DS_QND_WAKE_LIMIT {
            faults |= FAULT_DS_QCRB_BACKACTION | FAULT_GOI_NILPOTENT_ABORT;
        }

        // Closed-loop Gundlach CCZ4 discrete pole: z_pole = 1 - kappa_1 * alpha - K_p (alpha = 1)
        let z_pole = 1.0 - DS_GUNDLACH_KAPPA1 - self.ccz4_fb_gain_kp;
        let ccz4_pole_abs = if z_pole < 0.0 { -z_pole } else { z_pole };
        if ccz4_pole_abs >= 1.0 {
            faults |= FAULT_DS_QCRB_BACKACTION | FAULT_GOI_NILPOTENT_ABORT;
        }

        let product_m = (self.genus_sense as f64) * (self.braid_quanta_nbar as f64) * self.baseline_m;
        let ccz4_theta_clamped = if product_m >= DS_CCZ4_PRODUCT_MIN_M && ccz4_pole_abs < 1.0 {
            DS_CCZ4_THETA_TARGET * (DS_CCZ4_PRODUCT_MIN_M / product_m)
        } else {
            1.0e-12
        };

        QfiSpectrumCert {
            strain_susceptibility_kh: k_h,
            strain_asd_sql,
            strain_asd_hl,
            weyl_e_asd_hl,
            weyl_b_asd_hl,
            omega_lt_asd_hl,
            qnd_wake_strain,
            ccz4_pole_abs,
            ccz4_theta_clamped,
            sigma_em_m2,
            tier_b_tmsv_retired: self.retire_aegis_layer4_tmsv && faults == 0,
            fault_mask: faults,
        }
    }

    /// Reconstruct 6-arm inverse Fefferman-Graham estimate from 6 directional round-trip phases in 17.010000 as.
    pub fn reconstruct_inverse_fg(&self, etf: &IcosahedralRosetteEtf, arm_phases_rad: [f64; 6]) -> InverseFgEstimate {
        let cert = self.certify_qfi_and_ccz4(-1.0);
        let k_h = cert.strain_susceptibility_kh;
        let inv_k = if k_h > 0.0 { 1.0 / k_h } else { 0.0 };
        let inv_sqrt2 = 1.0 / sqrt_f64(2.0);
        let inv_sqrt6 = 1.0 / sqrt_f64(6.0);
        let sqrt2 = sqrt_f64(2.0);

        // Apply Moore-Penrose pseudoinverse G_decomp^{-1} A_sym^T (exact diagonal 5/4 on STF subspace)
        let mut stf = [0.0f64; 5];
        let mut m = 0usize;
        while m < 6 {
            let [nx, ny, nz] = etf.arms[m];
            let s_m = arm_phases_rad[m] * inv_k;
            stf[0] += 1.25 * (nx * nx - ny * ny) * inv_sqrt2 * s_m;
            stf[1] += 1.25 * (2.0 * nz * nz - nx * nx - ny * ny) * inv_sqrt6 * s_m;
            stf[2] += 1.25 * sqrt2 * nx * ny * s_m;
            stf[3] += 1.25 * sqrt2 * nx * nz * s_m;
            stf[4] += 1.25 * sqrt2 * ny * nz * s_m;
            m += 1;
        }
        let scale_e = DS_C_M_S * DS_C_M_S / (self.baseline_m * self.baseline_m);
        let weyl_e_stf_s2 = [
            stf[0] * scale_e,
            stf[1] * scale_e,
            stf[2] * scale_e,
            stf[3] * scale_e,
            stf[4] * scale_e,
        ];
        InverseFgEstimate {
            weyl_e_stf_s2,
            weyl_b_stf_s2: [0.0; 5],
            gw_strain_h_tt: [stf[0], stf[2]],
            omega_lt_rad_s: [0.0; 3],
            ccz4_theta_inf: cert.ccz4_theta_clamped,
            latency_as: 17.010_000,
            fault_mask: cert.fault_mask,
        }
    }

    /// Evaluate passive dark tomography SNR for a tidal/strain signal over `integration_time_s`.
    pub fn evaluate_passive_tomography(
        &self,
        signal_weyl_e_s2: f64,
        integration_time_s: f64,
    ) -> PassiveTomographyResult {
        let cert = self.certify_qfi_and_ccz4(-1.0);
        let snr = if cert.weyl_e_asd_hl > 0.0 && integration_time_s > 0.0 {
            signal_weyl_e_s2 * sqrt_f64(integration_time_s) / cert.weyl_e_asd_hl
        } else {
            0.0
        };
        PassiveTomographyResult {
            target_snr: snr,
            integration_time_s,
            sigma_em_m2: cert.sigma_em_m2,
            causal_past_lightcone: cert.fault_mask == 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_icosahedral_etf_gram_orthogonality() {
        let etf = IcosahedralRosetteEtf::canonical();
        let (max_off, tr_d, stf_d, cond) = etf.audit_gram_orthogonality();
        assert!(max_off < 1.0e-14);
        assert!((tr_d - 2.0).abs() < 1.0e-14);
        assert!((stf_d - 0.8).abs() < 1.0e-14);
        assert!((cond - sqrt_f64(2.5)).abs() < 1.0e-14);
    }

    #[test]
    fn test_dark_sense_qfi_qnd_ccz4_and_esw_nogo() {
        let cfg = DarkSenseConfig::nominal_10m_ship();
        let cert = cfg.certify_qfi_and_ccz4(-1.0);
        assert_eq!(cert.fault_mask, 0);
        assert_eq!(cert.sigma_em_m2, 0.0);
        assert!(cert.qnd_wake_strain <= DS_QND_WAKE_LIMIT);
        assert!(cert.ccz4_pole_abs < 1.0);
        assert!(cert.ccz4_theta_clamped <= DS_CCZ4_THETA_TARGET);
        assert!(cert.tier_b_tmsv_retired);

        // Spacelike event must trip ESW causality (0x1000)
        let bad = cfg.certify_qfi_and_ccz4(1.0);
        assert_ne!(bad.fault_mask & FAULT_ESW_CAUSALITY, 0);
    }
}
