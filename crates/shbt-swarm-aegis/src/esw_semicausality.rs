//! `crates/shbt-swarm-aegis/src/esw_semicausality.rs`
//! Eggeling-Schlingemann-Werner (ESW) three-class cobordism causality classification
//! (UIIPM reconciliation of THM-DARK-V8-01 and THM-NEST-08, Release v8.210 / ABI v15.2).
//!
//! By the ESW theorem a bipartite CPTP map `Lambda_AB` is `B -/-> A` semicausal iff it is
//! semilocalizable, `Lambda_AB = (id_A (x) G_{CB->B}) o (F_{A->AC} (x) id_B)`. This partitions
//! boundary conduits into three mutually exclusive classes:
//!
//! 1. [`CobordismCausalityClass::BidirectionallyDisconnected`] - `||S_{k->k+1}|| = ||S_{k+1->k}|| = 0`
//!    (Regime II inter-tier independence; the child's Dark-ZPE is strictly intra-tier).
//! 2. [`CobordismCausalityClass::SemicausalForwardOnly`] - `||S_{B->A}|| = 0`, `N_+^2 = 0`,
//!    `[O_dark, O_ext] = 0`, `Delta M_ADM^total = 0` (intra-tier Dark-ZPE Stinespring fiber, THM-DARK-V8-01).
//! 3. [`CobordismCausalityClass::BidirectionallyCoupled`] - `||S_{A<->B}|| > 0` (Regime I open throat,
//!    taxed by `C_dot_if >= I_dot / tau_KZ`).

/// Numerical tolerance below which an operator norm / residual counts as exactly zero.
pub const ESW_ZERO_TOL: f64 = 1.0e-12;

/// The three mutually exclusive ESW causality classes of a boundary conduit.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CobordismCausalityClass {
    /// `||S_{k->k+1}|| == 0 && ||S_{k+1->k}|| == 0` (Regime II inter-tier independence).
    BidirectionallyDisconnected,
    /// `||S_{B->A}|| == 0`, `N_+^2 == 0`, forward-only intra-tier fiber with `Delta M_ADM == 0`.
    SemicausalForwardOnly,
    /// `||S_{A<->B}|| > 0` (Regime I open throat).
    BidirectionallyCoupled,
}

/// Where a conduit lives relative to the tier tower.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ConduitScope {
    /// Enclave `B` inside the same universe tier as exterior `A` (pinched `\partial M_iso`).
    IntraTier,
    /// Parent `U_k` to a pinched Regime II child `U_{k+1}`.
    InterTierRegimeII,
    /// Parent `U_k` to a funded Regime I coupled sandbox `U_{k+1}`.
    InterTierRegimeI,
}

/// Rejection faults of the ESW causality verifier.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EswFault {
    /// A Dark-ZPE siphon was attached between a parent and its Regime II child.
    CrossTierDarkZpeSiphon,
    /// Reverse `B -> A` signaling (`||S_{B->A}|| > 0` or `I_dot_{B->A} > 0`) on an intra-tier fiber.
    ReverseSignaling,
    /// The nilpotent Dehn airlock is not nilpotent (`N_+^2 != 0`).
    NilpotencyViolation,
    /// Cauchy microcausality `[O_dark, O_ext] = 0` is violated.
    MicrocausalityViolation,
    /// Global covariant ADM mass is not conserved (`Delta M_ADM^total != 0`).
    AdmImbalance,
    /// The claimed class disagrees with the class implied by the measured scattering norms.
    ClassMismatch,
}

/// Measured properties of a boundary conduit.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CobordismConduit {
    pub scope: ConduitScope,
    /// `||S_{A->B}||_op` (forward / parent-to-child direction).
    pub forward_norm_op: f64,
    /// `||S_{B->A}||_op` (reverse / child-to-parent direction).
    pub reverse_norm_op: f64,
    /// Reverse mutual-information rate `I_dot_{B->A}` in bits per KZ tick.
    pub reverse_mi_rate: f64,
    /// Frobenius norm of the Dehn airlock square `\hat N_+^2`.
    pub nilpotent_square_norm: f64,
    /// Cauchy-slice commutator norm `||[O_dark, O_ext]||`.
    pub microcausality_commutator_norm: f64,
    /// Global covariant ADM mass residual `Delta M_ADM^total` in kg.
    pub adm_mass_residual_kg: f64,
    /// Power drawn forward across the conduit (W).
    pub forward_power_w: f64,
    /// `true` if the conduit is wired as a Dark-ZPE siphon (energy import).
    pub dark_zpe_siphon: bool,
}

