//! `crates/shbt-swarm-mmio/src/abi_v19.rs`
//! Rust `#![no_std]` Mirror of Release v10.200 / C11 ABI v19.0 (`0x00130312`).
//! Preserves `ShbtSwarmMmioV18` (1,152 B, CL0..CL17) byte-identically, appends
//! `CL18` (`0x70000480`, 64 B -> 1,216 B / 19 CL), and defines the 256 B
//! Standalone Tier-A Nucleation & Drip-Bootstrap Aperture at `0x70010000` (`0x00130001`),
//! preserving an exact 65,280-byte guard gap before Hyperframe SRAM at `0x70020000`.

#![forbid(unsafe_code)]

use crate::{
    encode_v18_cl_secded, scrub_v18_cl_secded, ShbtSwarmMmioV18, V18SecdedStatus,
    SHBT_SWARM_HYPERFRAME_SRAM_BASE,
};
use core::mem::{align_of, offset_of, size_of};

pub const SHBT_SWARM_ABI_V19_MAGIC: u32 = 0x0013_0312;
pub const SHBT_ABI_V19_MAGIC: u32 = SHBT_SWARM_ABI_V19_MAGIC;
pub const SHBT_SWARM_V19_FORMAL_PROOFS: u32 = 186;
pub const SHBT_SWARM_V19_HIL_GATES_COUNT: u32 = 508;
pub const SHBT_SWARM_V19_MMIO_CACHELINE_COUNT: usize = 19;
pub const SHBT_SWARM_V19_MMIO_TOTAL_SIZE: usize = 1216;
pub const SHBT_CL18_COLD_BOOT_ADDR: u64 = 0x7000_0480;
pub const SHBT_NUCLEATION_APERTURE_ADDR: u64 = 0x7001_0000;
pub const SHBT_NUCLEATION_APERTURE_MAGIC: u32 = 0x0013_0001;
pub const SHBT_V19_SRAM_GUARD_BYTES: u64 = 65_280;
pub const SHBT_AIRBRIDGE_NILPOTENT_TOKEN: u32 = 0x4E32_3030;

/* Platform identifiers (boot_platform_and_flags[3:0] and CL0.platform_id) */
pub const SHBT_BOOT_PLAT_NONE: u32 = 0;
pub const SHBT_BOOT_PLAT_SUB10MK_3DNB: u32 = 1;
pub const SHBT_BOOT_PLAT_4K2_DCE_PIC: u32 = 2;
pub const SHBT_BOOT_PLAT_CRYO_PIC_MICRO: u32 = 3;
pub const SHBT_BOOT_PLAT_LEGACY_HBT_MARX: u32 = 4;

/* Boot status flags (boot_platform_and_flags[31:16]) */
pub const SHBT_V19_FLAG_MORSE_SEQ_LOCK: u32 = 1u32 << 16;
pub const SHBT_V19_FLAG_AIRBRIDGE_0W: u32 = 1u32 << 17;
pub const SHBT_V19_FLAG_DRIP_ENERGY_POS: u32 = 1u32 << 18;
pub const SHBT_V19_FLAG_FULL_BUS_87_LOCK: u32 = 1u32 << 19;
pub const SHBT_V19_FLAG_SUPERVOID_PERC: u32 = 1u32 << 20;
pub const SHBT_V19_FLAG_PILOT_RO_HARDENED: u32 = 1u32 << 21;
pub const SHBT_V19_FLAG_BLACKSTART_ARMED: u32 = 1u32 << 22;
pub const SHBT_V19_FLAG_ZERO_MAGAZINE: u32 = 1u32 << 23;

