//! `crates/shbt-swarm-mmio/src/abi_v18.rs`
//! Rust `#![no_std]` Mirror of Release v10.100 / C11 ABI v18.0 (`0x00120312`).
//! Preserves `ShbtSwarmMmioV17` (1,088 B, CL0..CL16) byte-identically, appends
//! `CL17` (`0x70000440`, 64 B -> 1,152 B / 18 CL), and defines the 256 B
//! Physics-Closure & Multi-Domain Arbiter Aperture at `0x7000F000` (`0x00120001`).

#![forbid(unsafe_code)]

use crate::{crc32c_castagnoli, ShbtSwarmMmioV17, SHBT_SWARM_G_HOM_MIN, SHBT_SWARM_HYPERFRAME_SRAM_BASE};
use core::mem::{align_of, offset_of, size_of};

pub const SHBT_SWARM_ABI_V18_MAGIC: u32 = 0x0012_0312;
pub const SHBT_ABI_V18_MAGIC: u32 = SHBT_SWARM_ABI_V18_MAGIC;
pub const SHBT_SWARM_V18_FORMAL_PROOFS: u32 = 178;
pub const SHBT_SWARM_V18_HIL_GATES_COUNT: u32 = 492;
pub const SHBT_SWARM_V18_MMIO_CACHELINE_COUNT: usize = 18;
pub const SHBT_SWARM_V18_MMIO_TOTAL_SIZE: usize = 1152;
pub const SHBT_CL17_SUMMARY_ADDR: u64 = 0x7000_0440;
pub const SHBT_CLOSURE_APERTURE_ADDR: u64 = 0x7000_F000;
pub const SHBT_CLOSURE_APERTURE_MAGIC: u32 = 0x0012_0001;

pub const SHBT_V18_FLAG_CINF_KERNEL: u32 = 1u32 << 0;
pub const SHBT_V18_FLAG_BALLAST_HOLD: u32 = 1u32 << 1;
pub const SHBT_V18_FLAG_HYBRID_BL: u32 = 1u32 << 2;
pub const SHBT_V18_FLAG_NHOM_1K: u32 = 1u32 << 3;
pub const SHBT_V18_FLAG_MSF_LOCK: u32 = 1u32 << 4;
pub const SHBT_V18_FLAG_BCH_CT: u32 = 1u32 << 5;

pub const SHBT_V18_FAULT_SECDED_DED: u32 = 1u32 << 0;
pub const SHBT_V18_FAULT_CRT_1LIMB_CONT: u32 = 1u32 << 1;
pub const SHBT_V18_FAULT_BCH_RESIDUAL: u32 = 1u32 << 2;
pub const SHBT_V18_FAULT_GW_ABORT: u32 = 1u32 << 3;
pub const SHBT_V18_FAULT_BL_STOICH: u32 = 1u32 << 4;
pub const SHBT_V18_FAULT_ZOELLY_UNSUPPORTED: u32 = 1u32 << 5;
pub const SHBT_V18_FAULT_MSF_TILT: u32 = 1u32 << 6;
pub const SHBT_V18_FAULT_FRAMING_ARB: u32 = 1u32 << 7;

#[repr(C, align(64))]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct ShbtClosureSummaryCl17 {
    pub magic: u32,
    pub closure_flags: u32,
    pub total_allocated_genus: u64,
    pub metric_hold_ballast_j: u64,
    pub active_nhom_multiplicity: u32,
    pub stoich_mode_and_eta_q16: u32,
    pub kappa_ghy_w_per_mc: f64,
    pub cech_tilt_margin_mps: f64,
    pub max_abort_gw_strain_log10: f64,
    pub fault_bits_v18: u32,
    pub secded_ecc_crc32: u32,
}

#[repr(C, align(64))]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ShbtSwarmMmioV18 {
    pub v17: ShbtSwarmMmioV17,
    pub cl17: ShbtClosureSummaryCl17,
}

