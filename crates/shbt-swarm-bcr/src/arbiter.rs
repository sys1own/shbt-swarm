//! Unified 8-Domain + `Dark-Sense` Co-Inductive Multi-Domain Genus Arbiter (ABI v20.0)
//!
//! Enforces:
//! - Complete 9x9 (36 unordered pairs) pairwise commutation / coexistence matrix (`0`, `C`, `FB`, `M*`).
//! - Additive Sugawara framing closure: sum_{d=1..8} Delta_fr,d + Delta_fr,sense == 0.
//! - Unified 8-Domain + `Dark-Sense` constellation genus pool & stacked CRT bank allocation:
//!   - Canonical Branch B2: g^(1) = 783,692,521 (D1..5=783,692,481 + D6=16 + D7=12 + D8=6 + DS=6)
//!     across 2,297,906 cones -> 1,800,851,746,161,026 handles / 620,692,278 stacked CRT banks.
//!   - Dark-Only Branch B1: g^(1) = 738,771,652 -> 1,697,627,811,760,712 handles / 585,114,503 banks.
//! - Non-overlapping 20-bit power-of-2 fault rollup + 1-tick (17.010000 as) nilpotent GoI abort (0x4000).

pub const UNI_N_PRIM_DARK: u64 = 2_901_360;
pub const UNI_N_CONES_SQ: u64 = 2_297_906;
pub const UNI_PER_CONE_D1_TO_D5_B2: u64 = 783_692_481;
pub const UNI_PER_CONE_D1_TO_D5_B1: u64 = 738_771_612;
pub const UNI_PER_CONE_D6: u64 = 16;
pub const UNI_PER_CONE_D7: u64 = 12;
pub const UNI_PER_CONE_D8: u64 = 6;
pub const UNI_PER_CONE_DARK_SENSE: u64 = 6;
pub const UNI_PER_CONE_TOTAL_B2: u64 =
    UNI_PER_CONE_D1_TO_D5_B2 + UNI_PER_CONE_D6 + UNI_PER_CONE_D7 + UNI_PER_CONE_D8 + UNI_PER_CONE_DARK_SENSE;
pub const UNI_PER_CONE_TOTAL_B1: u64 =
    UNI_PER_CONE_D1_TO_D5_B1 + UNI_PER_CONE_D6 + UNI_PER_CONE_D7 + UNI_PER_CONE_D8 + UNI_PER_CONE_DARK_SENSE;

pub const FAULT_FRAMING_OVERLOAD: u32 = 0x0000_0800;
pub const FAULT_GOI_NILPOTENT_ABORT: u32 = 0x0000_4000;
pub const FAULT_UNI_GENUS_POOL_EXHAUST: u32 = 0x0400_0000;
pub const FAULT_UNI_COMMUTATOR_MUTEX: u32 = 0x0800_0000;

/// Pairwise operator coexistence class across the 9x9 matrix (Domains 1..8 + Dark-Sense).
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum PairwiseRelation {
    /// `0`: Strictly commuting (disjoint Cartan/symplectic sub-sectors).
    Commuting = 0,
    /// `C`: Cooperative (ordered BCH / additive stress-energy composition).
    Cooperative = 1,
    /// `FB`: Closed-loop feedback coupling (`Dark-Sense` -> Gundlach CCZ4 / Domains 1..8).
    Feedback = 2,
    /// `M*`: Mutually exclusive on overlapping spatial support (arbiter mutex -> 0x08000000).
    MutexOverlap = 3,
}

