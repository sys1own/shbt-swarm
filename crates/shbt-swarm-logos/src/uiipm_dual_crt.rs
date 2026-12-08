//! `crates/shbt-swarm-logos/src/uiipm_dual_crt.rs`
//! UIIPM Dual CRT Ring Audit & Canonical Stinespring Folding Angle (Release v8.210 / ABI v15.2).
//!
//! Two distinct 6-lane Chinese-Remainder rings underlie Dark-OS and must never be conflated:
//!
//! * the **squarefree conductor ring** `Z / 362,670 Z` with lanes `{2, 3, 5, 7, 11, 157}`
//!   whose orthogonal idempotents sum to `1,450,681 = 4 * 362,670 + 1`;
//! * the **cyclic primary lift** `Z / 2,901,360 Z` with lanes `{16, 3, 5, 7, 11, 157}`
//!   whose orthogonal idempotents sum to `8,704,081 = 3 * 2,901,360 + 1`.
//!
//! Because `1,450,681 mod 16 = 9`, the conductor sum is **not** `1` on the `16` lane; pairing
//! `{16, 3, 5, 7, 11, 157}` with `1,450,681` is a hard fault (`NG-UIIPM` dual-ring non-conflation).

#![forbid(unsafe_code)]

/// Squarefree conductor `D_cond = 2 * 3 * 5 * 7 * 11 * 157`.
pub const CONDUCTOR_MODULUS: u64 = 362_670;
/// Squarefree conductor lanes.
pub const CONDUCTOR_LANES: [u64; 6] = [2, 3, 5, 7, 11, 157];
/// Orthogonal idempotents of `Z / D_cond Z`.
pub const CONDUCTOR_IDEMPOTENTS: [u64; 6] = [181_335, 241_780, 290_136, 259_050, 131_880, 346_500];
/// Exact idempotent sum on the conductor ring: `4 * D_cond + 1`.
pub const CONDUCTOR_IDEMPOTENT_SUM: u64 = 1_450_681;

/// Cyclic primary-module count `N_prim^dark = 8 * D_cond`.
pub const PRIMARY_MODULUS: u64 = 2_901_360;
/// Cyclic prime-power lanes of the primary lift.
pub const PRIMARY_LANES: [u64; 6] = [16, 3, 5, 7, 11, 157];
/// Orthogonal idempotents of `Z / N_prim^dark Z`.
pub const PRIMARY_IDEMPOTENTS: [u64; 6] = [1_269_345, 967_120, 1_740_816, 2_072_400, 1_582_560, 1_071_840];
/// Exact idempotent sum on the primary ring: `3 * N_prim^dark + 1`.
pub const PRIMARY_IDEMPOTENT_SUM: u64 = 8_704_081;

/// Canonical Stinespring folding angle `vartheta_0 = asin(sqrt(23/33))` in radians
/// (512-bit MPFR value truncated to the f64 nearest neighbour; distinct from low-precision `0.987860`).
pub const STINESPRING_THETA_0_RAD: f64 = 0.987_854_988_141_488_3;
/// Six-digit display form of `vartheta_0` (`0.987855`).
pub const STINESPRING_THETA_0_RAD_DISPLAY: f64 = 0.987_855;
/// Stale rounded value that must never reappear.
pub const STINESPRING_THETA_0_STALE_ROUNDED: f64 = 0.987_860;
/// Visible classicalization weight `eta_A = 10/33` (numerator, denominator).
pub const STINESPRING_ETA_A: (u64, u64) = (10, 33);
/// Dark purification weight `eta_D = 23/33` (numerator, denominator).
pub const STINESPRING_ETA_D: (u64, u64) = (23, 33);
/// Symplectic shunt conductance `S = eta_A^2 = 100/1089` (numerator, denominator).
pub const STINESPRING_SHUNT_S: (u64, u64) = (100, 1_089);

/// Result of auditing a single CRT ring in exact integer arithmetic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrtRingReport {
    pub modulus: u64,
    pub idempotent_sum: u64,
    /// `sum e_i == 1 (mod modulus)`.
    pub sum_is_one: bool,
    /// `e_i * e_j == delta_ij * e_i (mod modulus)` for all lane pairs.
    pub orthogonal: bool,
    /// `e_i == 1 (mod lane_i)` and `e_i == 0 (mod lane_j)` for `i != j`.
    pub lane_projectors: bool,
    /// Product of the lanes equals the modulus.
    pub lanes_multiply_to_modulus: bool,
}