#[repr(C, align(64))]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct ShbtPhysicsClosureApertureV18 {
    /* CL0 (+0x00..+0x3F): Dark-BCR Algebra, 10-Limb CRT, BCH Counter-Term & Reactive Floor */
    pub magic: u32,
    pub abi_version: u32,
    pub crt_radix_limbs: u32,
    pub grad_aware_genus_min: u32,
    pub bch_residual_after_ct: f64,
    pub virasoro_grad_weight_dh: f64,
    pub reactive_kms_power_w: f64,
    pub recoil_momentum_power_w: f64,
    pub abort_ballast_gw_strain: f64,
    pub bcr_closure_faults: u32,
    pub cl0_secded_ecc: u32,
    /* CL1 (+0x40..+0x7F): Focused Supervoid Synthesis Closure */
    pub g_hom_allocated: u64,
    pub rho_dm_canonical_kg_m3: f64,
    pub brown_york_1au_flux_w_m2: f64,
    pub mdot_d2_stoich_kg_s: f64,
    pub compact_kernel_alpha: f64,
    pub zoelly_buckling_ratio: f64,
    pub cv_thermal_shock_dt_k: f64,
    pub void_closure_flags: u32,
    pub cl1_secded_ecc: u32,
    /* CL2 (+0x80..+0xBF): Dark-Warp & Courier Closure */
    pub kappa_ghy_coupling: f64,
    pub kappa_wh_true_s_inv: f64,
    pub kp_zk_bcr_damping_s_inv: f64,
    pub origin_tidal_rcap_max_m: f64,
    pub active_nhom_fibers: u64,
    pub v_pec_host_kms: f64,
    pub dai_freed_eta_residual: f64,
    pub warp_closure_flags: u32,
    pub cl2_secded_ecc: u32,
    /* CL3 (+0xC0..+0xFF): Unified Co-Inductive Multi-Domain Genus Arbiter */
    pub g_domain1_matterfold: u64,
    pub g_domain2_ghostgrav: u64,
    pub g_domain3_warpsoliton: u64,
    pub g_domain4_crosslapse_void: u64,
    pub g_domain5_quine_comm: u64,
    pub crt_bank_high_watermark: u64,
    pub additive_framing_defect: f64,
    pub arbiter_status_flags: u32,
    pub cl3_secded_ecc: u32,
}

const _: () = {
    assert!(size_of::<ShbtSwarmMmioV17>() == 1088);
    assert!(size_of::<ShbtClosureSummaryCl17>() == 64);
    assert!(align_of::<ShbtClosureSummaryCl17>() == 64);
    assert!(offset_of!(ShbtClosureSummaryCl17, secded_ecc_crc32) == 0x3C);
    assert!(size_of::<ShbtSwarmMmioV18>() == 1152);
    assert!(align_of::<ShbtSwarmMmioV18>() == 64);
    assert!(offset_of!(ShbtSwarmMmioV18, v17) == 0x0000);
    assert!(offset_of!(ShbtSwarmMmioV18, cl17) == 0x0440);
    assert!(size_of::<ShbtPhysicsClosureApertureV18>() == 256);
    assert!(align_of::<ShbtPhysicsClosureApertureV18>() == 64);
    assert!(offset_of!(ShbtPhysicsClosureApertureV18, cl0_secded_ecc) == 0x3C);
    assert!(offset_of!(ShbtPhysicsClosureApertureV18, cl1_secded_ecc) == 0x7C);
    assert!(offset_of!(ShbtPhysicsClosureApertureV18, cl2_secded_ecc) == 0xBC);
    assert!(offset_of!(ShbtPhysicsClosureApertureV18, cl3_secded_ecc) == 0xFC);
    assert!(
        SHBT_SWARM_HYPERFRAME_SRAM_BASE
            - (SHBT_CLOSURE_APERTURE_ADDR + size_of::<ShbtPhysicsClosureApertureV18>() as u64)
            == 69_376
    );
};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum V18SecdedStatus {
    Clean,
    SingleCorrected { bit_index: usize },
    DoubleDetected,
}

/// Encodes Castagnoli CRC-32C SECDED over bytes `[0..60]` into `[60..64]`.
pub fn encode_v18_cl_secded(line: &mut [u8; 64]) {
    let crc = crc32c_castagnoli(&line[..60]);
    let le = crc.to_le_bytes();
    line[60] = le[0];
    line[61] = le[1];
    line[62] = le[2];
    line[63] = le[3];
}

