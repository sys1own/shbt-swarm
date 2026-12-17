//! ABI v20.0 (`0x00140312` / `0x70011000` `0x00140001`) `#![no_std]` Rust MMIO Mirror
//! for Release v10.300 (10-DOF ADM Domains 6-7, `Dark-Sense`, Domain 8 `TopoSurgery`,
//! and Unified 8-Domain Arbitration).
//!
//! Strictly backward-compatible with ABI v19.0 (`1,216 B`, CL0..CL18 @ `0x70000000..0x700004BF`):
//! - Appends CL19 (`64 B` @ `+0x04C0`) -> `ShbtSwarmMmioV20` (`1,280 B` / 20 CL).
//! - Allocates `ShbtUniversalMetricApertureV20` (`512 B` / 8 CL @ `0x70011000..0x700111FF`).
//! - Preserves exact `60,928 B` guard gap (`0x70011200..0x7001FFFF`) before Hyperframe SRAM (`0x70020000`).

use core::mem::{align_of, offset_of, size_of};
use crate::abi_v19::ShbtSwarmMmioV19;

pub const SHBT_SWARM_MMIO_V20_SIZE_BYTES: usize = 1280;
pub const SHBT_SWARM_MMIO_V20_CL19_OFFSET: usize = 0x04C0;
pub const SHBT_SWARM_ABI_V20_MAGIC: u32 = 0x0014_0312;

pub const SHBT_UNIV_METRIC_APERTURE_BASE_ADDR: u64 = 0x7001_1000;
pub const SHBT_UNIV_METRIC_APERTURE_SIZE_BYTES: usize = 512;
pub const SHBT_UNIV_METRIC_APERTURE_END_ADDR: u64 = 0x7001_11FF;
pub const SHBT_UNIV_METRIC_APERTURE_MAGIC: u32 = 0x0014_0001;

pub const SHBT_HYPERFRAME_SRAM_BASE_ADDR: u64 = 0x7002_0000;
pub const SHBT_V20_GUARD_GAP_START_ADDR: u64 = 0x7001_1200;
pub const SHBT_V20_GUARD_GAP_BYTES: usize = 60_928;

pub const SHBT_CRC32C_CASTAGNOLI_POLY_REV: u32 = 0x82F6_3B78;
pub const SHBT_CRT_PRIMARY_MODULUS: u64 = 2_901_360;
pub const SHBT_CRT_CONDUCTOR_MODULUS: u64 = 362_670;

pub const SHBT_DOM_ACTIVE_D1_MATTERFOLD: u32 = 1 << 0;
pub const SHBT_DOM_ACTIVE_D2_GHOSTGRAVITY: u32 = 1 << 1;
pub const SHBT_DOM_ACTIVE_D3_WARPSOLITON: u32 = 1 << 2;
pub const SHBT_DOM_ACTIVE_D4_CROSSLAPSELENS: u32 = 1 << 3;
pub const SHBT_DOM_ACTIVE_D5_QUINEIMPRINT: u32 = 1 << 4;
pub const SHBT_DOM_ACTIVE_D6_SPATIALMETRIC: u32 = 1 << 5;
pub const SHBT_DOM_ACTIVE_D7_GRAVITOMAGNETIC: u32 = 1 << 6;
pub const SHBT_DOM_ACTIVE_D8_TOPOSURGERY: u32 = 1 << 7;
pub const SHBT_DOM_ACTIVE_DARK_SENSE: u32 = 1 << 8;
pub const SHBT_DOM_ACTIVE_FULL_LOCK_MASK: u32 = 0x0000_01FF;

