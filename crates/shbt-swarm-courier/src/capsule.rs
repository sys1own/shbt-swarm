//! `crates/shbt-swarm-courier/src/capsule.rs`
//! Layered Pure-Dark Universal Capsule (Modality 1 VOA + Modality 2 Stinespring + Modality 3 Dehn/Repeater).

#![forbid(unsafe_code)]

use crate::governor::TAU_KZ_S;

pub const STINESPRING_FRAME_BYTES: usize = 2_112;
pub const STINESPRING_HYPERFRAME_BYTES: usize = 135_168;
pub const PAYLOAD_ECC_BYTES: usize = 1_116;
pub const PAYLOAD_ECC_CEILING_BYTES: usize = 1_472;
pub const REPEATER_BRAIDS_COUNT: usize = 3_968; // 32 banks * 124 braids
pub const REPEATER_VOID_UNFOLD_S: f64 = 61.619 + 0.013_418; // 61.62 s + 13.418 ms

#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CapsuleModality {
    PureDarkVoaMod1 = 1,
    StinespringFoldedMod2 = 2,
    VonNeumannDehnRepeaterMod3 = 3,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct LayeredUniversalCapsule {
    pub in_flight_baryon_mass_kg: f64,
    pub in_flight_steric_volume_m3: f64,
    pub collision_cross_section_m2: f64,
    pub vartheta_dark_rad: f64,
    pub eta_d_logos: f64,
    pub dehn_ingress_latency_s: f64,
    pub virgin_repeater_seed_s: f64,
    pub sk9_unitarity_log10_err: f64,
    pub max_fidelity_err: f64,
    pub egress_entropy_delta: f64,
}

impl Default for LayeredUniversalCapsule {
    fn default() -> Self {
        Self::new_nominal()
    }
}

impl LayeredUniversalCapsule {
    #[inline]
    pub const fn new_nominal() -> Self {
        Self {
            in_flight_baryon_mass_kg: 0.0,
            in_flight_steric_volume_m3: 0.0,
            collision_cross_section_m2: 0.0,
            vartheta_dark_rad: core::f64::consts::FRAC_PI_2,
            eta_d_logos: 1.0,
            dehn_ingress_latency_s: TAU_KZ_S,
            virgin_repeater_seed_s: REPEATER_VOID_UNFOLD_S,
            sk9_unitarity_log10_err: -230.193_7,
            max_fidelity_err: 1.0e-122,
            egress_entropy_delta: 0.0,
        }
    }

    #[inline]
    pub fn verify_zero_drift_invariants(&self) -> bool {
        self.in_flight_baryon_mass_kg == 0.0
            && self.in_flight_steric_volume_m3 == 0.0
            && self.collision_cross_section_m2 == 0.0
            && self.eta_d_logos == 1.0
            && self.egress_entropy_delta == 0.0
            && self.max_fidelity_err <= 1.0e-122
            && PAYLOAD_ECC_BYTES <= PAYLOAD_ECC_CEILING_BYTES
    }
}

/// Soliton wall shaping class separating zero-volume pure-dark couriers from macroscopic baryonic capsules (`THM-ZPE-WARP-14`).
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CapsuleProfileClass {
    /// Bare KdV (`p = 1`, `sech^2(u)`): valid exclusively for `<V_vol> == 0` (`R_cap <= 1.9173e-11 m` at Mode D2).
    BareKdvPureDarkCourier = 1,
    /// Super-KdV flat-core (`p >= 4`, `sech^2(u^p)`): clears macroscopic payloads (`R_cap <= 4.4144 m` at `p = 4`).
    SuperKdvFlatCoreCapsule = 4,
}

impl CapsuleProfileClass {
    #[inline]
    pub const fn super_kdv_order(self) -> u32 {
        self as u32
    }

    #[inline]
    pub fn supports_capsule_radius(self, r_cap_m: f64, vs_c: f64, delta_wall_m: f64) -> bool {
        crate::governor::audit_capsule_tidal_safety(r_cap_m, vs_c, delta_wall_m, self.super_kdv_order()).is_ok()
    }
}