/// Scrubs a 64-byte cache line using Castagnoli CRC-32C SECDED (`d_min >= 6` over 512 bits).
pub fn scrub_v18_cl_secded(line: &mut [u8; 64]) -> V18SecdedStatus {
    let stored = u32::from_le_bytes([line[60], line[61], line[62], line[63]]);
    let computed = crc32c_castagnoli(&line[..60]);
    let syn = computed ^ stored;
    if syn == 0 {
        return V18SecdedStatus::Clean;
    }
    if (syn & (syn - 1)) == 0 {
        let bit = syn.trailing_zeros() as usize;
        let repaired = (stored ^ syn).to_le_bytes();
        line[60] = repaired[0];
        line[61] = repaired[1];
        line[62] = repaired[2];
        line[63] = repaired[3];
        return V18SecdedStatus::SingleCorrected {
            bit_index: 480 + bit,
        };
    }

    let mut scratch = [0u8; 60];
    let crc_zero = crc32c_castagnoli(&scratch);
    let mut b = 0usize;
    while b < 480 {
        scratch[b / 8] = 1u8 << (b % 8);
        let s_b = crc32c_castagnoli(&scratch) ^ crc_zero;
        scratch[b / 8] = 0;
        if s_b == syn {
            line[b / 8] ^= 1u8 << (b % 8);
            return V18SecdedStatus::SingleCorrected { bit_index: b };
        }
        b += 1;
    }
    V18SecdedStatus::DoubleDetected
}

#[inline]
fn put_u32(buf: &mut [u8; 64], off: usize, v: u32) {
    let b = v.to_le_bytes();
    buf[off] = b[0];
    buf[off + 1] = b[1];
    buf[off + 2] = b[2];
    buf[off + 3] = b[3];
}

#[inline]
fn put_u64(buf: &mut [u8; 64], off: usize, v: u64) {
    let b = v.to_le_bytes();
    let mut i = 0;
    while i < 8 {
        buf[off + i] = b[i];
        i += 1;
    }
}

#[inline]
fn put_f64(buf: &mut [u8; 64], off: usize, v: f64) {
    put_u64(buf, off, v.to_bits());
}