impl CrtRingReport {
    #[inline]
    pub const fn closed(&self) -> bool {
        self.sum_is_one && self.orthogonal && self.lane_projectors && self.lanes_multiply_to_modulus
    }
}

/// Exact audit of one ring (`u128` intermediates, no floating point).
pub const fn audit_ring(lanes: &[u64; 6], idempotents: &[u64; 6], modulus: u64) -> CrtRingReport {
    let m = modulus as u128;
    let mut sum: u64 = 0;
    let mut product: u128 = 1;
    let mut orthogonal = true;
    let mut projectors = true;
    let mut i = 0;
    while i < 6 {
        sum += idempotents[i];
        product *= lanes[i] as u128;
        let mut j = 0;
        while j < 6 {
            let prod = ((idempotents[i] as u128) * (idempotents[j] as u128)) % m;
            let expected = if i == j { (idempotents[i] as u128) % m } else { 0 };
            if prod != expected {
                orthogonal = false;
            }
            let residue = idempotents[i] % lanes[j];
            let want = if i == j { 1 } else { 0 };
            if residue != want {
                projectors = false;
            }
            j += 1;
        }
        i += 1;
    }
    CrtRingReport {
        modulus,
        idempotent_sum: sum,
        sum_is_one: (sum as u128) % m == 1,
        orthogonal,
        lane_projectors: projectors,
        lanes_multiply_to_modulus: product == m,
    }
}

/// Dual-ring audit with explicit non-conflation checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DualCrtRingAudit {
    pub conductor: CrtRingReport,
    pub primary: CrtRingReport,
    /// `1,450,681 mod 2,901,360 != 1`.
    pub conductor_sum_not_one_mod_primary: bool,
    /// `1,450,681 mod 16 != 1`.
    pub conductor_sum_not_one_mod_16: bool,
    /// Pairing `{16, 3, 5, 7, 11, 157}` with the conductor idempotents is rejected.
    pub cross_pairing_rejected: bool,
}

impl DualCrtRingAudit {
    /// Audits both rings and the negative (non-conflation) tests.
    pub const fn verify_both_rings() -> Self {
        let conductor = audit_ring(&CONDUCTOR_LANES, &CONDUCTOR_IDEMPOTENTS, CONDUCTOR_MODULUS);
        let primary = audit_ring(&PRIMARY_LANES, &PRIMARY_IDEMPOTENTS, PRIMARY_MODULUS);
        let cross = audit_ring(&PRIMARY_LANES, &CONDUCTOR_IDEMPOTENTS, PRIMARY_MODULUS);
        Self {
            conductor,
            primary,
            conductor_sum_not_one_mod_primary: CONDUCTOR_IDEMPOTENT_SUM % PRIMARY_MODULUS != 1,
            conductor_sum_not_one_mod_16: CONDUCTOR_IDEMPOTENT_SUM % 16 != 1,
            cross_pairing_rejected: !cross.closed(),
        }
    }

    /// `true` iff both rings are closed, sums are exactly `4 D + 1` and `3 N + 1`, and the
    /// conductor sum is provably distinct from the primary-ring unit.
    pub const fn closed(&self) -> bool {
        self.conductor.closed()
            && self.primary.closed()
            && self.conductor.idempotent_sum == 4 * CONDUCTOR_MODULUS + 1
            && self.primary.idempotent_sum == 3 * PRIMARY_MODULUS + 1
            && self.conductor.idempotent_sum == CONDUCTOR_IDEMPOTENT_SUM
            && self.primary.idempotent_sum == PRIMARY_IDEMPOTENT_SUM
            && self.conductor_sum_not_one_mod_primary
            && self.conductor_sum_not_one_mod_16
            && self.cross_pairing_rejected
            && PRIMARY_MODULUS == 8 * CONDUCTOR_MODULUS
    }
}