/* Unified 20-bit Non-Overlapping Power-of-2 Fault Bitmask */
pub const SHBT_FAULT_CRT_CONFLATION: u32 = 0x0000_0100;
pub const SHBT_FAULT_KZ_CURVATURE: u32 = 0x0000_0200;
pub const SHBT_FAULT_PSEUDO_ANOSOV: u32 = 0x0000_0400;
pub const SHBT_FAULT_FRAMING_OVERLOAD: u32 = 0x0000_0800;
pub const SHBT_FAULT_ESW_CAUSALITY: u32 = 0x0000_1000;
pub const SHBT_FAULT_BLUESHEET_CLAMP: u32 = 0x0000_2000;
pub const SHBT_FAULT_GOI_NILPOTENT_ABORT: u32 = 0x0000_4000;
pub const SHBT_FAULT_CRYO_COLDSTART_V19: u32 = 0x0000_8000;
pub const SHBT_FAULT_D6_DET_GAMMA_SINGULAR: u32 = 0x0001_0000;
pub const SHBT_FAULT_D6_GW_BCH_LEAK: u32 = 0x0002_0000;
pub const SHBT_FAULT_D7_KERR_AREA_VIOLATION: u32 = 0x0004_0000;
pub const SHBT_FAULT_D7_ADM_ANGMOM_DRIFT: u32 = 0x0008_0000;
pub const SHBT_FAULT_DS_QCRB_BACKACTION: u32 = 0x0010_0000;
pub const SHBT_FAULT_DS_EM_PHOTON_LEAK: u32 = 0x0020_0000;
pub const SHBT_FAULT_D8_CHRONOLOGY_H1_NONZERO: u32 = 0x0040_0000;
pub const SHBT_FAULT_D8_POST_HORIZON_NOGO: u32 = 0x0080_0000;
pub const SHBT_FAULT_D8_FORD_ROMAN_SHELL: u32 = 0x0100_0000;
pub const SHBT_FAULT_D8_ISRAEL_TENSION: u32 = 0x0200_0000;
pub const SHBT_FAULT_UNI_GENUS_POOL_EXHAUST: u32 = 0x0400_0000;
pub const SHBT_FAULT_UNI_COMMUTATOR_MUTEX: u32 = 0x0800_0000;

/* Granular per-domain sub-fault flags (AP CL1.d6_fault_flags & AP CL3.d7_fault_flags) */
pub const SHBT_D6_SUBFAULT_BAG_OF_GOLD: u32 = 1 << 0;
pub const SHBT_D6_SUBFAULT_BOUSSO_NECK: u32 = 1 << 1;
pub const SHBT_D6_SUBFAULT_UNIMOD_DET: u32 = 1 << 2;
pub const SHBT_D6_SUBFAULT_TIDAL_SAT: u32 = 1 << 3;

pub const SHBT_D7_SUBFAULT_CTC_SPIN: u32 = 1 << 0;
pub const SHBT_D7_SUBFAULT_CS_SINK_OVF: u32 = 1 << 1;
pub const SHBT_D7_SUBFAULT_HAWKING_AREA: u32 = 1 << 2;
pub const SHBT_D7_SUBFAULT_BZ_LEAK: u32 = 1 << 3;

pub const SHBT_D8A_SUBMODE_NONE: u32 = 0;
pub const SHBT_D8A_SUBMODE_COBORDISM_PINCH: u32 = 1;
pub const SHBT_D8A_SUBMODE_DEHN_AIRLOCK: u32 = 2;
pub const SHBT_D8A_SUBMODE_MODE_A_STARGATE: u32 = 3;
pub const SHBT_D8A_SUBMODE_REGIME_II_GENESIS: u32 = 4;

pub const SHBT_DS_MODE_CCZ4_CLOSED_LOOP: u32 = 0;
pub const SHBT_DS_MODE_DM_FILAMENT: u32 = 1;
pub const SHBT_DS_MODE_PLANETARY_CORE: u32 = 2;
pub const SHBT_DS_MODE_DARK_PROJECTILE: u32 = 3;
pub const SHBT_DS_MODE_MERGER_TIDAL_FRONT: u32 = 4;

#[repr(C, align(64))]
#[derive(Clone, Copy, Debug)]
pub struct ShbtUniversalMetricSummaryCl19 {
    pub abi_v20_magic: u32,
    pub aperture_v20_magic: u32,
    pub active_domain_mask: u32,
    pub v20_fault_mask: u32,
    pub constellation_genus_used: u64,
    pub constellation_genus_cap: u64,
    pub crt_banks_allocated: u32,
    pub arbiter_epoch_seq: u32,
    pub framing_closure_resid_q: i64,
    pub ccz4_theta_norm_log10_q: i32,
    pub tier_b_tmsv_retired_flag: u32,
    pub cl19_crc32c: u32,
    pub cl19_secded_ecc: u32,
}

#[repr(C, align(64))]
#[derive(Clone, Copy, Debug)]
pub struct ShbtSwarmMmioV20 {
    pub v19: ShbtSwarmMmioV19,
    pub cl19: ShbtUniversalMetricSummaryCl19,
}

#[repr(C, align(64))]
#[derive(Clone, Copy, Debug)]
pub struct ShbtD6SpatialCmdCl0 {
    pub aperture_magic: u32,
    pub d6_cmd_flags: u32,
    pub d6_genus_budget: u64,
    pub d6_conformal_psi_q32: u64,
    pub d6_gw_h_plus_target: f64,
    pub d6_gw_h_cross_target: f64,
    pub d6_weyl_e_cancel_norm: f64,
    pub d6_crt_limb_selector: u64,
    pub cl0_crc32c: u32,
    pub cl0_secded_ecc: u32,
}