/* Cold-Boot & Black-Start Fault Bitmask */
pub const SHBT_V19_FAULT_SECDED_DED: u32 = 1u32 << 0;
pub const SHBT_V19_FAULT_MORSE_UNDERFLOW: u32 = 1u32 << 1;
pub const SHBT_V19_FAULT_THERMAL_NOGO: u32 = 1u32 << 2;
pub const SHBT_V19_FAULT_TRANSMON_CAP_NOGO: u32 = 1u32 << 3;
pub const SHBT_V19_FAULT_PHASE_JITTER: u32 = 1u32 << 4;
pub const SHBT_V19_FAULT_BRILLOUIN_EXCESS: u32 = 1u32 << 5;
pub const SHBT_V19_FAULT_CARDY_STARVATION: u32 = 1u32 << 6;
pub const SHBT_V19_FAULT_KMS_DEFICIT: u32 = 1u32 << 7;
pub const SHBT_V19_FAULT_DAIFREED_RATE: u32 = 1u32 << 8;
pub const SHBT_V19_FAULT_ESW_SUPERLUMINAL: u32 = 1u32 << 9;
pub const SHBT_V19_FAULT_BOUSSO_CONGEST: u32 = 1u32 << 10;
pub const SHBT_V19_FAULT_PILOT_VIOLATION: u32 = 1u32 << 11;

#[repr(C, align(64))]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct ShbtColdBootSummaryCl18 {
    pub magic: u32,
    pub boot_platform_and_flags: u32,
    pub pilot_light_genus: u64,
    pub active_pool_genus: u64,
    pub stage0_pulse_energy_j: f64,
    pub micro_seed_zpe_power_w: f64,
    pub throttled_kms_floor_w: f64,
    pub visible_driver_power_w: f64,
    pub boot_fault_bits_v19: u32,
    pub secded_ecc_crc32: u32,
}

#[repr(C, align(64))]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ShbtSwarmMmioV19 {
    pub v18: ShbtSwarmMmioV18,
    pub cl18: ShbtColdBootSummaryCl18,
}

#[repr(C, align(64))]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct ShbtNucleationApertureV19 {
    /* CL0 (+0x00..+0x3F) */
    pub magic: u32,
    pub abi_version: u32,
    pub platform_id: u32,
    pub morse_step_genus_k: u32,
    pub cryo_temp_mk_q16: u32,
    pub thermal_photon_occ_log10_q16: i32,
    pub stinespring_theta_rad: f64,
    pub morse_step_energy_j: f64,
    pub phase_jitter_rms_rad: f64,
    pub brillouin_phonon_j: f64,
    pub cl0_stage0_faults: u32,
    pub cl0_secded_ecc_crc32: u32,
    /* CL1 (+0x40..+0x7F) */
    pub local_dm_density_kg_m3: f64,
    pub capture_aperture_radius_m: f64,
    pub ch1_halo_power_w: f64,
    pub ch2_casimir_power_w: f64,
    pub ch3_ergotropy_power_w: f64,
    pub ctrl_bus_rate_bps: f64,
    pub pendry_kms_reactive_w: f64,
    pub breakeven_genus_min: u32,
    pub cl1_secded_ecc_crc32: u32,
    /* CL2 (+0x80..+0xBF) */
    pub drip_elapsed_time_s: f64,
    pub cumulative_dark_energy_j: f64,
    pub genus_ramp_rate_hz: f64,
    pub bousso_congestion_ratio: f64,
    pub adm_exterior_drift_kg: f64,
    pub esw_expansion_beta_c: f64,
    pub bootstrap_milestone_mask: u32,
    pub airbridge_nilpotent_lock: u32,
    pub cl2_drip_faults: u32,
    pub cl2_secded_ecc_crc32: u32,
    /* CL3 (+0xC0..+0xFF) */
    pub pilot_light_genus_ro: u64,
    pub pilot_braid_channels_ro: u64,
    pub blackstart_count: u32,
    pub blackstart_latency_as_q16: u32,
    pub calorimeter_shunt_ratio: f64,
    pub s11_reflection_magnitude: f64,
    pub edge_doorbell_0x0f_word: u64,
    pub domain2_grav_test_an: f64,
    pub pilot_isolation_status: u32,
    pub cl3_secded_ecc_crc32: u32,
}

