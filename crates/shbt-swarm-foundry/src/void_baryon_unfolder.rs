//! `crates/shbt-swarm-foundry/src/void_baryon_unfolder.rs`
//! Phase 6.3 Supervoid Homology Feedstock Unfolding Law (`THM-VOID-SYNTH-01` & `02`).

#![forbid(unsafe_code)]

use shbt_swarm_bcr::{
    C_BRAID_NATS, C_LIGHT_M_S, DELTA_DM_CRIT_F64, G_HOM_MIN,
};

/// Cardy boundary starvation capacity threshold `rho_cardy / rho_dm0 >= c_bdry^(-1/3)`.
pub const CARDY_FLOOR_RATIO: f64 = 0.00696738;
/// Two-stage baryonic transmutation work `w_Mode1b = 56.845009 TJ/kg` (`0.06325%` of `c^2`).
pub const W_MODE1B_J_PER_KG: f64 = 56.845_009e12;
/// Tier A pure-dark direct bus coupling efficiency `eta_bus = 1.000`.
pub const ETA_BUS_DIRECT: f64 = 1.0;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct VoidUnfoldEvaluation {
    pub effective_density_ratio: f64,
    pub cardy_admissible: bool,
    pub framing_admissible: bool,
    pub ford_roman_admissible: bool,
    pub mdot_unfold_kg_s: f64,
}

/// Evaluates `M_dot_unfold(g, delta_DM, P_ZPE)` under Cardy homology threshold,
/// Sugawara framing capacity, and Ford-Roman admissibility.
pub fn evaluate_void_unfolding(
    genus_alloc: u64,
    delta_dm: f64,
    p_zpe_w: f64,
    two_stage: bool,
    abs_dh_vis_nats: f64,
    fr_ratio: f64,
) -> VoidUnfoldEvaluation {
    let in_supervoid = delta_dm < DELTA_DM_CRIT_F64;
    let effective_density_ratio = if genus_alloc >= G_HOM_MIN {
        1.0
    } else if in_supervoid {
        if 1.0 + delta_dm > 0.0 { 1.0 + delta_dm } else { 0.0 }
    } else {
        1.0 + delta_dm
    };
    let cardy_admissible = effective_density_ratio >= CARDY_FLOOR_RATIO;
    let framing_admissible = abs_dh_vis_nats <= (genus_alloc as f64) * C_BRAID_NATS;
    let ford_roman_admissible = fr_ratio < 1.0;

    let mdot_unfold_kg_s = if cardy_admissible && framing_admissible && ford_roman_admissible {
        let denom = C_LIGHT_M_S * C_LIGHT_M_S + if two_stage { W_MODE1B_J_PER_KG } else { 0.0 };
        (ETA_BUS_DIRECT * p_zpe_w) / denom
    } else {
        0.0
    };

    VoidUnfoldEvaluation {
        effective_density_ratio,
        cardy_admissible,
        framing_admissible,
        ford_roman_admissible,
        mdot_unfold_kg_s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_void_unfolding_starvation_and_pass_rates() {
        let starved = evaluate_void_unfolding(1_557, -0.995, 5.707_006e21, false, 100.0, 1.01e-4);
        assert!(!starved.cardy_admissible);
        assert_eq!(starved.mdot_unfold_kg_s, 0.0);

        let d2 = evaluate_void_unfolding(
            shbt_swarm_bcr::G_MODE_D2,
            -0.995,
            34.726e24,
            false,
            1225.0 / 6.0,
            0.616,
        );
        assert!(d2.cardy_admissible);
        assert!(d2.framing_admissible);
        assert!(d2.ford_roman_admissible);
        assert!((d2.mdot_unfold_kg_s - 386_378_900.0).abs() / 386_378_900.0 < 1e-4);
    }
}
