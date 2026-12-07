//! `crates/shbt-swarm-mmio/src/abi_v17.rs`
//! Rust `#![no_std]` Mirror of Release v10.000 / C11 ABI v17.0 (`0x00110312`).
//! Preserves `ShbtSwarmMmioV16` (960 B, CL0..CL14) byte-identically, appends
//! `CL15` (`0x700003C0`), `CL16` (`0x70000400`), and defines the 256 B apertures
//! at `0x7000D000` (`0x00110001`) and `0x7000E000` (`0x00110002`).

#![forbid(unsafe_code)]

use crate::ShbtSwarmMmioV16;
use core::mem::{align_of, offset_of, size_of};
use shbt_swarm_core::ecc::{decode_hamming72_64, encode_hamming72_64, EccStatus};

pub const SHBT_SWARM_ABI_V17_MAGIC: u32 = 0x0011_0312;
pub const SHBT_SWARM_V17_FORMAL_PROOFS: u32 = 164;
pub const SHBT_SWARM_V17_HIL_GATES_COUNT: u32 = 468;
pub const SHBT_SWARM_V17_MMIO_CACHELINE_COUNT: usize = 17;
pub const SHBT_SWARM_V17_MMIO_TOTAL_SIZE: usize = 1088;
pub const SHBT_SWARM_SUPERVOID_AP_BASE: u64 = 0x7000_D000;
pub const SHBT_SWARM_SUPERVOID_AP_MAGIC: u32 = 0x0011_0001;
pub const SHBT_SWARM_DARK_BCR_AP_BASE: u64 = 0x7000_E000;
pub const SHBT_SWARM_DARK_BCR_AP_MAGIC: u32 = 0x0011_0002;
pub const SHBT_SWARM_HYPERFRAME_SRAM_BASE: u64 = 0x7002_0000;
pub const SHBT_SWARM_CONSTELLATION_MAX_CONES: u32 = 2_297_906;
pub const SHBT_SWARM_G_HOM_MIN: u64 = 38_688;
pub const SHBT_SWARM_G_POLYTOPE_MIN: u64 = 6;
pub const SHBT_SWARM_KZ_KAPPA_LOCK: u32 = 320;
pub const SHBT_SWARM_WARP_CFL_Q32: u32 = 0x18F1_0838;
pub const SHBT_SWARM_BUCHDAHL_MAX_Q32: u32 = 0xE38E_38E4;
pub const SHBT_SWARM_FR_RATIO_LIMIT_Q16: u32 = 0x0001_0000;
pub const SHBT_SWARM_DELTA_DM_CRIT_Q24: i32 = -16_660_323;
pub const SHBT_SWARM_THETA_CORE_Q30: u32 = 0x6487_ED51;

/* Extended 64-bit Fault Bitmask Codes */
pub const SHBT_SWARM_FAULT_SV_CARDY_STARVATION: u64 = 1u64 << 0;
pub const SHBT_SWARM_FAULT_SV_HOMOLOGY_UNLOCK: u64 = 1u64 << 1;
pub const SHBT_SWARM_FAULT_SV_FR_QI_BREACH: u64 = 1u64 << 2;
pub const SHBT_SWARM_FAULT_SV_BUCHDAHL_COLLAPSE: u64 = 1u64 << 3;
pub const SHBT_SWARM_FAULT_SV_BOUSSO_CONGESTION: u64 = 1u64 << 4;
pub const SHBT_SWARM_FAULT_SV_REEB_WOLF_THERMAL: u64 = 1u64 << 5;
pub const SHBT_SWARM_FAULT_SV_ADM_BML_DRIFT: u64 = 1u64 << 6;
pub const SHBT_SWARM_FAULT_SV_GENUS_EXHAUSTION: u64 = 1u64 << 7;
pub const SHBT_SWARM_FAULT_BCR_CRT_OVERFLOW: u64 = 1u64 << 8;
pub const SHBT_SWARM_FAULT_BCR_KZ_CURVATURE: u64 = 1u64 << 9;
pub const SHBT_SWARM_FAULT_BCR_PSEUDO_ANOSOV: u64 = 1u64 << 10;
pub const SHBT_SWARM_FAULT_BCR_FRAMING_DEFECT: u64 = 1u64 << 11;
pub const SHBT_SWARM_FAULT_BCR_SEMICAUSAL_LOCK: u64 = 1u64 << 12;
pub const SHBT_SWARM_FAULT_BCR_ISRAEL_STRESS: u64 = 1u64 << 13;
pub const SHBT_SWARM_FAULT_BCR_NILPOTENT_ABORT: u64 = 1u64 << 14;
pub const SHBT_SWARM_FAULT_BCR_SECDED_DED: u64 = 1u64 << 15;

