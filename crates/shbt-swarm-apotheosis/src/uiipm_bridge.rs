//! `crates/shbt-swarm-apotheosis/src/uiipm_bridge.rs`
//! UIIPM Dual CRT Ring Bridge (Release v8.210 / ABI v15.2).
//!
//! Binds the apotheosis `N_prim^dark = 2,901,360` six-lane register (`{16, 3, 5, 7, 11, 157}`,
//! idempotent sum `8,704,081`) to the squarefree conductor ring `D_cond = 362,670`
//! (`{2, 3, 5, 7, 11, 157}`, idempotent sum `1,450,681`) and keeps them strictly separate.

use crate::nested_sim::{CANONICAL_D_COND, CANONICAL_N_PRIM_DARK, CRT_IDEMPOTENTS_NPRIM, CRT_MODULI_6LANE};
use shbt_swarm_logos::uiipm_dual_crt::{
    audit_ring, DualCrtRingAudit, CONDUCTOR_IDEMPOTENTS, CONDUCTOR_IDEMPOTENT_SUM, CONDUCTOR_LANES,
    PRIMARY_IDEMPOTENTS, PRIMARY_IDEMPOTENT_SUM, PRIMARY_LANES,
};

/// Squarefree conductor lanes `{2, 3, 5, 7, 11, 157}` (mod `D_cond`).
pub const CRT_MODULI_CONDUCTOR: [u32; 6] = [2, 3, 5, 7, 11, 157];
/// Conductor-ring orthogonal idempotents (mod `D_cond = 362,670`).
pub const CRT_IDEMPOTENTS_DCOND: [u32; 6] = [181_335, 241_780, 290_136, 259_050, 131_880, 346_500];
/// `sum e_i = 4 * D_cond + 1`.
pub const CRT_IDEMPOTENT_SUM_DCOND: u64 = 1_450_681;
/// `sum e~_i = 3 * N_prim^dark + 1`.
pub const CRT_IDEMPOTENT_SUM_NPRIM: u64 = 8_704_081;

/// Verifies that the apotheosis constants match the logos dual-ring definitions and that both
/// rings close exactly, with the conductor sum provably distinct from the primary-ring unit.
pub fn verify_dual_crt_rings() -> bool {
    let audit = DualCrtRingAudit::verify_both_rings();
    let widen = |a: [u32; 6]| a.map(u64::from);
    let sum_dcond: u64 = CRT_IDEMPOTENTS_DCOND.iter().map(|&e| u64::from(e)).sum();
    let sum_nprim: u64 = CRT_IDEMPOTENTS_NPRIM.iter().map(|&e| u64::from(e)).sum();
    audit.closed()
        && widen(CRT_MODULI_CONDUCTOR) == CONDUCTOR_LANES
        && widen(CRT_IDEMPOTENTS_DCOND) == CONDUCTOR_IDEMPOTENTS
        && widen(CRT_MODULI_6LANE) == PRIMARY_LANES
        && widen(CRT_IDEMPOTENTS_NPRIM) == PRIMARY_IDEMPOTENTS
        && u64::from(CANONICAL_D_COND) == audit.conductor.modulus
        && u64::from(CANONICAL_N_PRIM_DARK) == audit.primary.modulus
        && sum_dcond == CRT_IDEMPOTENT_SUM_DCOND
        && sum_dcond == CONDUCTOR_IDEMPOTENT_SUM
        && sum_nprim == CRT_IDEMPOTENT_SUM_NPRIM
        && sum_nprim == PRIMARY_IDEMPOTENT_SUM
        && sum_dcond % u64::from(CANONICAL_N_PRIM_DARK) != 1
        && !audit_ring(&PRIMARY_LANES, &CONDUCTOR_IDEMPOTENTS, u64::from(CANONICAL_N_PRIM_DARK)).closed()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dual_rings_close_and_stay_separate() {
        assert!(verify_dual_crt_rings());
        assert_eq!(CRT_IDEMPOTENT_SUM_DCOND, 4 * u64::from(CANONICAL_D_COND) + 1);
        assert_eq!(CRT_IDEMPOTENT_SUM_NPRIM, 3 * u64::from(CANONICAL_N_PRIM_DARK) + 1);
        assert_ne!(CRT_IDEMPOTENT_SUM_DCOND % u64::from(CANONICAL_N_PRIM_DARK), 1);
    }
}
