//! `crates/shbt-swarm-omega/src/finite_screen_desitter.rs`
//! Finite-Screen Asymptotic de Sitter Capacity & Genus-Lift Guard (THM-DARK-V8-07 caveat,
//! UIIPM reconciliation, Release v8.210 / ABI v15.2).
//!
//! A single unpinched observer coupled only to the Gibbons-Hawking bath (`beta_defect == beta_GH`)
//! is completely passive (`W_cyclic <= 0`) and freezes as `z -> -1`. A pinched bipartite algebra
//! `A_GH (x) A_defect` extracts work only while `beta_defect > beta_GH`, but a *fixed single screen*
//! holds only `E_GH^screen = N_sat k_B T_GH ln 2` and therefore equilibrates in
//! `tau_depl = E_GH^screen / P` unless fresh capacity is supplied by co-inductive genus expansion
//! `G_infty` (`C_top(t) = 4 g(t) ln phi`) or by Regime II boundary genesis.

#![forbid(unsafe_code)]

use crate::cross_lapse_bus::libm_sqrt;

/// Finite Cardy-Gibbons-Hawking screen capacity `N_sat = 3 pi / (L_P^2 Lambda_holo)` in bits.
pub const N_SAT_BITS: f64 = 3.311997720142366e122;
/// Single-screen Gibbons-Hawking temperature derived from `N_sat` (K).
pub const T_GH_SCREEN_K: f64 = 2.1961e-30;
/// Benchmark Gibbons-Hawking temperature at `H_infty = 1.814e-18 s^-1` (K).
pub const T_GH_BENCHMARK_H_INFTY_K: f64 = 2.2052e-30;
/// Benchmark asymptotic Hubble rate (s^-1).
pub const H_INFTY_BENCHMARK_S_INV: f64 = 1.814e-18;
/// Boltzmann constant (J/K).
pub const K_B_J_PER_K: f64 = 1.380649e-23;
/// Reduced Planck constant (J s).
pub const HBAR_J_S: f64 = 1.054571817e-34;
/// Speed of light (m/s).
pub const C_M_PER_S: f64 = 299_792_458.0;
/// Newton constant (m^3 kg^-1 s^-2).
pub const G_NEWTON_SI: f64 = 6.67430e-11;
/// `ln 2`.
pub const LN_2: f64 = core::f64::consts::LN_2;
/// `ln phi` for the golden ratio.
pub const LN_PHI: f64 = 0.481_211_825_059_603_4;
/// Regime III benchmark extraction power `34.726 YW` in watts.
pub const P_EXTRACT_BENCHMARK_W: f64 = 34.726e24;
/// Julian year in seconds.
pub const SECONDS_PER_JULIAN_YEAR: f64 = 3.15576e7;
/// Documented finite-screen energy `E_GH^screen ~ 6.9607e69 J`.
pub const E_GH_SCREEN_REFERENCE_J: f64 = 6.9607e69;
/// Documented depletion timescale `tau_depl ~ 6.3518e36 yr` at 34.726 YW.
pub const TAU_DEPL_REFERENCE_YR: f64 = 6.3518e36;

/// Faults raised by the finite-screen guard.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FiniteScreenFault {
    /// Positive cyclic work was claimed from a single-bath horizon (`beta_defect == beta_GH`).
    SingleBathPositiveWork,
    /// Extraction power is non-finite or negative.
    InvalidPower,
}

/// Verdict for an extraction request against the finite single screen.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum FiniteScreenVerdict {
    /// `P <= 0`: nothing is drawn, the screen is stable (passive freeze).
    PassiveFreeze,
    /// `P > 0` on a fixed screen: depletes after `tau_depl_yr` years.
    FiniteDepletion { tau_depl_yr: f64 },
    /// Capacity is replenished by co-inductive genus expansion (`g_dot > 0`).
    SustainedByGenusLift,
    /// Capacity is replenished by Regime II boundary genesis.
    SustainedByRegimeIiGenesis,
}

/// Finite-screen Gibbons-Hawking thermal budget.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FiniteScreenDeSitterAudit {
    pub n_sat_bits: f64,
    pub t_gh_k: f64,
}

impl Default for FiniteScreenDeSitterAudit {
    fn default() -> Self {
        Self::canonical()
    }
}

impl FiniteScreenDeSitterAudit {
    /// Canonical single-screen audit (`N_sat`, `T_GH = 2.1961e-30 K`).
    pub const fn canonical() -> Self {
        Self { n_sat_bits: N_SAT_BITS, t_gh_k: T_GH_SCREEN_K }
    }

    /// Derives `T_GH = hbar H / (2 pi k_B)` from `N_sat` via `H = c sqrt(pi / (L_P^2 N_sat))`.
    pub fn derive_t_gh_from_n_sat(n_sat_bits: f64) -> f64 {
        let l_p2 = HBAR_J_S * G_NEWTON_SI / (C_M_PER_S * C_M_PER_S * C_M_PER_S);
        let h_inf = C_M_PER_S * libm_sqrt(core::f64::consts::PI / (l_p2 * n_sat_bits));
        HBAR_J_S * h_inf / (2.0 * core::f64::consts::PI * K_B_J_PER_K)
    }

    /// Gibbons-Hawking temperature `hbar H / (2 pi k_B)` at an arbitrary `H_infty`.
    pub fn t_gh_at_hubble(h_s_inv: f64) -> f64 {
        HBAR_J_S * h_s_inv / (2.0 * core::f64::consts::PI * K_B_J_PER_K)
    }