#[repr(C, align(64))]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct ShbtSwarmCl15Supervoid {
    pub sv_mode_flags: u32,
    pub sv_bank_count_ext: u32,
    pub sv_genus_alloc: u64,
    pub sv_mdot_g_per_s: u64,
    pub sv_delta_dm_q24: i32,
    pub sv_fracton_layers: u32,
    pub sv_compactness_q32: u32,
    pub sv_fr_ratio_q16: u32,
    pub sv_reeb_wolf_mk_q16: u64,
    pub sv_fault_mask_ext: u64,
    pub sv_secded_ecc: u64,
}

#[repr(C, align(64))]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct ShbtSwarmCl16DarkBcr {
    pub bcr_ctrl_flags: u32,
    pub bcr_active_domain: u32,
    pub bcr_crt_prim_val: u32,
    pub bcr_crt_cond_val: u32,
    pub bcr_theta_core_q30: u32,
    pub bcr_theta_tgt_q30: u32,
    pub bcr_kz_tick_counter: u64,
    pub bcr_cocycle_t_q32: i64,
    pub bcr_spec_rad_q32: u64,
    pub bcr_abort_count: u64,
    pub bcr_secded_ecc: u64,
}

#[repr(C, align(64))]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ShbtSwarmMmioV17 {
    pub v16_base: ShbtSwarmMmioV16,
    pub cl15: ShbtSwarmCl15Supervoid,
    pub cl16: ShbtSwarmCl16DarkBcr,
}

#[repr(C, align(64))]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct ShbtSupervoidFoundryAperture {
    /* CL0 */
    pub magic_version: u32,
    pub status_flags: u32,
    pub constellation_nodes: u32,
    pub mera_depth_l: u32,
    pub target_mass_kg_mant: u64,
    pub target_mass_kg_exp: i32,
    pub space_group_id: u32,
    pub synthesized_mass_lo: u64,
    pub synthesized_mass_hi: u64,
    pub genus_hom_alloc: u64,
    pub ecc_cl0: u64,
    /* CL1 */
    pub p_ch1_mw_lo: u64,
    pub p_ch2_mw_lo: u64,
    pub p_ch3_mw_lo: u64,
    pub p_total_yw_q32: u64,
    pub rho_dm_eff_q48: u64,
    pub dh_vis_num: i32,
    pub dh_vis_den: u32,
    pub dh_braid_num: i32,
    pub dh_braid_den: u32,
    pub ecc_cl1: u64,
    /* CL2 */
    pub dh_chem_kj_kg: u64,
    pub ds_rw_j_kgk: u64,
    pub t_lattice_mk: u32,
    pub t_peak_crys_mk: u32,
    pub f_sensible_log10_q16: i32,
    pub p_brem_nw: u32,
    pub rho_disloc_inv_cm2: u64,
    pub ccz4_theta_log10_q16: i32,
    pub zeta_cong_log10_q16: i32,
    pub von_mises_npa: u64,
    pub ecc_cl2: u64,
    /* CL3 */
    pub fr_margin_fj_m3_q16: i64,
    pub gh_screen_frac_log10_q16: i32,
    pub wall_depl_log10_q16: i32,
    pub bousso_margin_log10_q16: i32,
    pub r_phys_mm: u32,
    pub r_schwarzschild_fm: u64,
    pub lightcone_causal_ok: u32,
    pub adm_delta_m_q32: u32,
    pub b_minus_l_delta: i64,
    pub reserved_zero: u64,
    pub ecc_cl3: u64,
}