#[repr(C, align(64))]
#[derive(Clone, Copy, Debug)]
pub struct ShbtD6SpatialTlmCl1 {
    pub d6_status_flags: u32,
    pub d6_fault_flags: u32,
    pub d6_det_gamma: f64,
    pub d6_resid_weyl_e_norm: f64,
    pub d6_resid_gw_strain: f64,
    pub d6_framing_load_nats: f64,
    pub d6_bogoliubov_leak_sq: f64,
    pub d6_crt_banks_used: u32,
    pub d6_tick_latency_as_q16: u32,
    pub cl1_crc32c: u32,
    pub cl1_secded_ecc: u32,
}

#[repr(C, align(64))]
#[derive(Clone, Copy, Debug)]
pub struct ShbtD7GravitomagCmdCl2 {
    pub d7_cmd_flags: u32,
    pub d7_kerr_horizon_guard: u32,
    pub d7_genus_budget: u64,
    pub d7_omega_lt_target_x: f64,
    pub d7_omega_lt_target_y: f64,
    pub d7_omega_lt_target_z: f64,
    pub d7_torque_cmd_nm: f64,
    pub d7_kerr_spin_a_star: f64,
    pub cl2_crc32c: u32,
    pub cl2_secded_ecc: u32,
}

#[repr(C, align(64))]
#[derive(Clone, Copy, Debug)]
pub struct ShbtD7GravitomagTlmCl3 {
    pub d7_status_flags: u32,
    pub d7_fault_flags: u32,
    pub d7_resid_curl_beta: f64,
    pub d7_weyl_b_norm: f64,
    pub d7_kerr_extract_power_w: f64,
    pub d7_kerr_eff_fraction: f64,
    pub d7_area_delta_m2: f64,
    pub d7_framing_load_nats: f64,
    pub cl3_crc32c: u32,
    pub cl3_secded_ecc: u32,
}

#[repr(C, align(64))]
#[derive(Clone, Copy, Debug)]
pub struct ShbtDarkSenseCmdCl4 {
    pub ds_cmd_flags: u32,
    pub ds_tomography_mode: u32,
    pub ds_genus_sense: u64,
    pub ds_baseline_m: f64,
    pub ds_braid_quanta_nbar: u64,
    pub ds_ccz4_fb_gain_kp: f64,
    pub ds_theta_core_rad: f64,
    pub ds_crt_limb_mask: u64,
    pub cl4_crc32c: u32,
    pub cl4_secded_ecc: u32,
}

#[repr(C, align(64))]
#[derive(Clone, Copy, Debug)]
pub struct ShbtDarkSenseTlmCl5 {
    pub ds_status_flags: u32,
    pub ds_fault_flags: u32,
    pub ds_est_weyl_e_norm: f64,
    pub ds_est_weyl_b_norm: f64,
    pub ds_est_gw_strain_h: f64,
    pub ds_est_ccz4_theta: f64,
    pub ds_qfi_strain_asd: f64,
    pub ds_qnd_wake_log10: f64,
    pub cl5_crc32c: u32,
    pub cl5_secded_ecc: u32,
}

#[repr(C, align(64))]
#[derive(Clone, Copy, Debug)]
pub struct ShbtD8TopoCmdCl6 {
    pub d8_cmd_flags: u32,
    pub d8_surgery_submode: u32,
    pub d8_genus_budget: u64,
    pub d8_target_alpha_in: f64,
    pub d8_enclave_radius_m: f64,
    pub d8_shell_thickness_m: f64,
    pub d8_target_core_mass_msun: f64,
    pub d8_target_core_radius_m: f64,
    pub cl6_crc32c: u32,
    pub cl6_secded_ecc: u32,
}

#[repr(C, align(64))]
#[derive(Clone, Copy, Debug)]
pub struct ShbtD8TopoTlmCl7 {
    pub d8_status_flags: u32,
    pub d8_fault_flags: u32,
    pub d8_sheaf_h1_rank: u32,
    pub d8_nilpotent_n2_resid_q: u32,
    pub d8_israel_tension_resid: f64,
    pub d8_impedance_rel_err: f64,
    pub d8_instanton_action_s: f64,
    pub d8_buchdahl_ratio: f64,
    pub d8_df_causal_ratio: f64,
    pub cl7_crc32c: u32,
    pub cl7_secded_ecc: u32,
}

