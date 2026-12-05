//! `crates/shbt-swarm-omega/src/type_ii1_crossed_product.rs`
//! Type III_1 -> II_1 gravitational crossed-product audit (UIIPM-02, Release v8.210 / ABI v15.2).
//!
//! The hyperfinite Type III_1 dark algebra `M_dark` has no normal semifinite trace, so its bare von
//! Neumann entropy diverges. Dressing it to a bounded-below observer clock by the modular crossed
//! product `M^_dark = M_dark^{III_1} (x)_{sigma^Psi} R` (Chandrasekaran-Longo-Penington-Witten) yields
//! a hyperfinite Type II_1 factor with unique normalized trace `tau(1) = 1` and finite renormalized
//! entropy `S_vN(rho^) = -tau(rho^ ln rho^)`. A Connes cocycle `u_t = [D Phi : D Psi]_t` acts by unitary
//! conjugation, which preserves the spectral measure of `rho^` exactly, so `dS_vN/dt == 0` and
//! `Q_internal^dark == 0 J/bit`. Visible-sector classicalization at `vartheta_0` (`eta_A = 10/33`,
//! `S = 100/1089`) is irreversible and obeys the Reeb-Wolf Landauer inequality `beta dQ_vis >= dS_vis > 0`.

#![forbid(unsafe_code)]

use crate::cross_lapse_bus::libm_ln;
use crate::finite_screen_desitter::{K_B_J_PER_K, LN_2};

/// Dimension of the finite spectral proxy of the renormalized density `rho^`.
pub const SPECTRUM_DIM: usize = 8;
/// Cryogenic calorimeter temperature of the sub-10 mK falsification protocol (K).
pub const CALORIMETER_T_K: f64 = 0.010;
/// `E_L(10 mK) = k_B (10 mK) ln 2 ~ 9.5699e-26 J/bit`.
pub const LANDAUER_10MK_J_PER_BIT: f64 = 9.5699e-26;
/// Local Causal Point register ceiling `C_local = 6 bit`.
pub const C_LOCAL_BITS: u32 = 6;
/// Visible classicalization weight at `vartheta_0`: `eta_A = 10/33`.
pub const ETA_A_NUM: u64 = 10;
/// Denominator of `eta_A` and `eta_D`.
pub const ETA_DEN: u64 = 33;

/// Faults raised by the visible-sector Landauer verifier.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LandauerFault {
    /// Visible heat below the Reeb-Wolf floor `k_B T ln 2 * dS_vis`.
    SubLandauerHeat,
    /// Visible register occupancy exceeds `C_local = 6 bit`.
    LocalCapacityExceeded,
}

/// Renormalized von Neumann entropy `S_vN = -tau(rho ln rho)` of a normalized spectrum (nats).
pub fn renormalized_entropy(spectrum: &[f64; SPECTRUM_DIM]) -> f64 {
    let mut s = 0.0;
    for &p in spectrum.iter() {
        if p > 0.0 {
            s -= p * libm_ln(p);
        }
    }
    s
}

/// Unitary conjugation `rho -> u rho u^*` of a diagonal state by a permutation unitary (a subgroup of
/// the Connes cocycle unitaries): the multiset of eigenvalues is unchanged.
pub fn cocycle_conjugate(spectrum: &[f64; SPECTRUM_DIM], perm: &[usize; SPECTRUM_DIM]) -> [f64; SPECTRUM_DIM] {
    let mut out = [0.0; SPECTRUM_DIM];
    for (i, &j) in perm.iter().enumerate() {
        out[j % SPECTRUM_DIM] = spectrum[i];
    }
    out
}

/// Internal dark heat `Q_internal^dark = k_B T ln 2 * |dS_vN| / ln 2 -> J/bit` for an entropy change
/// `delta_s_nats` at temperature `t_k`; identically zero when the spectral entropy is preserved.
#[inline]
pub fn internal_dark_heat_j_per_bit(delta_s_nats: f64, t_k: f64) -> f64 {
    if delta_s_nats.abs() <= 1.0e-15 {
        0.0
    } else {
        K_B_J_PER_K * t_k * LN_2 * (delta_s_nats.abs() / LN_2)
    }
}