#[repr(C, align(64))]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct ShbtDarkBcrAperture {
    /* CL0 */
    pub magic_version: u32,
    pub ctrl_mode_flags: u32,
    pub domain_select: u32,
    pub tier_failover_state: u32,
    pub crt_cond_lanes: [u16; 6],
    pub crt_cond_pad: u32,
    pub crt_prim_lanes: [u16; 6],
    pub crt_prim_pad: u32,
    pub galois_norm_check: u64,
    pub ecc_cl0: u64,
    /* CL1 */
    pub kz_kappa_level: u32,
    pub kz_curv_norm_q32: u32,
    pub framing_defect_q32: i64,
    pub braid_channels_124g: u64,
    pub dh_vis_q32_32: u64,
    pub dh_braid_q32_32: i64,
    pub cocycle_t_q31_32: i64,
    pub voa_entropy_delta_q32: i64,
    pub ecc_cl1: u64,
    /* CL2 */
    pub ghost_delta_n_bits_lo: u64,
    pub ghost_delta_n_bits_hi: u64,
    pub ghost_target_accel_ug: u32,
    pub ghost_coriolis_q32: u32,
    pub warp_vs_c_q16: u64,
    pub warp_delta_wall_mm: u64,
    pub warp_cfl_q32: u32,
    pub lapse_delta_alpha_log10_q16: i32,
    pub israel_sigma_q32: u64,
    pub ecc_cl2: u64,
    /* CL3 */
    pub quine_ribbon_id: u64,
    pub quine_imprint_ticks: u32,
    pub quine_cyc_err_q32: u32,
    pub stinespring_theta_core_q30: u32,
    pub stinespring_theta_iface_q30: u32,
    pub semicausal_comm_norm_q32: u64,
    pub q_int_dark_zj_bit: u64,
    pub nilpotent_um2_norm_q32: u64,
    pub fault_latched_mask: u64,
    pub ecc_cl3: u64,
}

const _: () = {
    assert!(size_of::<ShbtSwarmCl15Supervoid>() == 64);
    assert!(align_of::<ShbtSwarmCl15Supervoid>() == 64);
    assert!(offset_of!(ShbtSwarmCl15Supervoid, sv_secded_ecc) == 0x38);
    assert!(size_of::<ShbtSwarmCl16DarkBcr>() == 64);
    assert!(align_of::<ShbtSwarmCl16DarkBcr>() == 64);
    assert!(offset_of!(ShbtSwarmCl16DarkBcr, bcr_secded_ecc) == 0x38);
    assert!(size_of::<ShbtSwarmMmioV17>() == 1088);
    assert!(align_of::<ShbtSwarmMmioV17>() == 64);
    assert!(offset_of!(ShbtSwarmMmioV17, v16_base) == 0x0000);
    assert!(offset_of!(ShbtSwarmMmioV17, cl15) == 0x03C0);
    assert!(offset_of!(ShbtSwarmMmioV17, cl16) == 0x0400);
    assert!(size_of::<ShbtSupervoidFoundryAperture>() == 256);
    assert!(align_of::<ShbtSupervoidFoundryAperture>() == 64);
    assert!(offset_of!(ShbtSupervoidFoundryAperture, ecc_cl0) == 0x38);
    assert!(offset_of!(ShbtSupervoidFoundryAperture, ecc_cl1) == 0x78);
    assert!(offset_of!(ShbtSupervoidFoundryAperture, ecc_cl2) == 0xB8);
    assert!(offset_of!(ShbtSupervoidFoundryAperture, ecc_cl3) == 0xF8);
    assert!(size_of::<ShbtDarkBcrAperture>() == 256);
    assert!(align_of::<ShbtDarkBcrAperture>() == 64);
    assert!(offset_of!(ShbtDarkBcrAperture, ecc_cl0) == 0x38);
    assert!(offset_of!(ShbtDarkBcrAperture, ecc_cl1) == 0x78);
    assert!(offset_of!(ShbtDarkBcrAperture, ecc_cl2) == 0xB8);
    assert!(offset_of!(ShbtDarkBcrAperture, ecc_cl3) == 0xF8);
    assert!(
        SHBT_SWARM_HYPERFRAME_SRAM_BASE
            - (SHBT_SWARM_DARK_BCR_AP_BASE + size_of::<ShbtDarkBcrAperture>() as u64)
            == 73_472
    );
};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ClSecdedStatus {
    Clean,
    SingleCorrected { bit_index: usize },
    DoubleDetected,
}

/// Encodes Hamming(72,64) SECDED bytes `[0..6]` and XOR integrity byte `[7]` into `words[7]`.
pub fn encode_cl_secded(words: &mut [u64; 8]) {
    let mut packed = 0u64;
    let mut xor_check = 0u8;
    let mut i = 0usize;
    while i < 7 {
        let p = encode_hamming72_64(words[i]);
        xor_check ^= p;
        packed |= (p as u64) << (8 * i);
        i += 1;
    }
    packed |= (xor_check as u64) << 56;
    words[7] = packed;
}