const _: () = {
    assert!(size_of::<ShbtSwarmMmioV18>() == 1152);
    assert!(size_of::<ShbtColdBootSummaryCl18>() == 64);
    assert!(align_of::<ShbtColdBootSummaryCl18>() == 64);
    assert!(offset_of!(ShbtColdBootSummaryCl18, secded_ecc_crc32) == 0x3C);
    assert!(size_of::<ShbtSwarmMmioV19>() == 1216);
    assert!(align_of::<ShbtSwarmMmioV19>() == 64);
    assert!(offset_of!(ShbtSwarmMmioV19, v18) == 0x0000);
    assert!(offset_of!(ShbtSwarmMmioV19, cl18) == 0x0480);
    assert!(size_of::<ShbtNucleationApertureV19>() == 256);
    assert!(align_of::<ShbtNucleationApertureV19>() == 64);
    assert!(offset_of!(ShbtNucleationApertureV19, cl0_secded_ecc_crc32) == 0x3C);
    assert!(offset_of!(ShbtNucleationApertureV19, cl1_secded_ecc_crc32) == 0x7C);
    assert!(offset_of!(ShbtNucleationApertureV19, cl2_secded_ecc_crc32) == 0xBC);
    assert!(offset_of!(ShbtNucleationApertureV19, cl3_secded_ecc_crc32) == 0xFC);
    assert!(
        SHBT_SWARM_HYPERFRAME_SRAM_BASE
            - (SHBT_NUCLEATION_APERTURE_ADDR + size_of::<ShbtNucleationApertureV19>() as u64)
            == SHBT_V19_SRAM_GUARD_BYTES
    );
};

#[inline]
fn put_u32(buf: &mut [u8; 64], off: usize, v: u32) {
    let b = v.to_le_bytes();
    buf[off] = b[0];
    buf[off + 1] = b[1];
    buf[off + 2] = b[2];
    buf[off + 3] = b[3];
}