/// Canonical 9x9 symmetric coexistence matrix for [D1, D2, D3, D4, D5, D6, D7, D8, Dark-Sense]:
/// Exactly 10 `0` (D5 vs D1,D2,D3,D4,D6,D7,DS + (D1,D2), (D1,D7), (D2,D7)),
/// 14 `C` (BCH/framing-coupled incl. (D1,D3) & (D6,D8)), 7 `FB` (DS vs D1,D2,D3,D4,D6,D7,D8),
/// and 5 `M*` ((D1,D8), (D2,D8), (D3,D8), (D4,D8), (D7,D8)). Total = 36 unordered pairs.
pub const PAIRWISE_COEXISTENCE_9X9: [[PairwiseRelation; 9]; 9] = {
    use PairwiseRelation::{Commuting as Z, Cooperative as C, Feedback as F, MutexOverlap as M};
    [
        // D1  D2  D3  D4  D5  D6  D7  D8  DS
        [  Z,  Z,  C,  C,  Z,  C,  Z,  M,  F ], // D1 MatterFold
        [  Z,  Z,  C,  C,  Z,  C,  Z,  M,  F ], // D2 GhostGravity
        [  C,  C,  Z,  C,  Z,  C,  C,  M,  F ], // D3 WarpSoliton
        [  C,  C,  C,  Z,  Z,  C,  C,  M,  F ], // D4 CrossLapseLens
        [  Z,  Z,  Z,  Z,  Z,  Z,  Z,  C,  Z ], // D5 QuineImprint
        [  C,  C,  C,  C,  Z,  Z,  C,  C,  F ], // D6 SpatialMetric (cooperates w/ D8C pre-Buchdahl)
        [  Z,  Z,  C,  C,  Z,  C,  Z,  M,  F ], // D7 Gravitomagnetic
        [  M,  M,  M,  M,  C,  C,  M,  Z,  F ], // D8 TopoSurgery (5 M* mutex pairs w/ D1,D2,D3,D4,D7)
        [  F,  F,  F,  F,  Z,  F,  F,  F,  Z ], // Dark-Sense (7 FB pairs; commutes w/ D5)
    ]
};

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct Unified8DomainRequest {
    /// Active bitmask: bits 0..7 = D1..D8, bit 8 = Dark-Sense.
    pub active_mask: u32,
    /// True if active operators share overlapping spatial support (triggers M* mutex audit).
    pub overlapping_spatial_support: bool,
    /// Per-cone genus allocations for [D1..D5, D6, D7, D8, Dark-Sense].
    pub per_cone_genus: [u64; 5],
    /// Number of active constellation cones (1 for single ship, 2,297,906 for planetary shell).
    pub cone_count: u64,
    /// Dynamic Bousso-bounded genus pool ceiling.
    pub constellation_genus_cap: u64,
    /// Per-domain framing residuals [D1..D8, Dark-Sense] (must sum to 0.0).
    pub framing_residuals_nats: [f64; 9],
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct Unified8DomainVerdict {
    pub per_cone_total_genus: u64,
    pub constellation_genus_used: u64,
    pub crt_banks_allocated: u64,
    pub framing_sum_nats: f64,
    pub mutex_pairs_detected: u32,
    pub fault_mask: u32,
}

pub struct CoInductiveMultiDomainArbiterV20;

impl CoInductiveMultiDomainArbiterV20 {
    pub const fn stacked_crt_banks(total_genus: u64) -> u64 {
        total_genus.div_ceil(UNI_N_PRIM_DARK)
    }

    /// Audit all 36 unordered pairs in `PAIRWISE_COEXISTENCE_9X9`, additive framing closure,
    /// and Bousso-bounded constellation genus / stacked CRT bank allocation.
    pub fn arbitrate(req: &Unified8DomainRequest) -> Unified8DomainVerdict {
        let mut faults = 0u32;
        let mut mutex_pairs = 0u32;

        if req.overlapping_spatial_support {
            let mut i = 0usize;
            while i < 9 {
                if (req.active_mask & (1u32 << i)) != 0 {
                    let mut j = i + 1;
                    while j < 9 {
                        if (req.active_mask & (1u32 << j)) != 0
                            && PAIRWISE_COEXISTENCE_9X9[i][j] == PairwiseRelation::MutexOverlap
                        {
                            mutex_pairs += 1;
                            faults |= FAULT_UNI_COMMUTATOR_MUTEX | FAULT_GOI_NILPOTENT_ABORT;
                        }
                        j += 1;
                    }
                }
                i += 1;
            }
        }

        let per_cone_total = req.per_cone_genus[0]
            .saturating_add(req.per_cone_genus[1])
            .saturating_add(req.per_cone_genus[2])
            .saturating_add(req.per_cone_genus[3])
            .saturating_add(req.per_cone_genus[4]);
        let constellation_used = per_cone_total.saturating_mul(req.cone_count);
        let crt_banks = Self::stacked_crt_banks(constellation_used);

        if constellation_used > req.constellation_genus_cap {
            faults |= FAULT_UNI_GENUS_POOL_EXHAUST | FAULT_GOI_NILPOTENT_ABORT;
        }

        let mut framing_sum = 0.0f64;
        let mut k = 0usize;
        while k < 9 {
            framing_sum += req.framing_residuals_nats[k];
            k += 1;
        }
        if framing_sum.abs() > 1.0e-12 {
            faults |= FAULT_FRAMING_OVERLOAD | FAULT_GOI_NILPOTENT_ABORT;
        }

        Unified8DomainVerdict {
            per_cone_total_genus: per_cone_total,
            constellation_genus_used: constellation_used,
            crt_banks_allocated: crt_banks,
            framing_sum_nats: framing_sum,
            mutex_pairs_detected: mutex_pairs,
            fault_mask: faults,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unified_8domain_arbiter_constellation_and_mutex() {
        assert_eq!(UNI_PER_CONE_TOTAL_B2, 783_692_521);
        assert_eq!(UNI_PER_CONE_TOTAL_B1, 738_771_652);

        let req_b2 = Unified8DomainRequest {
            active_mask: 0x0000_01FF,
            overlapping_spatial_support: false,
            per_cone_genus: [
                UNI_PER_CONE_D1_TO_D5_B2,
                UNI_PER_CONE_D6,
                UNI_PER_CONE_D7,
                UNI_PER_CONE_D8,
                UNI_PER_CONE_DARK_SENSE,
            ],
            cone_count: UNI_N_CONES_SQ,
            constellation_genus_cap: 2_000_000_000_000_000,
            framing_residuals_nats: [0.0; 9],
        };
        let v = CoInductiveMultiDomainArbiterV20::arbitrate(&req_b2);
        assert_eq!(v.fault_mask, 0);
        assert_eq!(v.constellation_genus_used, 1_800_851_746_161_026);
        assert_eq!(v.crt_banks_allocated, 620_692_278);

        // Verify symmetry and exact 10 0 + 14 C + 7 FB + 5 M* = 36 unordered pairs
        let (mut n0, mut nc, mut nfb, mut nm) = (0u32, 0u32, 0u32, 0u32);
        for i in 0..9 {
            for j in (i + 1)..9 {
                assert_eq!(PAIRWISE_COEXISTENCE_9X9[i][j], PAIRWISE_COEXISTENCE_9X9[j][i]);
                match PAIRWISE_COEXISTENCE_9X9[i][j] {
                    PairwiseRelation::Commuting => n0 += 1,
                    PairwiseRelation::Cooperative => nc += 1,
                    PairwiseRelation::Feedback => nfb += 1,
                    PairwiseRelation::MutexOverlap => nm += 1,
                }
            }
        }
        assert_eq!((n0, nc, nfb, nm), (10, 14, 7, 5));

        // Overlapping D3 (bit 2) + D8 (bit 7) must trip M* mutex 0x08000000 + 0x4000
        let mut req_mutex = req_b2;
        req_mutex.active_mask = (1 << 2) | (1 << 7);
        req_mutex.overlapping_spatial_support = true;
        let vm = CoInductiveMultiDomainArbiterV20::arbitrate(&req_mutex);
        assert_ne!(vm.fault_mask & FAULT_UNI_COMMUTATOR_MUTEX, 0);
        assert_ne!(vm.fault_mask & FAULT_GOI_NILPOTENT_ABORT, 0);
    }
}