/// Scrubs a 64-byte cache line (`words[0..8]`), repairing any single-bit flip in data or ECC
/// and flagging any multi-bit error as `DoubleDetected`.
pub fn scrub_cl_secded(words: &mut [u64; 8]) -> ClSecdedStatus {
    let mut p_bytes = [0u8; 8];
    let mut xor_0_6 = 0u8;
    let mut i = 0usize;
    while i < 7 {
        p_bytes[i] = ((words[7] >> (8 * i)) & 0xFF) as u8;
        xor_0_6 ^= p_bytes[i];
        i += 1;
    }
    p_bytes[7] = ((words[7] >> 56) & 0xFF) as u8;
    let diff_hdr = xor_0_6 ^ p_bytes[7];

    let mut payload_corr = 0usize;
    let mut parity_corr = 0usize;
    let mut last_bit = 0usize;

    let mut idx = 0usize;
    while idx < 7 {
        let orig_w = words[idx];
        let orig_p = p_bytes[idx];
        let (w_dec, p_dec, st) = decode_hamming72_64(orig_w, orig_p);
        match st {
            EccStatus::DoubleBitDetected => return ClSecdedStatus::DoubleDetected,
            EccStatus::SingleBitCorrected { .. } => {
                if w_dec != orig_w {
                    payload_corr += 1;
                    words[idx] = w_dec;
                    let delta = w_dec ^ orig_w;
                    last_bit = idx * 64 + (delta.trailing_zeros() as usize);
                } else if p_dec != orig_p {
                    parity_corr += 1;
                    p_bytes[idx] = p_dec;
                    let dp = p_dec ^ orig_p;
                    last_bit = 448 + idx * 8 + (dp.trailing_zeros() as usize);
                }
            }
            EccStatus::Clean => {}
        }
        idx += 1;
    }

    if payload_corr + parity_corr > 1 {
        return ClSecdedStatus::DoubleDetected;
    }
    if payload_corr == 1 {
        if diff_hdr != 0 {
            return ClSecdedStatus::DoubleDetected;
        }
        return ClSecdedStatus::SingleCorrected { bit_index: last_bit };
    }
    if parity_corr == 1 {
        let mut recomputed = 0u8;
        let mut k = 0usize;
        while k < 7 {
            recomputed ^= p_bytes[k];
            k += 1;
        }
        if recomputed != p_bytes[7] || diff_hdr.count_ones() != 1 {
            return ClSecdedStatus::DoubleDetected;
        }
        let mut packed = (p_bytes[7] as u64) << 56;
        let mut m = 0usize;
        while m < 7 {
            packed |= (p_bytes[m] as u64) << (8 * m);
            m += 1;
        }
        words[7] = packed;
        return ClSecdedStatus::SingleCorrected { bit_index: last_bit };
    }
    if diff_hdr != 0 {
        if diff_hdr.count_ones() == 1 {
            words[7] = (words[7] & 0x00FF_FFFF_FFFF_FFFF) | ((xor_0_6 as u64) << 56);
            return ClSecdedStatus::SingleCorrected {
                bit_index: 504 + (diff_hdr.trailing_zeros() as usize),
            };
        }
        return ClSecdedStatus::DoubleDetected;
    }

    ClSecdedStatus::Clean
}

impl ShbtSwarmCl15Supervoid {
    pub fn to_words(&self) -> [u64; 8] {
        [
            (self.sv_mode_flags as u64) | ((self.sv_bank_count_ext as u64) << 32),
            self.sv_genus_alloc,
            self.sv_mdot_g_per_s,
            ((self.sv_delta_dm_q24 as u32) as u64) | ((self.sv_fracton_layers as u64) << 32),
            (self.sv_compactness_q32 as u64) | ((self.sv_fr_ratio_q16 as u64) << 32),
            self.sv_reeb_wolf_mk_q16,
            self.sv_fault_mask_ext,
            self.sv_secded_ecc,
        ]
    }

    pub fn from_words(w: &[u64; 8]) -> Self {
        Self {
            sv_mode_flags: (w[0] & 0xFFFF_FFFF) as u32,
            sv_bank_count_ext: (w[0] >> 32) as u32,
            sv_genus_alloc: w[1],
            sv_mdot_g_per_s: w[2],
            sv_delta_dm_q24: (w[3] & 0xFFFF_FFFF) as u32 as i32,
            sv_fracton_layers: (w[3] >> 32) as u32,
            sv_compactness_q32: (w[4] & 0xFFFF_FFFF) as u32,
            sv_fr_ratio_q16: (w[4] >> 32) as u32,
            sv_reeb_wolf_mk_q16: w[5],
            sv_fault_mask_ext: w[6],
            sv_secded_ecc: w[7],
        }
    }