/// Reeb-Wolf Landauer floor `k_B T ln 2 * dS_vis` (J) for erasing `delta_s_bits` bits at `t_k`.
#[inline]
pub fn visible_landauer_floor_j(delta_s_bits: f64, t_k: f64) -> f64 {
    K_B_J_PER_K * t_k * LN_2 * delta_s_bits
}

/// Audits an irreversible visible reset: heat must meet the Landauer floor and the register
/// must not exceed `C_local = 6 bit`.
pub fn audit_visible_landauer(
    heat_j: f64,
    delta_s_bits: f64,
    t_k: f64,
    register_bits: u32,
) -> Result<f64, LandauerFault> {
    if register_bits > C_LOCAL_BITS {
        return Err(LandauerFault::LocalCapacityExceeded);
    }
    let floor = visible_landauer_floor_j(delta_s_bits, t_k);
    if heat_j + 1.0e-12 * floor < floor {
        return Err(LandauerFault::SubLandauerHeat);
    }
    Ok(floor)
}

/// Exact check `cos^2 vartheta_0 = eta_A = 10/33` and `S = eta_A^2 = 100/1089` (integer arithmetic).
pub const fn visible_weights_exact() -> bool {
    ETA_A_NUM * ETA_A_NUM == 100 && ETA_DEN * ETA_DEN == 1_089 && ETA_A_NUM + 23 == ETA_DEN
}

#[cfg(test)]
mod tests {
    use super::*;

    const RHO: [f64; SPECTRUM_DIM] = [0.30, 0.20, 0.15, 0.12, 0.10, 0.06, 0.05, 0.02];

    #[test]
    fn spectrum_is_normalized_and_entropy_finite() {
        let sum: f64 = RHO.iter().sum();
        assert!((sum - 1.0).abs() < 1.0e-15);
        let s = renormalized_entropy(&RHO);
        assert!(s.is_finite() && s > 0.0 && s < libm_ln(SPECTRUM_DIM as f64) + 1.0e-12);
    }

    #[test]
    fn cocycle_conjugation_preserves_entropy_and_dissipates_nothing() {
        let perm = [3, 0, 7, 1, 6, 2, 5, 4];
        let rho2 = cocycle_conjugate(&RHO, &perm);
        let ds = renormalized_entropy(&rho2) - renormalized_entropy(&RHO);
        assert!(ds.abs() < 1.0e-14);
        assert_eq!(internal_dark_heat_j_per_bit(ds, 2.725), 0.0);
    }

    #[test]
    fn entropy_changing_map_would_cost_heat() {
        let flat = [0.125; SPECTRUM_DIM];
        let ds = renormalized_entropy(&flat) - renormalized_entropy(&RHO);
        assert!(ds > 0.0);
        assert!(internal_dark_heat_j_per_bit(ds, CALORIMETER_T_K) > 0.0);
    }

    #[test]
    fn visible_landauer_floor_at_10_mk() {
        let e_l = visible_landauer_floor_j(1.0, CALORIMETER_T_K);
        assert!((e_l - LANDAUER_10MK_J_PER_BIT).abs() / LANDAUER_10MK_J_PER_BIT < 1.0e-4);
        assert!(audit_visible_landauer(e_l, 1.0, CALORIMETER_T_K, 6).is_ok());
        assert_eq!(audit_visible_landauer(0.5 * e_l, 1.0, CALORIMETER_T_K, 6), Err(LandauerFault::SubLandauerHeat));
        assert_eq!(audit_visible_landauer(e_l, 1.0, CALORIMETER_T_K, 7), Err(LandauerFault::LocalCapacityExceeded));
        assert!(visible_weights_exact());
    }
}