    /// `E_GH^screen = N_sat k_B T_GH ln 2` in joules.
    #[inline]
    pub fn screen_energy_j(&self) -> f64 {
        self.n_sat_bits * K_B_J_PER_K * self.t_gh_k * LN_2
    }

    /// `tau_depl = E_GH^screen / P` in years for a fixed single screen.
    #[inline]
    pub fn depletion_time_yr(&self, power_w: f64) -> f64 {
        self.screen_energy_j() / power_w / SECONDS_PER_JULIAN_YEAR
    }

    /// Topological capacity `C_top(g) = 4 g ln phi` of a genus-`g` co-inductive lift (nats).
    #[inline]
    pub fn c_top_nats(genus: f64) -> f64 {
        4.0 * genus * LN_PHI
    }

    /// Audits an extraction request.
    ///
    /// * `beta_defect == beta_gh` (single bath) with `power_w > 0` is rejected.
    /// * `power_w > 0` on a fixed screen yields a finite `tau_depl` unless `genus_rate_dot > 0`
    ///   or `regime_ii_genesis` supplies fresh capacity.
    pub fn audit_extraction(
        &self,
        beta_defect: f64,
        beta_gh: f64,
        power_w: f64,
        genus_rate_dot: f64,
        regime_ii_genesis: bool,
    ) -> Result<FiniteScreenVerdict, FiniteScreenFault> {
        if !power_w.is_finite() {
            return Err(FiniteScreenFault::InvalidPower);
        }
        let single_bath = (beta_defect - beta_gh).abs() <= 1.0e-12 * beta_gh.abs();
        if power_w <= 0.0 {
            return Ok(FiniteScreenVerdict::PassiveFreeze);
        }
        if single_bath || beta_defect < beta_gh {
            return Err(FiniteScreenFault::SingleBathPositiveWork);
        }
        if genus_rate_dot > 0.0 {
            return Ok(FiniteScreenVerdict::SustainedByGenusLift);
        }
        if regime_ii_genesis {
            return Ok(FiniteScreenVerdict::SustainedByRegimeIiGenesis);
        }
        Ok(FiniteScreenVerdict::FiniteDepletion { tau_depl_yr: self.depletion_time_yr(power_w) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rel(a: f64, b: f64) -> f64 {
        ((a - b) / b).abs()
    }

    #[test]
    fn t_gh_matches_n_sat_derivation_and_benchmark() {
        let derived = FiniteScreenDeSitterAudit::derive_t_gh_from_n_sat(N_SAT_BITS);
        assert!(rel(derived, T_GH_SCREEN_K) < 1.0e-4, "derived {derived}");
        let bench = FiniteScreenDeSitterAudit::t_gh_at_hubble(H_INFTY_BENCHMARK_S_INV);
        assert!(rel(bench, T_GH_BENCHMARK_H_INFTY_K) < 1.0e-4, "bench {bench}");
        const { assert!(T_GH_BENCHMARK_H_INFTY_K > T_GH_SCREEN_K) };
    }

    #[test]
    fn screen_energy_and_depletion_time_match_reference() {
        let a = FiniteScreenDeSitterAudit::canonical();
        assert!(rel(a.screen_energy_j(), E_GH_SCREEN_REFERENCE_J) < 1.0e-4);
        assert!(rel(a.depletion_time_yr(P_EXTRACT_BENCHMARK_W), TAU_DEPL_REFERENCE_YR) < 1.0e-4);
    }

    #[test]
    fn single_bath_positive_work_is_rejected() {
        let a = FiniteScreenDeSitterAudit::canonical();
        assert_eq!(
            a.audit_extraction(1.0, 1.0, 1.0e24, 0.0, false),
            Err(FiniteScreenFault::SingleBathPositiveWork)
        );
        assert_eq!(a.audit_extraction(1.0, 1.0, 0.0, 0.0, false), Ok(FiniteScreenVerdict::PassiveFreeze));
    }

    #[test]
    fn two_bath_extraction_depletes_unless_genus_lift_or_genesis() {
        let a = FiniteScreenDeSitterAudit::canonical();
        match a.audit_extraction(2.0, 1.0, P_EXTRACT_BENCHMARK_W, 0.0, false) {
            Ok(FiniteScreenVerdict::FiniteDepletion { tau_depl_yr }) => {
                assert!(rel(tau_depl_yr, TAU_DEPL_REFERENCE_YR) < 1.0e-4);
            }
            other => panic!("unexpected verdict {other:?}"),
        }
        assert_eq!(
            a.audit_extraction(2.0, 1.0, P_EXTRACT_BENCHMARK_W, 1.0, false),
            Ok(FiniteScreenVerdict::SustainedByGenusLift)
        );
        assert_eq!(
            a.audit_extraction(2.0, 1.0, P_EXTRACT_BENCHMARK_W, 0.0, true),
            Ok(FiniteScreenVerdict::SustainedByRegimeIiGenesis)
        );
    }

    #[test]
    fn c_top_scales_linearly_in_genus() {
        let g = 38_688.0;
        assert!(rel(FiniteScreenDeSitterAudit::c_top_nats(2.0 * g), 2.0 * FiniteScreenDeSitterAudit::c_top_nats(g)) < 1.0e-15);
        assert!(rel(LN_PHI, 0.481_211_825_059_603_45) < 1.0e-15);
    }
}