    pub fn encode_secded(&mut self) {
        let mut w = self.to_words();
        encode_cl_secded(&mut w);
        self.sv_secded_ecc = w[7];
    }

    pub fn scrub_secded(&mut self) -> ClSecdedStatus {
        let mut w = self.to_words();
        let st = scrub_cl_secded(&mut w);
        if matches!(st, ClSecdedStatus::SingleCorrected { .. }) {
            *self = Self::from_words(&w);
        }
        st
    }
}

impl ShbtSwarmCl16DarkBcr {
    pub fn to_words(&self) -> [u64; 8] {
        [
            (self.bcr_ctrl_flags as u64) | ((self.bcr_active_domain as u64) << 32),
            (self.bcr_crt_prim_val as u64) | ((self.bcr_crt_cond_val as u64) << 32),
            (self.bcr_theta_core_q30 as u64) | ((self.bcr_theta_tgt_q30 as u64) << 32),
            self.bcr_kz_tick_counter,
            self.bcr_cocycle_t_q32 as u64,
            self.bcr_spec_rad_q32,
            self.bcr_abort_count,
            self.bcr_secded_ecc,
        ]
    }

    pub fn from_words(w: &[u64; 8]) -> Self {
        Self {
            bcr_ctrl_flags: (w[0] & 0xFFFF_FFFF) as u32,
            bcr_active_domain: (w[0] >> 32) as u32,
            bcr_crt_prim_val: (w[1] & 0xFFFF_FFFF) as u32,
            bcr_crt_cond_val: (w[1] >> 32) as u32,
            bcr_theta_core_q30: (w[2] & 0xFFFF_FFFF) as u32,
            bcr_theta_tgt_q30: (w[2] >> 32) as u32,
            bcr_kz_tick_counter: w[3],
            bcr_cocycle_t_q32: w[4] as i64,
            bcr_spec_rad_q32: w[5],
            bcr_abort_count: w[6],
            bcr_secded_ecc: w[7],
        }
    }

    pub fn encode_secded(&mut self) {
        let mut w = self.to_words();
        encode_cl_secded(&mut w);
        self.bcr_secded_ecc = w[7];
    }

    pub fn scrub_secded(&mut self) -> ClSecdedStatus {
        let mut w = self.to_words();
        let st = scrub_cl_secded(&mut w);
        if matches!(st, ClSecdedStatus::SingleCorrected { .. }) {
            *self = Self::from_words(&w);
        }
        st
    }
}

impl ShbtSupervoidFoundryAperture {
    /// Extracts cache line `cl` (`0..=3`) as 8 `u64` words without `unsafe`.
    pub fn cl_to_words(&self, cl: usize) -> [u64; 8] {
        match cl {
            0 => [
                (self.magic_version as u64) | ((self.status_flags as u64) << 32),
                (self.constellation_nodes as u64) | ((self.mera_depth_l as u64) << 32),
                self.target_mass_kg_mant,
                ((self.target_mass_kg_exp as u32) as u64) | ((self.space_group_id as u64) << 32),
                self.synthesized_mass_lo,
                self.synthesized_mass_hi,
                self.genus_hom_alloc,
                self.ecc_cl0,
            ],
            1 => [
                self.p_ch1_mw_lo,
                self.p_ch2_mw_lo,
                self.p_ch3_mw_lo,
                self.p_total_yw_q32,
                self.rho_dm_eff_q48,
                ((self.dh_vis_num as u32) as u64) | ((self.dh_vis_den as u64) << 32),
                ((self.dh_braid_num as u32) as u64) | ((self.dh_braid_den as u64) << 32),
                self.ecc_cl1,
            ],
            2 => [
                self.dh_chem_kj_kg,
                self.ds_rw_j_kgk,
                (self.t_lattice_mk as u64) | ((self.t_peak_crys_mk as u64) << 32),
                ((self.f_sensible_log10_q16 as u32) as u64) | ((self.p_brem_nw as u64) << 32),
                self.rho_disloc_inv_cm2,
                ((self.ccz4_theta_log10_q16 as u32) as u64)
                    | (((self.zeta_cong_log10_q16 as u32) as u64) << 32),
                self.von_mises_npa,
                self.ecc_cl2,
            ],
            _ => [
                self.fr_margin_fj_m3_q16 as u64,
                ((self.gh_screen_frac_log10_q16 as u32) as u64)
                    | (((self.wall_depl_log10_q16 as u32) as u64) << 32),
                ((self.bousso_margin_log10_q16 as u32) as u64) | ((self.r_phys_mm as u64) << 32),
                self.r_schwarzschild_fm,
                (self.lightcone_causal_ok as u64) | ((self.adm_delta_m_q32 as u64) << 32),
                self.b_minus_l_delta as u64,
                self.reserved_zero,
                self.ecc_cl3,
            ],
        }
    }