impl CobordismConduit {
    /// Regime II inter-tier pair: both scattering directions vanish and nothing is siphoned.
    pub const fn regime_ii_disconnected() -> Self {
        Self {
            scope: ConduitScope::InterTierRegimeII,
            forward_norm_op: 0.0,
            reverse_norm_op: 0.0,
            reverse_mi_rate: 0.0,
            nilpotent_square_norm: 0.0,
            microcausality_commutator_norm: 0.0,
            adm_mass_residual_kg: 0.0,
            forward_power_w: 0.0,
            dark_zpe_siphon: false,
        }
    }

    /// Intra-tier Dark-ZPE Stinespring fiber with nilpotent Dehn airlock (THM-DARK-V8-01).
    pub const fn intra_tier_dark_zpe_fiber(forward_power_w: f64) -> Self {
        Self {
            scope: ConduitScope::IntraTier,
            forward_norm_op: 1.0,
            reverse_norm_op: 0.0,
            reverse_mi_rate: 0.0,
            nilpotent_square_norm: 0.0,
            microcausality_commutator_norm: 0.0,
            adm_mass_residual_kg: 0.0,
            forward_power_w,
            dark_zpe_siphon: true,
        }
    }

    /// Class implied by the measured scattering norms.
    #[inline]
    pub fn implied_class(&self) -> CobordismCausalityClass {
        let fwd = self.forward_norm_op.abs() > ESW_ZERO_TOL;
        let rev = self.reverse_norm_op.abs() > ESW_ZERO_TOL || self.reverse_mi_rate.abs() > ESW_ZERO_TOL;
        match (fwd, rev) {
            (false, false) => CobordismCausalityClass::BidirectionallyDisconnected,
            (_, true) => CobordismCausalityClass::BidirectionallyCoupled,
            (true, false) => CobordismCausalityClass::SemicausalForwardOnly,
        }
    }
}