#[repr(C, align(64))]
#[derive(Clone, Copy, Debug)]
pub struct ShbtUniversalMetricApertureV20 {
    pub d6_cmd: ShbtD6SpatialCmdCl0,
    pub d6_tlm: ShbtD6SpatialTlmCl1,
    pub d7_cmd: ShbtD7GravitomagCmdCl2,
    pub d7_tlm: ShbtD7GravitomagTlmCl3,
    pub ds_cmd: ShbtDarkSenseCmdCl4,
    pub ds_tlm: ShbtDarkSenseTlmCl5,
    pub d8_cmd: ShbtD8TopoCmdCl6,
    pub d8_tlm: ShbtD8TopoTlmCl7,
}

/* Compile-time layout assertions mirroring include/shbt_swarm_abi_v20.h */
const _: () = {
    assert!(size_of::<ShbtSwarmMmioV19>() == 1216);
    assert!(size_of::<ShbtUniversalMetricSummaryCl19>() == 64);
    assert!(align_of::<ShbtUniversalMetricSummaryCl19>() == 64);
    assert!(size_of::<ShbtSwarmMmioV20>() == 1280);
    assert!(align_of::<ShbtSwarmMmioV20>() == 64);
    assert!(offset_of!(ShbtSwarmMmioV20, v19) == 0);
    assert!(offset_of!(ShbtSwarmMmioV20, cl19) == 0x04C0);
    assert!(size_of::<ShbtUniversalMetricApertureV20>() == 512);
    assert!(align_of::<ShbtUniversalMetricApertureV20>() == 64);
    assert!(offset_of!(ShbtUniversalMetricSummaryCl19, cl19_crc32c) == 0x38);
    assert!(offset_of!(ShbtUniversalMetricSummaryCl19, cl19_secded_ecc) == 0x3C);
    assert!(offset_of!(ShbtD6SpatialCmdCl0, cl0_crc32c) == 0x38);
    assert!(offset_of!(ShbtD6SpatialCmdCl0, cl0_secded_ecc) == 0x3C);
    assert!(offset_of!(ShbtD6SpatialTlmCl1, cl1_crc32c) == 0x38);
    assert!(offset_of!(ShbtD6SpatialTlmCl1, cl1_secded_ecc) == 0x3C);
    assert!(offset_of!(ShbtD7GravitomagCmdCl2, cl2_crc32c) == 0x38);
    assert!(offset_of!(ShbtD7GravitomagCmdCl2, cl2_secded_ecc) == 0x3C);
    assert!(offset_of!(ShbtD7GravitomagTlmCl3, cl3_crc32c) == 0x38);
    assert!(offset_of!(ShbtD7GravitomagTlmCl3, cl3_secded_ecc) == 0x3C);
    assert!(offset_of!(ShbtDarkSenseCmdCl4, cl4_crc32c) == 0x38);
    assert!(offset_of!(ShbtDarkSenseCmdCl4, cl4_secded_ecc) == 0x3C);
    assert!(offset_of!(ShbtDarkSenseTlmCl5, cl5_crc32c) == 0x38);
    assert!(offset_of!(ShbtDarkSenseTlmCl5, cl5_secded_ecc) == 0x3C);
    assert!(offset_of!(ShbtD8TopoCmdCl6, cl6_crc32c) == 0x38);
    assert!(offset_of!(ShbtD8TopoCmdCl6, cl6_secded_ecc) == 0x3C);
    assert!(offset_of!(ShbtD8TopoTlmCl7, cl7_crc32c) == 0x38);
    assert!(offset_of!(ShbtD8TopoTlmCl7, cl7_secded_ecc) == 0x3C);
    assert!(
        (SHBT_HYPERFRAME_SRAM_BASE_ADDR
            - (SHBT_UNIV_METRIC_APERTURE_BASE_ADDR + SHBT_UNIV_METRIC_APERTURE_SIZE_BYTES as u64))
            == SHBT_V20_GUARD_GAP_BYTES as u64
    );
};

/// Castagnoli CRC-32C (RFC 3720, reflected polynomial `0x82F63B78`).
/// Standard check vector: `crc32c_castagnoli(b"123456789") == 0xE3069283`.
pub fn crc32c_castagnoli(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    let mut i = 0usize;
    while i < bytes.len() {
        crc ^= bytes[i] as u32;
        let mut b = 0u32;
        while b < 8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (SHBT_CRC32C_CASTAGNOLI_POLY_REV & mask);
            b += 1;
        }
        i += 1;
    }
    !crc
}