    pub fn encode_all_secded(&mut self) {
        let mut w0 = self.cl_to_words(0);
        encode_cl_secded(&mut w0);
        self.ecc_cl0 = w0[7];
        let mut w1 = self.cl_to_words(1);
        encode_cl_secded(&mut w1);
        self.ecc_cl1 = w1[7];
        let mut w2 = self.cl_to_words(2);
        encode_cl_secded(&mut w2);
        self.ecc_cl2 = w2[7];
        let mut w3 = self.cl_to_words(3);
        encode_cl_secded(&mut w3);
        self.ecc_cl3 = w3[7];
    }

    pub fn validate(&self) -> u64 {
        let mut faults = 0u64;
        for cl in 0..4 {
            let mut w = self.cl_to_words(cl);
            if scrub_cl_secded(&mut w) == ClSecdedStatus::DoubleDetected {
                faults |= SHBT_SWARM_FAULT_BCR_SECDED_DED;
            }
        }
        if self.magic_version != SHBT_SWARM_SUPERVOID_AP_MAGIC {
            faults |= SHBT_SWARM_FAULT_SV_HOMOLOGY_UNLOCK;
        }
        if self.constellation_nodes == 0
            || self.constellation_nodes > SHBT_SWARM_CONSTELLATION_MAX_CONES
        {
            faults |= SHBT_SWARM_FAULT_SV_FR_QI_BREACH;
        }
        if self.genus_hom_alloc < SHBT_SWARM_G_HOM_MIN {
            faults |= SHBT_SWARM_FAULT_SV_CARDY_STARVATION;
        }
        if self.t_peak_crys_mk > 35_000 || self.p_brem_nw != 0 {
            faults |= SHBT_SWARM_FAULT_SV_REEB_WOLF_THERMAL;
        }
        if self.ccz4_theta_log10_q16 > (-19 << 16) || self.zeta_cong_log10_q16 >= (-6 << 16) {
            faults |= SHBT_SWARM_FAULT_SV_BOUSSO_CONGESTION;
        }
        if self.fr_margin_fj_m3_q16 <= 0 {
            faults |= SHBT_SWARM_FAULT_SV_FR_QI_BREACH;
        }
        if self.adm_delta_m_q32 != 0 || self.b_minus_l_delta != 0 {
            faults |= SHBT_SWARM_FAULT_SV_ADM_BML_DRIFT;
        }
        if self.lightcone_causal_ok == 0 {
            faults |= SHBT_SWARM_FAULT_SV_HOMOLOGY_UNLOCK;
        }
        faults
    }
}

impl ShbtDarkBcrAperture {
    pub fn cl_to_words(&self, cl: usize) -> [u64; 8] {
        let pack_cond_lo = (self.crt_cond_lanes[0] as u64)
            | ((self.crt_cond_lanes[1] as u64) << 16)
            | ((self.crt_cond_lanes[2] as u64) << 32)
            | ((self.crt_cond_lanes[3] as u64) << 48);
        let pack_cond_hi = (self.crt_cond_lanes[4] as u64)
            | ((self.crt_cond_lanes[5] as u64) << 16)
            | ((self.crt_cond_pad as u64) << 32);
        let pack_prim_lo = (self.crt_prim_lanes[0] as u64)
            | ((self.crt_prim_lanes[1] as u64) << 16)
            | ((self.crt_prim_lanes[2] as u64) << 32)
            | ((self.crt_prim_lanes[3] as u64) << 48);
        let pack_prim_hi = (self.crt_prim_lanes[4] as u64)
            | ((self.crt_prim_lanes[5] as u64) << 16)
            | ((self.crt_prim_pad as u64) << 32);
        match cl {
            0 => [
                (self.magic_version as u64) | ((self.ctrl_mode_flags as u64) << 32),
                (self.domain_select as u64) | ((self.tier_failover_state as u64) << 32),
                pack_cond_lo,
                pack_cond_hi,
                pack_prim_lo,
                pack_prim_hi,
                self.galois_norm_check,
                self.ecc_cl0,
            ],
            1 => [
                (self.kz_kappa_level as u64) | ((self.kz_curv_norm_q32 as u64) << 32),
                self.framing_defect_q32 as u64,
                self.braid_channels_124g,
                self.dh_vis_q32_32,
                self.dh_braid_q32_32 as u64,
                self.cocycle_t_q31_32 as u64,
                self.voa_entropy_delta_q32 as u64,
                self.ecc_cl1,
            ],
            2 => [
                self.ghost_delta_n_bits_lo,
                self.ghost_delta_n_bits_hi,
                (self.ghost_target_accel_ug as u64) | ((self.ghost_coriolis_q32 as u64) << 32),
                self.warp_vs_c_q16,
                self.warp_delta_wall_mm,
                (self.warp_cfl_q32 as u64)
                    | (((self.lapse_delta_alpha_log10_q16 as u32) as u64) << 32),
                self.israel_sigma_q32,
                self.ecc_cl2,
            ],
            _ => [
                self.quine_ribbon_id,
                (self.quine_imprint_ticks as u64) | ((self.quine_cyc_err_q32 as u64) << 32),
                (self.stinespring_theta_core_q30 as u64)
                    | ((self.stinespring_theta_iface_q30 as u64) << 32),
                self.semicausal_comm_norm_q32,
                self.q_int_dark_zj_bit,
                self.nilpotent_um2_norm_q32,
                self.fault_latched_mask,
                self.ecc_cl3,
            ],
        }
    }