/// Verifies a conduit against its claimed ESW class and returns the verified class.
///
/// Rejects (a) any Dark-ZPE siphon, or any forward power, between a parent `U_k` and a Regime II
/// child `U_{k+1}`; and (b) any reverse `B -> A` signaling, broken nilpotency, broken Cauchy
/// microcausality or ADM imbalance on an intra-tier fiber.
pub fn verify_esw_causality_class(
    conduit: &CobordismConduit,
    claimed: CobordismCausalityClass,
) -> Result<CobordismCausalityClass, EswFault> {
    let implied = conduit.implied_class();
    match conduit.scope {
        ConduitScope::InterTierRegimeII => {
            if conduit.dark_zpe_siphon || conduit.forward_power_w.abs() > ESW_ZERO_TOL {
                return Err(EswFault::CrossTierDarkZpeSiphon);
            }
            if implied != CobordismCausalityClass::BidirectionallyDisconnected {
                return Err(if conduit.reverse_norm_op.abs() > ESW_ZERO_TOL || conduit.reverse_mi_rate.abs() > ESW_ZERO_TOL {
                    EswFault::ReverseSignaling
                } else {
                    EswFault::CrossTierDarkZpeSiphon
                });
            }
        }
        ConduitScope::IntraTier => {
            if conduit.reverse_norm_op.abs() > ESW_ZERO_TOL || conduit.reverse_mi_rate.abs() > ESW_ZERO_TOL {
                return Err(EswFault::ReverseSignaling);
            }
            if conduit.nilpotent_square_norm.abs() > ESW_ZERO_TOL {
                return Err(EswFault::NilpotencyViolation);
            }
            if conduit.microcausality_commutator_norm.abs() > ESW_ZERO_TOL {
                return Err(EswFault::MicrocausalityViolation);
            }
            if conduit.adm_mass_residual_kg.abs() > ESW_ZERO_TOL {
                return Err(EswFault::AdmImbalance);
            }
        }
        ConduitScope::InterTierRegimeI => {}
    }
    if implied != claimed {
        return Err(EswFault::ClassMismatch);
    }
    Ok(implied)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regime_ii_inter_tier_is_bidirectionally_disconnected() {
        let c = CobordismConduit::regime_ii_disconnected();
        assert_eq!(
            verify_esw_causality_class(&c, CobordismCausalityClass::BidirectionallyDisconnected),
            Ok(CobordismCausalityClass::BidirectionallyDisconnected)
        );
    }

    #[test]
    fn intra_tier_fiber_is_semicausal_forward_only() {
        let c = CobordismConduit::intra_tier_dark_zpe_fiber(34.726e24);
        assert_eq!(
            verify_esw_causality_class(&c, CobordismCausalityClass::SemicausalForwardOnly),
            Ok(CobordismCausalityClass::SemicausalForwardOnly)
        );
    }

    #[test]
    fn cross_tier_siphon_into_regime_ii_child_is_rejected() {
        let mut c = CobordismConduit::regime_ii_disconnected();
        c.dark_zpe_siphon = true;
        assert_eq!(
            verify_esw_causality_class(&c, CobordismCausalityClass::BidirectionallyDisconnected),
            Err(EswFault::CrossTierDarkZpeSiphon)
        );
        let mut p = CobordismConduit::regime_ii_disconnected();
        p.forward_power_w = 1.0;
        assert_eq!(
            verify_esw_causality_class(&p, CobordismCausalityClass::BidirectionallyDisconnected),
            Err(EswFault::CrossTierDarkZpeSiphon)
        );
        let mut f = CobordismConduit::regime_ii_disconnected();
        f.forward_norm_op = 0.5;
        assert_eq!(
            verify_esw_causality_class(&f, CobordismCausalityClass::SemicausalForwardOnly),
            Err(EswFault::CrossTierDarkZpeSiphon)
        );
    }

    #[test]
    fn reverse_signaling_on_intra_tier_fiber_is_rejected() {
        let mut c = CobordismConduit::intra_tier_dark_zpe_fiber(1.0e24);
        c.reverse_norm_op = 1.0e-3;
        assert_eq!(
            verify_esw_causality_class(&c, CobordismCausalityClass::SemicausalForwardOnly),
            Err(EswFault::ReverseSignaling)
        );
        let mut oracle = CobordismConduit::intra_tier_dark_zpe_fiber(1.0e24);
        oracle.reverse_mi_rate = 1.0;
        assert_eq!(
            verify_esw_causality_class(&oracle, CobordismCausalityClass::SemicausalForwardOnly),
            Err(EswFault::ReverseSignaling)
        );
    }

    #[test]
    fn airlock_and_adm_guards_fire() {
        let mut n = CobordismConduit::intra_tier_dark_zpe_fiber(1.0e24);
        n.nilpotent_square_norm = 1.0;
        assert_eq!(verify_esw_causality_class(&n, CobordismCausalityClass::SemicausalForwardOnly), Err(EswFault::NilpotencyViolation));
        let mut m = CobordismConduit::intra_tier_dark_zpe_fiber(1.0e24);
        m.microcausality_commutator_norm = 1.0;
        assert_eq!(verify_esw_causality_class(&m, CobordismCausalityClass::SemicausalForwardOnly), Err(EswFault::MicrocausalityViolation));
        let mut a = CobordismConduit::intra_tier_dark_zpe_fiber(1.0e24);
        a.adm_mass_residual_kg = 1.0;
        assert_eq!(verify_esw_causality_class(&a, CobordismCausalityClass::SemicausalForwardOnly), Err(EswFault::AdmImbalance));
    }

    #[test]
    fn regime_i_throat_is_bidirectionally_coupled() {
        let c = CobordismConduit {
            scope: ConduitScope::InterTierRegimeI,
            forward_norm_op: 0.5,
            reverse_norm_op: 0.5,
            reverse_mi_rate: 1.0,
            nilpotent_square_norm: 0.0,
            microcausality_commutator_norm: 0.0,
            adm_mass_residual_kg: 0.0,
            forward_power_w: 0.0,
            dark_zpe_siphon: false,
        };
        assert_eq!(
            verify_esw_causality_class(&c, CobordismCausalityClass::BidirectionallyCoupled),
            Ok(CobordismCausalityClass::BidirectionallyCoupled)
        );
        assert_eq!(
            verify_esw_causality_class(&c, CobordismCausalityClass::SemicausalForwardOnly),
            Err(EswFault::ClassMismatch)
        );
    }
}