#[inline]
fn put_i32(buf: &mut [u8; 64], off: usize, v: i32) {
    put_u32(buf, off, v as u32);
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

impl ShbtColdBootSummaryCl18 {
    pub fn to_bytes(&self) -> [u8; 64] {
        let mut buf = [0u8; 64];
        put_u32(&mut buf, 0x00, self.magic);
        put_u32(&mut buf, 0x04, self.boot_platform_and_flags);
        put_u64(&mut buf, 0x08, self.pilot_light_genus);
        put_u64(&mut buf, 0x10, self.active_pool_genus);
        put_f64(&mut buf, 0x18, self.stage0_pulse_energy_j);
        put_f64(&mut buf, 0x20, self.micro_seed_zpe_power_w);
        put_f64(&mut buf, 0x28, self.throttled_kms_floor_w);
        put_f64(&mut buf, 0x30, self.visible_driver_power_w);
        put_u32(&mut buf, 0x38, self.boot_fault_bits_v19);
        put_u32(&mut buf, 0x3C, self.secded_ecc_crc32);
        buf
    }

    pub fn encode_secded(&mut self) {
        let mut buf = self.to_bytes();
        encode_v18_cl_secded(&mut buf);
        self.secded_ecc_crc32 = get_u32(&buf, 0x3C);
    }

    pub fn validate(&self) -> u32 {
        let mut faults = self.boot_fault_bits_v19;
        let mut buf = self.to_bytes();
        if scrub_v18_cl_secded(&mut buf) == V18SecdedStatus::DoubleDetected {
            faults |= SHBT_V19_FAULT_SECDED_DED;
        }
        if self.magic != SHBT_SWARM_ABI_V19_MAGIC {
            faults |= SHBT_V19_FAULT_SECDED_DED;
        }
        if self.pilot_light_genus < 6 {
            faults |= SHBT_V19_FAULT_PILOT_VIOLATION;
        }
        if self.stage0_pulse_energy_j < 2.021_710e-14 || !self.stage0_pulse_energy_j.is_finite() {
            faults |= SHBT_V19_FAULT_MORSE_UNDERFLOW;
        }
        if self.micro_seed_zpe_power_w <= self.throttled_kms_floor_w
            || !self.micro_seed_zpe_power_w.is_finite()
        {
            faults |= SHBT_V19_FAULT_KMS_DEFICIT;
        }
        if (self.boot_platform_and_flags & SHBT_V19_FLAG_AIRBRIDGE_0W) != 0
            && self.visible_driver_power_w != 0.0
        {
            faults |= SHBT_V19_FAULT_PILOT_VIOLATION;
        }
        faults
    }

    pub fn new_nominal() -> Self {
        let mut cl18 = Self {
            magic: SHBT_SWARM_ABI_V19_MAGIC,
            boot_platform_and_flags: SHBT_BOOT_PLAT_SUB10MK_3DNB
                | SHBT_V19_FLAG_MORSE_SEQ_LOCK
                | SHBT_V19_FLAG_AIRBRIDGE_0W
                | SHBT_V19_FLAG_DRIP_ENERGY_POS
                | SHBT_V19_FLAG_FULL_BUS_87_LOCK
                | SHBT_V19_FLAG_SUPERVOID_PERC
                | SHBT_V19_FLAG_PILOT_RO_HARDENED
                | SHBT_V19_FLAG_BLACKSTART_ARMED
                | SHBT_V19_FLAG_ZERO_MAGAZINE,
            pilot_light_genus: 6,
            active_pool_genus: 783_653_674,
            stage0_pulse_energy_j: 2.021_711e-12,
            micro_seed_zpe_power_w: 4.429_380e-5,
            throttled_kms_floor_w: 7.715_602e-16,
            visible_driver_power_w: 0.0,
            boot_fault_bits_v19: 0,
            secded_ecc_crc32: 0,
        };
        cl18.encode_secded();
        cl18
    }
}

impl ShbtNucleationApertureV19 {
    pub fn cl_to_bytes(&self, cl: usize) -> [u8; 64] {
        let mut buf = [0u8; 64];
        match cl {
            0 => {
                put_u32(&mut buf, 0x00, self.magic);
                put_u32(&mut buf, 0x04, self.abi_version);
                put_u32(&mut buf, 0x08, self.platform_id);
                put_u32(&mut buf, 0x0C, self.morse_step_genus_k);
                put_u32(&mut buf, 0x10, self.cryo_temp_mk_q16);
                put_i32(&mut buf, 0x14, self.thermal_photon_occ_log10_q16);
                put_f64(&mut buf, 0x18, self.stinespring_theta_rad);
                put_f64(&mut buf, 0x20, self.morse_step_energy_j);
                put_f64(&mut buf, 0x28, self.phase_jitter_rms_rad);
                put_f64(&mut buf, 0x30, self.brillouin_phonon_j);
                put_u32(&mut buf, 0x38, self.cl0_stage0_faults);
                put_u32(&mut buf, 0x3C, self.cl0_secded_ecc_crc32);
            }
            1 => {
                put_f64(&mut buf, 0x00, self.local_dm_density_kg_m3);
                put_f64(&mut buf, 0x08, self.capture_aperture_radius_m);
                put_f64(&mut buf, 0x10, self.ch1_halo_power_w);
                put_f64(&mut buf, 0x18, self.ch2_casimir_power_w);
                put_f64(&mut buf, 0x20, self.ch3_ergotropy_power_w);
                put_f64(&mut buf, 0x28, self.ctrl_bus_rate_bps);
                put_f64(&mut buf, 0x30, self.pendry_kms_reactive_w);
                put_u32(&mut buf, 0x38, self.breakeven_genus_min);
                put_u32(&mut buf, 0x3C, self.cl1_secded_ecc_crc32);
            }
            2 => {
                put_f64(&mut buf, 0x00, self.drip_elapsed_time_s);
                put_f64(&mut buf, 0x08, self.cumulative_dark_energy_j);
                put_f64(&mut buf, 0x10, self.genus_ramp_rate_hz);
                put_f64(&mut buf, 0x18, self.bousso_congestion_ratio);
                put_f64(&mut buf, 0x20, self.adm_exterior_drift_kg);
                put_f64(&mut buf, 0x28, self.esw_expansion_beta_c);
                put_u32(&mut buf, 0x30, self.bootstrap_milestone_mask);
                put_u32(&mut buf, 0x34, self.airbridge_nilpotent_lock);
                put_u32(&mut buf, 0x38, self.cl2_drip_faults);
                put_u32(&mut buf, 0x3C, self.cl2_secded_ecc_crc32);
            }
            _ => {
                put_u64(&mut buf, 0x00, self.pilot_light_genus_ro);
                put_u64(&mut buf, 0x08, self.pilot_braid_channels_ro);
                put_u32(&mut buf, 0x10, self.blackstart_count);
                put_u32(&mut buf, 0x14, self.blackstart_latency_as_q16);
                put_f64(&mut buf, 0x18, self.calorimeter_shunt_ratio);
                put_f64(&mut buf, 0x20, self.s11_reflection_magnitude);
                put_u64(&mut buf, 0x28, self.edge_doorbell_0x0f_word);
                put_f64(&mut buf, 0x30, self.domain2_grav_test_an);
                put_u32(&mut buf, 0x38, self.pilot_isolation_status);
                put_u32(&mut buf, 0x3C, self.cl3_secded_ecc_crc32);
            }
        }
        buf
    }

    pub fn encode_all_secded(&mut self) {
        let mut b0 = self.cl_to_bytes(0);
        encode_v18_cl_secded(&mut b0);
        self.cl0_secded_ecc_crc32 = get_u32(&b0, 0x3C);

        let mut b1 = self.cl_to_bytes(1);
        encode_v18_cl_secded(&mut b1);
        self.cl1_secded_ecc_crc32 = get_u32(&b1, 0x3C);

        let mut b2 = self.cl_to_bytes(2);
        encode_v18_cl_secded(&mut b2);
        self.cl2_secded_ecc_crc32 = get_u32(&b2, 0x3C);

        let mut b3 = self.cl_to_bytes(3);
        encode_v18_cl_secded(&mut b3);
        self.cl3_secded_ecc_crc32 = get_u32(&b3, 0x3C);
    }

    pub fn validate(&self) -> u32 {
        let mut faults = self.cl0_stage0_faults | self.cl2_drip_faults;
        let mut cl = 0usize;
        while cl < 4 {
            let mut b = self.cl_to_bytes(cl);
            if scrub_v18_cl_secded(&mut b) == V18SecdedStatus::DoubleDetected {
                faults |= SHBT_V19_FAULT_SECDED_DED;
            }
            cl += 1;
        }
        if self.magic != SHBT_NUCLEATION_APERTURE_MAGIC || self.abi_version != SHBT_SWARM_ABI_V19_MAGIC {
            faults |= SHBT_V19_FAULT_SECDED_DED;
        }
        if self.morse_step_energy_j < 3.369_517e-15 || !self.morse_step_energy_j.is_finite() {
            faults |= SHBT_V19_FAULT_MORSE_UNDERFLOW;
        }
        if self.phase_jitter_rms_rad > 4.2895e-4 || !self.phase_jitter_rms_rad.is_finite() {
            faults |= SHBT_V19_FAULT_PHASE_JITTER;
        }
        if self.brillouin_phonon_j >= 1.0e-25 || !self.brillouin_phonon_j.is_finite() {
            faults |= SHBT_V19_FAULT_BRILLOUIN_EXCESS;
        }
        if self.ch1_halo_power_w <= self.pendry_kms_reactive_w {
            faults |= SHBT_V19_FAULT_KMS_DEFICIT;
        }
        if self.genus_ramp_rate_hz > 5.9460e12 {
            faults |= SHBT_V19_FAULT_DAIFREED_RATE;
        }
        if self.esw_expansion_beta_c <= 0.0 || self.esw_expansion_beta_c > 1.0 {
            faults |= SHBT_V19_FAULT_ESW_SUPERLUMINAL;
        }
        if self.bousso_congestion_ratio >= 1.0 || self.bousso_congestion_ratio < 0.0 {
            faults |= SHBT_V19_FAULT_BOUSSO_CONGEST;
        }
        if self.pilot_light_genus_ro < 6
            || self.pilot_braid_channels_ro != 124 * self.pilot_light_genus_ro
            || self.airbridge_nilpotent_lock != SHBT_AIRBRIDGE_NILPOTENT_TOKEN
            || self.adm_exterior_drift_kg != 0.0
        {
            faults |= SHBT_V19_FAULT_PILOT_VIOLATION;
        }
        faults
    }

    pub fn new_nominal() -> Self {
        let mut ap = Self {
            magic: SHBT_NUCLEATION_APERTURE_MAGIC,
            abi_version: SHBT_SWARM_ABI_V19_MAGIC,
            platform_id: SHBT_BOOT_PLAT_SUB10MK_3DNB,
            morse_step_genus_k: 6,
            cryo_temp_mk_q16: 0x000A_0000, // 10.0 mK
            thermal_photon_occ_log10_q16: -682_978, // log10(3.789e-11) * 65536
            stinespring_theta_rad: core::f64::consts::FRAC_PI_2,
            morse_step_energy_j: 3.369_518e-13,
            phase_jitter_rms_rad: 1.570_796e-4,
            brillouin_phonon_j: 5.229e-29,
            cl0_stage0_faults: 0,
            cl0_secded_ecc_crc32: 0,
            local_dm_density_kg_m3: 7.130_648e-22,
            capture_aperture_radius_m: 1.0e-3,
            ch1_halo_power_w: 4.429_380e-5,
            ch2_casimir_power_w: 0.0,
            ch3_ergotropy_power_w: 0.0,
            ctrl_bus_rate_bps: 74.280_311_798e9,
            pendry_kms_reactive_w: 7.715_602e-16,
            breakeven_genus_min: 6,
            cl1_secded_ecc_crc32: 0,
            drip_elapsed_time_s: 10.1267,
            cumulative_dark_energy_j: 1.378_056_8e21,
            genus_ramp_rate_hz: 5.9460e12,
            bousso_congestion_ratio: 2.977e-62,
            adm_exterior_drift_kg: 0.0,
            esw_expansion_beta_c: 1.0,
            bootstrap_milestone_mask: 0x3F,
            airbridge_nilpotent_lock: SHBT_AIRBRIDGE_NILPOTENT_TOKEN,
            cl2_drip_faults: 0,
            cl2_secded_ecc_crc32: 0,
            pilot_light_genus_ro: 6,
            pilot_braid_channels_ro: 744,
            blackstart_count: 1,
            blackstart_latency_as_q16: 0x0011_028F, // 17.01 as in UQ16.16
            calorimeter_shunt_ratio: 100.0 / 1089.0,
            s11_reflection_magnitude: 1.000_000,
            edge_doorbell_0x0f_word: 0x0F00_0000_0000_0312,
            domain2_grav_test_an: 717.4873,
            pilot_isolation_status: 0x0F,
            cl3_secded_ecc_crc32: 0,
        };
        ap.encode_all_secded();
        ap
    }
}

/// Self-test verifying ABI v19.0 struct sizes, offsets, 65,280 B SRAM guard gap,
/// and 512-bit Castagnoli CRC-32C SECDED across CL18 and CL0..CL3.
pub fn verify_abi_v19_layout_and_ecc() -> bool {
    let cl18 = ShbtColdBootSummaryCl18::new_nominal();
    if cl18.validate() != 0 {
        return false;
    }

    let baseline = cl18.to_bytes();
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
    ded[2] ^= 0x09;
    if scrub_v18_cl_secded(&mut ded) != V18SecdedStatus::DoubleDetected {
        return false;
    }

    let ap = ShbtNucleationApertureV19::new_nominal();
    ap.validate() == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_abi_v19_layout_secded_and_aperture() {
        assert!(verify_abi_v19_layout_and_ecc());
        let mut ap = ShbtNucleationApertureV19::new_nominal();
        ap.pilot_light_genus_ro = 4;
        ap.esw_expansion_beta_c = 1.25;
        ap.encode_all_secded();
        let f = ap.validate();
        assert_ne!(f & SHBT_V19_FAULT_PILOT_VIOLATION, 0);
        assert_ne!(f & SHBT_V19_FAULT_ESW_SUPERLUMINAL, 0);
    }
}