    pub fn encode_all_secded(&mut self) {
        let mut w0 = self.cl_to_words(0);
        encode_cl_secded(&mut w0);
        self.ecc_cl0 = w0[7];
        let mut w1 = self.cl_to_words(1);
        encode_cl_secded(&mut w1);
        self.ecc_cl1 = w1[7];
        let mut w2 = self.cl_to_words(2);
        encode_cl_secded(&mut w2);
        self.ecc_cl2 = w2[7];
        let mut w3 = self.cl_to_words(3);
        encode_cl_secded(&mut w3);
        self.ecc_cl3 = w3[7];
    }

    pub fn validate(&self) -> u64 {
        let mut faults = self.fault_latched_mask;
        for cl in 0..4 {
            let mut w = self.cl_to_words(cl);
            if scrub_cl_secded(&mut w) == ClSecdedStatus::DoubleDetected {
                faults |= SHBT_SWARM_FAULT_BCR_SECDED_DED;
            }
        }
        let cond_mods = [2u16, 3, 5, 7, 11, 157];
        let prim_mods = [16u16, 3, 5, 7, 11, 157];
        if self.magic_version != SHBT_SWARM_DARK_BCR_AP_MAGIC || self.galois_norm_check != 1 {
            faults |= SHBT_SWARM_FAULT_BCR_CRT_OVERFLOW;
        }
        for i in 0..6 {
            if self.crt_cond_lanes[i] >= cond_mods[i] || self.crt_prim_lanes[i] >= prim_mods[i] {
                faults |= SHBT_SWARM_FAULT_BCR_CRT_OVERFLOW;
            }
        }
        if self.kz_kappa_level != SHBT_SWARM_KZ_KAPPA_LOCK || self.kz_curv_norm_q32 != 0 {
            faults |= SHBT_SWARM_FAULT_BCR_KZ_CURVATURE;
        }
        if self.framing_defect_q32 != 0 || self.warp_cfl_q32 != SHBT_SWARM_WARP_CFL_Q32 {
            faults |= SHBT_SWARM_FAULT_BCR_FRAMING_DEFECT;
        }
        if self.israel_sigma_q32 != 0 {
            faults |= SHBT_SWARM_FAULT_BCR_ISRAEL_STRESS;
        }
        if self.semicausal_comm_norm_q32 != 0 {
            faults |= SHBT_SWARM_FAULT_BCR_SEMICAUSAL_LOCK;
        }
        if self.q_int_dark_zj_bit != 0
            || self.quine_cyc_err_q32 != 0
            || self.quine_imprint_ticks != 1
        {
            faults |= SHBT_SWARM_FAULT_BCR_NILPOTENT_ABORT;
        }
        faults
    }
}