/// Exact check that `eta_A + eta_D == 1` and `S == eta_A^2` for the canonical lock `(10/33, 23/33, 100/1089)`.
pub const fn stinespring_weights_exact() -> bool {
    STINESPRING_ETA_A.1 == STINESPRING_ETA_D.1
        && STINESPRING_ETA_A.0 + STINESPRING_ETA_D.0 == STINESPRING_ETA_A.1
        && STINESPRING_SHUNT_S.0 == STINESPRING_ETA_A.0 * STINESPRING_ETA_A.0
        && STINESPRING_SHUNT_S.1 == STINESPRING_ETA_A.1 * STINESPRING_ETA_A.1
}

/// `|vartheta_0 - 0.987855| < 5e-7` display consistency and rejection of the stale `0.987860` value.
#[inline]
pub fn stinespring_theta_0_precision_ok() -> bool {
    let d_disp = STINESPRING_THETA_0_RAD - STINESPRING_THETA_0_RAD_DISPLAY;
    let d_stale = STINESPRING_THETA_0_RAD - STINESPRING_THETA_0_STALE_ROUNDED;
    d_disp.abs() < 5.0e-7 && d_stale.abs() > 4.0e-6
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conductor_ring_is_exact() {
        let r = audit_ring(&CONDUCTOR_LANES, &CONDUCTOR_IDEMPOTENTS, CONDUCTOR_MODULUS);
        assert!(r.closed());
        assert_eq!(r.idempotent_sum, 1_450_681);
        assert_eq!(r.idempotent_sum, 4 * CONDUCTOR_MODULUS + 1);
    }

    #[test]
    fn primary_ring_is_exact() {
        let r = audit_ring(&PRIMARY_LANES, &PRIMARY_IDEMPOTENTS, PRIMARY_MODULUS);
        assert!(r.closed());
        assert_eq!(r.idempotent_sum, 8_704_081);
        assert_eq!(r.idempotent_sum, 3 * PRIMARY_MODULUS + 1);
    }

    #[test]
    fn rings_are_not_conflated() {
        let audit = DualCrtRingAudit::verify_both_rings();
        assert!(audit.closed());
        assert_ne!(CONDUCTOR_IDEMPOTENT_SUM % PRIMARY_MODULUS, 1);
        assert_eq!(CONDUCTOR_IDEMPOTENT_SUM % PRIMARY_MODULUS, 1_450_681);
        assert_eq!(1_450_681u64 % 16, 9);
        assert!(audit.cross_pairing_rejected);
    }

    #[test]
    fn perturbed_idempotent_is_rejected() {
        let mut bad = PRIMARY_IDEMPOTENTS;
        bad[1] += 1;
        assert!(!audit_ring(&PRIMARY_LANES, &bad, PRIMARY_MODULUS).closed());
        let mut bad_c = CONDUCTOR_IDEMPOTENTS;
        bad_c[2] += 1;
        assert!(!audit_ring(&CONDUCTOR_LANES, &bad_c, CONDUCTOR_MODULUS).closed());
    }

    #[test]
    fn galois_projector_uses_the_primary_ring() {
        let p = crate::dark_os_kernel::GaloisCrtNormProjector::new();
        assert_eq!(p.lane_idempotents, PRIMARY_IDEMPOTENTS);
        assert_eq!(p.lane_moduli.map(u64::from), PRIMARY_LANES);
        assert_eq!(crate::dark_os_kernel::CRT_IDEMPOTENTS, CONDUCTOR_IDEMPOTENTS);
        assert_eq!(crate::dark_os_kernel::CRT_MODULI, CONDUCTOR_LANES);
    }

    #[test]
    fn stinespring_angle_is_exact() {
        assert!(stinespring_weights_exact());
        assert!(stinespring_theta_0_precision_ok());
        // cos^2(theta_0) = 10/33 and sin^2(theta_0) = 23/33 to double precision.
        let c = STINESPRING_THETA_0_RAD.cos();
        let s = STINESPRING_THETA_0_RAD.sin();
        assert!((c * c - 10.0 / 33.0).abs() < 1.0e-15);
        assert!((s * s - 23.0 / 33.0).abs() < 1.0e-15);
        assert!((STINESPRING_THETA_0_RAD - (23.0f64 / 33.0).sqrt().asin()).abs() < 1.0e-15);
    }
}