/// Fold bytes `[0..60]` of a 64-byte cache line into a 64-bit word and compute
/// Hamming(72,64) SECDED parity byte.
pub fn secded_parity_cl64(cl64: &[u8; 64]) -> u32 {
    let mut fold: u64 = 0;
    let mut i = 0usize;
    while i < 60 {
        let w = u32::from_le_bytes([cl64[i], cl64[i + 1], cl64[i + 2], cl64[i + 3]]);
        fold ^= (w as u64) << if (i & 4) != 0 { 32 } else { 0 };
        i += 4;
    }
    let p0 = (fold & 0xAAAA_AAAA_AAAA_AAAA).count_ones() & 1;
    let p1 = (fold & 0xCCCC_CCCC_CCCC_CCCC).count_ones() & 1;
    let p2 = (fold & 0xF0F0_F0F0_F0F0_F0F0).count_ones() & 1;
    let p3 = (fold & 0xFF00_FF00_FF00_FF00).count_ones() & 1;
    let p4 = (fold & 0xFFFF_0000_FFFF_0000).count_ones() & 1;
    let p5 = (fold & 0xFFFF_FFFF_0000_0000).count_ones() & 1;
    let overall = (fold.count_ones() + p0 + p1 + p2 + p3 + p4 + p5) & 1;
    p0 | (p1 << 1) | (p2 << 2) | (p3 << 3) | (p4 << 4) | (p5 << 5) | (overall << 6)
}

/// Encode Castagnoli CRC-32C (`+0x38`) and Hamming(72,64) SECDED (`+0x3C`) on a 64 B cache line.
pub fn encode_cl64_v20(cl64: &mut [u8; 64]) {
    let crc = crc32c_castagnoli(&cl64[0..56]);
    cl64[56..60].copy_from_slice(&crc.to_le_bytes());
    let ecc = secded_parity_cl64(cl64);
    cl64[60..64].copy_from_slice(&ecc.to_le_bytes());
}

/// Verify Castagnoli CRC-32C (`+0x38`) and Hamming(72,64) SECDED (`+0x3C`) on a 64 B cache line.
pub fn verify_cl64_v20(cl64: &[u8; 64]) -> bool {
    let expected_crc = crc32c_castagnoli(&cl64[0..56]);
    let stored_crc = u32::from_le_bytes([cl64[56], cl64[57], cl64[58], cl64[59]]);
    let expected_ecc = secded_parity_cl64(cl64);
    let stored_ecc = u32::from_le_bytes([cl64[60], cl64[61], cl64[62], cl64[63]]);
    expected_crc == stored_crc && expected_ecc == stored_ecc
}

/// Full layout, CRC-32C self-test (`"123456789" -> 0xE3069283`), guard-gap, and SECDED verifier.
pub fn verify_abi_v20_layout_and_ecc() -> bool {
    let crc_check = crc32c_castagnoli(b"123456789") == 0xE306_9283;
    let layout_ok = size_of::<ShbtSwarmMmioV20>() == SHBT_SWARM_MMIO_V20_SIZE_BYTES
        && offset_of!(ShbtSwarmMmioV20, cl19) == SHBT_SWARM_MMIO_V20_CL19_OFFSET
        && size_of::<ShbtUniversalMetricApertureV20>() == SHBT_UNIV_METRIC_APERTURE_SIZE_BYTES
        && (SHBT_HYPERFRAME_SRAM_BASE_ADDR - SHBT_V20_GUARD_GAP_START_ADDR)
            == SHBT_V20_GUARD_GAP_BYTES as u64;

    let mut cl = [0u8; 64];
    cl[0..4].copy_from_slice(&SHBT_SWARM_ABI_V20_MAGIC.to_le_bytes());
    cl[4..8].copy_from_slice(&SHBT_UNIV_METRIC_APERTURE_MAGIC.to_le_bytes());
    encode_cl64_v20(&mut cl);
    let clean_ok = verify_cl64_v20(&cl);

    // Inject 1-bit flip -> must detect mismatch
    let mut corrupt1 = cl;
    corrupt1[10] ^= 0x01;
    let det1 = !verify_cl64_v20(&corrupt1);

    // Inject 2-bit flip -> must detect mismatch
    let mut corrupt2 = cl;
    corrupt2[10] ^= 0x03;
    let det2 = !verify_cl64_v20(&corrupt2);

    crc_check && layout_ok && clean_ok && det1 && det2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_abi_v20_layout_crc_secded_and_guard_gap() {
        assert_eq!(crc32c_castagnoli(b"123456789"), 0xE306_9283);
        assert!(verify_abi_v20_layout_and_ecc());
        assert_eq!(size_of::<ShbtSwarmMmioV20>(), 1280);
        assert_eq!(size_of::<ShbtUniversalMetricApertureV20>(), 512);
        assert_eq!(SHBT_V20_GUARD_GAP_BYTES, 60_928);
    }
}