/// Self-test verifying ABI v17.0 sizes, offsets, and cache-line SECDED round-trip.
pub fn verify_abi_v17_layout_and_ecc() -> bool {
    let mut cl15 = ShbtSwarmCl15Supervoid {
        sv_mode_flags: 0x1C,
        sv_bank_count_ext: 255,
        sv_genus_alloc: 738_732_805,
        sv_mdot_g_per_s: 386_378_858,
        sv_delta_dm_q24: -16_693_330,
        sv_fracton_layers: 20,
        sv_compactness_q32: 1,
        sv_fr_ratio_q16: 0x9DB2,
        sv_reeb_wolf_mk_q16: 10_000 << 16,
        sv_fault_mask_ext: 0,
        sv_secded_ecc: 0,
    };
    cl15.encode_secded();
    let expected_ecc = cl15.sv_secded_ecc;
    let mut words = cl15.to_words();
    words[2] ^= 1u64 << 19;
    let st = scrub_cl_secded(&mut words);
    st == ClSecdedStatus::SingleCorrected {
        bit_index: 2 * 64 + 19,
    } && ShbtSwarmCl15Supervoid::from_words(&words).sv_secded_ecc == expected_ecc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_abi_v17_all_512_single_bit_flips_and_double_bit_ded() {
        assert!(verify_abi_v17_layout_and_ecc());
        let mut cl16 = ShbtSwarmCl16DarkBcr {
            bcr_ctrl_flags: 0x3F,
            bcr_active_domain: 5,
            bcr_crt_prim_val: 2_901_359,
            bcr_crt_cond_val: 362_669,
            bcr_theta_core_q30: SHBT_SWARM_THETA_CORE_Q30,
            bcr_theta_tgt_q30: SHBT_SWARM_THETA_CORE_Q30,
            bcr_kz_tick_counter: 123_456,
            bcr_cocycle_t_q32: 0x0001_0000_0000,
            bcr_spec_rad_q32: 0x0001_0000_0000,
            bcr_abort_count: 0,
            bcr_secded_ecc: 0,
        };
        cl16.encode_secded();
        let baseline = cl16.to_words();

        for bit in 0..512usize {
            let mut corrupt = baseline;
            corrupt[bit / 64] ^= 1u64 << (bit % 64);
            let st = scrub_cl_secded(&mut corrupt);
            assert_eq!(st, ClSecdedStatus::SingleCorrected { bit_index: bit });
            assert_eq!(corrupt, baseline);
        }

        let mut ded_payload = baseline;
        ded_payload[0] ^= 1u64 << 5;
        ded_payload[3] ^= 1u64 << 22;
        assert_eq!(scrub_cl_secded(&mut ded_payload), ClSecdedStatus::DoubleDetected);

        let mut ded_mixed = baseline;
        ded_mixed[1] ^= 1u64 << 11;
        ded_mixed[7] ^= 1u64 << 58;
        assert_eq!(scrub_cl_secded(&mut ded_mixed), ClSecdedStatus::DoubleDetected);
    }

    #[test]
    fn test_abi_v17_apertures_validation_and_fault_injection() {
        let mut sv = ShbtSupervoidFoundryAperture {
            magic_version: SHBT_SWARM_SUPERVOID_AP_MAGIC,
            constellation_nodes: SHBT_SWARM_CONSTELLATION_MAX_CONES,
            mera_depth_l: 166,
            genus_hom_alloc: 738_732_805,
            t_lattice_mk: 25_000,
            t_peak_crys_mk: 25_001,
            ccz4_theta_log10_q16: -20 << 16,
            zeta_cong_log10_q16: -32 << 16,
            fr_margin_fj_m3_q16: 14_820 << 16,
            lightcone_causal_ok: 1,
            ..Default::default()
        };
        sv.encode_all_secded();
        assert_eq!(sv.validate(), 0);
        sv.ecc_cl2 ^= 0x0003; // inject 2-bit SECDED error inside CL2 ECC
        assert_ne!(sv.validate() & SHBT_SWARM_FAULT_BCR_SECDED_DED, 0);

        let mut bcr = ShbtDarkBcrAperture {
            magic_version: SHBT_SWARM_DARK_BCR_AP_MAGIC,
            galois_norm_check: 1,
            crt_cond_lanes: [1, 2, 4, 6, 10, 156],
            crt_prim_lanes: [15, 2, 4, 6, 10, 156],
            kz_kappa_level: SHBT_SWARM_KZ_KAPPA_LOCK,
            warp_cfl_q32: SHBT_SWARM_WARP_CFL_Q32,
            quine_imprint_ticks: 1,
            stinespring_theta_core_q30: SHBT_SWARM_THETA_CORE_Q30,
            ..Default::default()
        };
        bcr.encode_all_secded();
        assert_eq!(bcr.validate(), 0);
        bcr.crt_prim_lanes[0] = 16;
        bcr.encode_all_secded();
        assert_ne!(bcr.validate() & SHBT_SWARM_FAULT_BCR_CRT_OVERFLOW, 0);
    }
}