#[inline]
fn get_u32(buf: &[u8; 64], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

#[inline]
fn get_u64(buf: &[u8; 64], off: usize) -> u64 {
    u64::from_le_bytes([
        buf[off],
        buf[off + 1],
        buf[off + 2],
        buf[off + 3],
        buf[off + 4],
        buf[off + 5],
        buf[off + 6],
        buf[off + 7],
    ])
}

#[inline]
fn get_f64(buf: &[u8; 64], off: usize) -> f64 {
    f64::from_bits(get_u64(buf, off))
}

impl ShbtClosureSummaryCl17 {
    pub fn to_bytes(&self) -> [u8; 64] {
        let mut buf = [0u8; 64];
        put_u32(&mut buf, 0x00, self.magic);
        put_u32(&mut buf, 0x04, self.closure_flags);
        put_u64(&mut buf, 0x08, self.total_allocated_genus);
        put_u64(&mut buf, 0x10, self.metric_hold_ballast_j);
        put_u32(&mut buf, 0x18, self.active_nhom_multiplicity);
        put_u32(&mut buf, 0x1C, self.stoich_mode_and_eta_q16);
        put_f64(&mut buf, 0x20, self.kappa_ghy_w_per_mc);
        put_f64(&mut buf, 0x28, self.cech_tilt_margin_mps);
        put_f64(&mut buf, 0x30, self.max_abort_gw_strain_log10);
        put_u32(&mut buf, 0x38, self.fault_bits_v18);
        put_u32(&mut buf, 0x3C, self.secded_ecc_crc32);
        buf
    }

    pub fn from_bytes(buf: &[u8; 64]) -> Self {
        Self {
            magic: get_u32(buf, 0x00),
            closure_flags: get_u32(buf, 0x04),
            total_allocated_genus: get_u64(buf, 0x08),
            metric_hold_ballast_j: get_u64(buf, 0x10),
            active_nhom_multiplicity: get_u32(buf, 0x18),
            stoich_mode_and_eta_q16: get_u32(buf, 0x1C),
            kappa_ghy_w_per_mc: get_f64(buf, 0x20),
            cech_tilt_margin_mps: get_f64(buf, 0x28),
            max_abort_gw_strain_log10: get_f64(buf, 0x30),
            fault_bits_v18: get_u32(buf, 0x38),
            secded_ecc_crc32: get_u32(buf, 0x3C),
        }
    }

    pub fn encode_secded(&mut self) {
        let mut buf = self.to_bytes();
        encode_v18_cl_secded(&mut buf);
        self.secded_ecc_crc32 = get_u32(&buf, 0x3C);
    }

    pub fn validate(&self) -> u32 {
        let mut faults = self.fault_bits_v18;
        let mut buf = self.to_bytes();
        if scrub_v18_cl_secded(&mut buf) == V18SecdedStatus::DoubleDetected {
            faults |= SHBT_V18_FAULT_SECDED_DED;
        }
        if self.magic != SHBT_SWARM_ABI_V18_MAGIC {
            faults |= SHBT_V18_FAULT_SECDED_DED;
        }
        if self.max_abort_gw_strain_log10 > -120.0 || !self.max_abort_gw_strain_log10.is_finite() {
            faults |= SHBT_V18_FAULT_GW_ABORT;
        }
        if self.cech_tilt_margin_mps <= 0.0 || self.kappa_ghy_w_per_mc <= 0.0 {
            faults |= SHBT_V18_FAULT_MSF_TILT;
        }
        if self.active_nhom_multiplicity == 0 {
            faults |= SHBT_V18_FAULT_FRAMING_ARB;
        }
        faults
    }
}

impl ShbtPhysicsClosureApertureV18 {
    pub fn cl_to_bytes(&self, cl: usize) -> [u8; 64] {
        let mut buf = [0u8; 64];
        match cl {
            0 => {
                put_u32(&mut buf, 0x00, self.magic);
                put_u32(&mut buf, 0x04, self.abi_version);
                put_u32(&mut buf, 0x08, self.crt_radix_limbs);
                put_u32(&mut buf, 0x0C, self.grad_aware_genus_min);
                put_f64(&mut buf, 0x10, self.bch_residual_after_ct);
                put_f64(&mut buf, 0x18, self.virasoro_grad_weight_dh);
                put_f64(&mut buf, 0x20, self.reactive_kms_power_w);
                put_f64(&mut buf, 0x28, self.recoil_momentum_power_w);
                put_f64(&mut buf, 0x30, self.abort_ballast_gw_strain);
                put_u32(&mut buf, 0x38, self.bcr_closure_faults);
                put_u32(&mut buf, 0x3C, self.cl0_secded_ecc);
            }
            1 => {
                put_u64(&mut buf, 0x00, self.g_hom_allocated);
                put_f64(&mut buf, 0x08, self.rho_dm_canonical_kg_m3);
                put_f64(&mut buf, 0x10, self.brown_york_1au_flux_w_m2);
                put_f64(&mut buf, 0x18, self.mdot_d2_stoich_kg_s);
                put_f64(&mut buf, 0x20, self.compact_kernel_alpha);
                put_f64(&mut buf, 0x28, self.zoelly_buckling_ratio);
                put_f64(&mut buf, 0x30, self.cv_thermal_shock_dt_k);
                put_u32(&mut buf, 0x38, self.void_closure_flags);
                put_u32(&mut buf, 0x3C, self.cl1_secded_ecc);
            }
            2 => {
                put_f64(&mut buf, 0x00, self.kappa_ghy_coupling);
                put_f64(&mut buf, 0x08, self.kappa_wh_true_s_inv);
                put_f64(&mut buf, 0x10, self.kp_zk_bcr_damping_s_inv);
                put_f64(&mut buf, 0x18, self.origin_tidal_rcap_max_m);
                put_u64(&mut buf, 0x20, self.active_nhom_fibers);
                put_f64(&mut buf, 0x28, self.v_pec_host_kms);
                put_f64(&mut buf, 0x30, self.dai_freed_eta_residual);
                put_u32(&mut buf, 0x38, self.warp_closure_flags);
                put_u32(&mut buf, 0x3C, self.cl2_secded_ecc);
            }
            _ => {
                put_u64(&mut buf, 0x00, self.g_domain1_matterfold);
                put_u64(&mut buf, 0x08, self.g_domain2_ghostgrav);
                put_u64(&mut buf, 0x10, self.g_domain3_warpsoliton);
                put_u64(&mut buf, 0x18, self.g_domain4_crosslapse_void);
                put_u64(&mut buf, 0x20, self.g_domain5_quine_comm);
                put_u64(&mut buf, 0x28, self.crt_bank_high_watermark);
                put_f64(&mut buf, 0x30, self.additive_framing_defect);
                put_u32(&mut buf, 0x38, self.arbiter_status_flags);
                put_u32(&mut buf, 0x3C, self.cl3_secded_ecc);
            }
        }
        buf
    }

    pub fn encode_all_secded(&mut self) {
        let mut b0 = self.cl_to_bytes(0);
        encode_v18_cl_secded(&mut b0);
        self.cl0_secded_ecc = get_u32(&b0, 0x3C);

        let mut b1 = self.cl_to_bytes(1);
        encode_v18_cl_secded(&mut b1);
        self.cl1_secded_ecc = get_u32(&b1, 0x3C);

        let mut b2 = self.cl_to_bytes(2);
        encode_v18_cl_secded(&mut b2);
        self.cl2_secded_ecc = get_u32(&b2, 0x3C);

        let mut b3 = self.cl_to_bytes(3);
        encode_v18_cl_secded(&mut b3);
        self.cl3_secded_ecc = get_u32(&b3, 0x3C);
    }

    pub fn validate(&self) -> u32 {
        let mut faults = self.bcr_closure_faults | self.arbiter_status_flags;
        let mut cl = 0usize;
        while cl < 4 {
            let mut b = self.cl_to_bytes(cl);
            if scrub_v18_cl_secded(&mut b) == V18SecdedStatus::DoubleDetected {
                faults |= SHBT_V18_FAULT_SECDED_DED;
            }
            cl += 1;
        }
        if self.magic != SHBT_CLOSURE_APERTURE_MAGIC || self.abi_version != SHBT_SWARM_ABI_V18_MAGIC {
            faults |= SHBT_V18_FAULT_SECDED_DED;
        }
        if self.crt_radix_limbs == 0
            || (self.crt_radix_limbs < 10
                && (self.crt_radix_limbs != 1 || self.virasoro_grad_weight_dh != 0.0))
        {
            faults |= SHBT_V18_FAULT_CRT_1LIMB_CONT;
        }
        if self.grad_aware_genus_min < 6 || self.bch_residual_after_ct > 1.0e-120 {
            faults |= SHBT_V18_FAULT_BCH_RESIDUAL;
        }
        if self.abort_ballast_gw_strain > 1.0e-120 {
            faults |= SHBT_V18_FAULT_GW_ABORT;
        }
        if self.g_hom_allocated < SHBT_SWARM_G_HOM_MIN || self.compact_kernel_alpha <= 0.0 {
            faults |= SHBT_V18_FAULT_BL_STOICH;
        }
        if self.zoelly_buckling_ratio >= 1.0 {
            faults |= SHBT_V18_FAULT_ZOELLY_UNSUPPORTED;
        }
        if self.v_pec_host_kms < 0.0 || self.v_pec_host_kms > 3000.0 || self.dai_freed_eta_residual != 0.0 {
            faults |= SHBT_V18_FAULT_MSF_TILT;
        }
        if self.additive_framing_defect != 0.0 {
            faults |= SHBT_V18_FAULT_FRAMING_ARB;
        }
        faults
    }

    pub fn new_nominal() -> Self {
        let mut ap = Self {
            magic: SHBT_CLOSURE_APERTURE_MAGIC,
            abi_version: SHBT_SWARM_ABI_V18_MAGIC,
            crt_radix_limbs: 10,
            grad_aware_genus_min: 6,
            bch_residual_after_ct: 0.0,
            virasoro_grad_weight_dh: 12.5,
            reactive_kms_power_w: 26_666.20,
            recoil_momentum_power_w: 482.35e12,
            abort_ballast_gw_strain: 5.5242e-129,
            bcr_closure_faults: 0,
            cl0_secded_ecc: 0,
            g_hom_allocated: SHBT_SWARM_G_HOM_MIN,
            rho_dm_canonical_kg_m3: 2.218_542_34e-27,
            brown_york_1au_flux_w_m2: 2.837_435e8,
            mdot_d2_stoich_kg_s: 3.322_706_86e8,
            compact_kernel_alpha: 0.010,
            zoelly_buckling_ratio: 0.863,
            cv_thermal_shock_dt_k: 2.802e-14,
            void_closure_flags: SHBT_V18_FLAG_CINF_KERNEL | SHBT_V18_FLAG_HYBRID_BL,
            cl1_secded_ecc: 0,
            kappa_ghy_coupling: 2.871_544_35e11,
            kappa_wh_true_s_inv: 1.609_772e5,
            kp_zk_bcr_damping_s_inv: 2.939_447e15,
            origin_tidal_rcap_max_m: 4.4144,
            active_nhom_fibers: 1_000,
            v_pec_host_kms: 3_000.0,
            dai_freed_eta_residual: 0.0,
            warp_closure_flags: SHBT_V18_FLAG_NHOM_1K | SHBT_V18_FLAG_MSF_LOCK,
            cl2_secded_ecc: 0,
            g_domain1_matterfold: 16,
            g_domain2_ghostgrav: 16,
            g_domain3_warpsoliton: 783_653_674,
            g_domain4_crosslapse_void: 38_688,
            g_domain5_quine_comm: 87,
            crt_bank_high_watermark: 271,
            additive_framing_defect: 0.0,
            arbiter_status_flags: 0,
            cl3_secded_ecc: 0,
        };
        ap.encode_all_secded();
        ap
    }
}

/// Self-test verifying ABI v18.0 struct sizes, offsets, guard gap, and 512-bit CRC-32C SECDED.
pub fn verify_abi_v18_layout_and_ecc() -> bool {
    let mut cl17 = ShbtClosureSummaryCl17 {
        magic: SHBT_SWARM_ABI_V18_MAGIC,
        closure_flags: SHBT_V18_FLAG_CINF_KERNEL
            | SHBT_V18_FLAG_BALLAST_HOLD
            | SHBT_V18_FLAG_HYBRID_BL
            | SHBT_V18_FLAG_NHOM_1K
            | SHBT_V18_FLAG_MSF_LOCK
            | SHBT_V18_FLAG_BCH_CT,
        total_allocated_genus: 783_692_481,
        metric_hold_ballast_j: (8.629e20f64).to_bits(),
        active_nhom_multiplicity: 1_000,
        stoich_mode_and_eta_q16: (1u32 << 24) | 0x0001_0000,
        kappa_ghy_w_per_mc: 2.871_544_35e11,
        cech_tilt_margin_mps: 4.1308e-3,
        max_abort_gw_strain_log10: -128.257,
        fault_bits_v18: 0,
        secded_ecc_crc32: 0,
    };
    cl17.encode_secded();
    if cl17.validate() != 0 {
        return false;
    }

    let baseline = cl17.to_bytes();
    let mut bit = 0usize;
    while bit < 512 {
        let mut corrupt = baseline;
        corrupt[bit / 8] ^= 1u8 << (bit % 8);
        let st = scrub_v18_cl_secded(&mut corrupt);
        if st != (V18SecdedStatus::SingleCorrected { bit_index: bit }) || corrupt != baseline {
            return false;
        }
        bit += 1;
    }

    let mut ded = baseline;
    ded[1] ^= 0x05;
    if scrub_v18_cl_secded(&mut ded) != V18SecdedStatus::DoubleDetected {
        return false;
    }

    let ap = ShbtPhysicsClosureApertureV18::new_nominal();
    ap.validate() == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_abi_v18_layout_secded_and_aperture() {
        assert!(verify_abi_v18_layout_and_ecc());
        let mut ap = ShbtPhysicsClosureApertureV18::new_nominal();
        ap.zoelly_buckling_ratio = 4.1454;
        ap.crt_radix_limbs = 1;
        ap.encode_all_secded();
        let f = ap.validate();
        assert_ne!(f & SHBT_V18_FAULT_ZOELLY_UNSUPPORTED, 0);
        assert_ne!(f & SHBT_V18_FAULT_CRT_1LIMB_CONT, 0);
    }
}
