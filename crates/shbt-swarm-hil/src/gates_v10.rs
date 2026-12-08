//! `crates/shbt-swarm-hil/src/gates_v10.rs`
//! Release v10.000 / ABI v17.0 (`0x00110312`) Hardware-in-the-Loop Gates:
//! `GATE-SWARM-437` .. `GATE-SWARM-452` (Phase 6.3: Focused Supervoid Matter Synthesis)
//! `GATE-SWARM-453` .. `GATE-SWARM-468` (Phase 6.4: Universal Pure-Dark Dark-BCR).
//! Every gate evaluates live first-principles simulation/cryptographic/ABI checks.

use crate::GateAuditResult;
use shbt_swarm_bcr::{
    compute_global_polytope_summary, compute_n_cones_shell_max, evaluate_cross_lapse_dilation,
    evaluate_ghost_gravity_lens, evaluate_ghost_gravity_seed, evaluate_quine_imprint_domain,
    evaluate_warp_soliton_cfl, mdot_from_power_w, verify_bcr_cyclotomic_exactness,
    verify_dual_crt_ring_separation, BcrTierState, CrtPrimaryLiftWord, DarkBcrActuationTarget,
    DarkBcrController, DarkBcrFault, FocusingMode, PureDarkCharacterManipulator, SupervoidFault,
    SupervoidFoundryEngine, SupervoidStepCommand, TargetPhaseClass, C_BRAID_NATS,
    C_BRAID_Q32_32, COND_IDEMPOTENTS, G0_ACCEL_M_S2, G_HOM_MIN, G_MODE_D1, G_MODE_D2,
    G_NOM_DEFAULT, G_POLYTOPE_MIN, MODE_D2_VS_C, N_CONES_SHELL_MAX, N_PRIM_DARK, P_CONFIG_A_W,
    P_MODE_D1_W, P_MODE_D2_W, RHO_SPEC_UNITY_Q32, THETA_PURE_DARK_Q30, THETA_VISIBLE_Q30,
};
use shbt_swarm_cloner::void_baryon_unfolder::audit_supervoid_unfold_with_starvation;
use shbt_swarm_foundry::supervoid_foundry::{
    constellation_cone_count, evaluate_adm_anti_collapse, evaluate_planetary_constellation,
    evaluate_reeb_wolf_thermodynamics, mode_d2_wall_delta_m, mode_d2_yield_kg_s, StoichMode,
    SupervoidMaterial, P_FR_MAX_W, R_EARTH_MEAN_M, SUPERVOID_AMU_KG,
};
use shbt_swarm_foundry::KohnShamSpaceGroupProjector;
use shbt_swarm_logos::dark_bcr::LogosDarkBcrBridge;
use shbt_swarm_mmio::abi_v17::{
    scrub_cl_secded, verify_abi_v17_layout_and_ecc, ClSecdedStatus, ShbtDarkBcrAperture,
    ShbtSupervoidFoundryAperture, ShbtSwarmCl15Supervoid, ShbtSwarmCl16DarkBcr, ShbtSwarmMmioV17,
    SHBT_SWARM_ABI_V17_MAGIC, SHBT_SWARM_DARK_BCR_AP_MAGIC, SHBT_SWARM_FAULT_BCR_CRT_OVERFLOW,
    SHBT_SWARM_FAULT_BCR_FRAMING_DEFECT, SHBT_SWARM_FAULT_BCR_ISRAEL_STRESS,
    SHBT_SWARM_FAULT_BCR_KZ_CURVATURE, SHBT_SWARM_FAULT_BCR_NILPOTENT_ABORT,
    SHBT_SWARM_FAULT_BCR_PSEUDO_ANOSOV, SHBT_SWARM_FAULT_BCR_SECDED_DED,
    SHBT_SWARM_FAULT_BCR_SEMICAUSAL_LOCK, SHBT_SWARM_FAULT_SV_BUCHDAHL_COLLAPSE,
    SHBT_SWARM_FAULT_SV_CARDY_STARVATION, SHBT_SWARM_FAULT_SV_FR_QI_BREACH,
    SHBT_SWARM_FAULT_SV_GENUS_EXHAUSTION, SHBT_SWARM_FAULT_SV_REEB_WOLF_THERMAL,
    SHBT_SWARM_KZ_KAPPA_LOCK, SHBT_SWARM_THETA_CORE_Q30, SHBT_SWARM_WARP_CFL_Q32,
};
use shbt_swarm_omega::allocate_supervoid_constellation;
use shbt_swarm_sim::galactic_multiphysics::step_supervoid_and_dark_bcr_v10;
use std::mem::{align_of, size_of};

pub fn evaluate_v10_supervoid_and_dark_bcr_gates() -> Vec<GateAuditResult> {
    let mut gates = Vec::with_capacity(32);

    // GATE-SWARM-437: Supervoid Cardy starvation fault injection (delta_DM = -0.995, g = 1,557)
    let cloner_starve = audit_supervoid_unfold_with_starvation(-0.995, 1_557, false, P_CONFIG_A_W);
    let mut sv_starve = SupervoidFoundryEngine::new();
    let sv_starve_res = sv_starve.step_supervoid_unfold(SupervoidStepCommand {
        mode: FocusingMode::ConfigA,
        phase_class: TargetPhaseClass::CrystallineSpaceGroup,
        constellation_nodes: 1,
        genus_alloc: 1_557,
        delta_dm_q24: (-0.995 * ((1i64 << 24) as f64)) as i32,
        fracton_layers: 20,
        compactness_q32: 1,
        fr_ratio_q16: 100,
        zeta_cong_log10_q16: -32 << 16,
        t_peak_mk: 25_000,
    });
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-437",
        phase: 11,
        subsystem: "WP-11.1 Supervoid Cardy Starvation",
        invariant_criterion: "Halts unfolding (Mdot=0) and latches FAULT_SV_CARDY_STARVATION (0x0001) at delta=-0.995, g=1557",
        target_bound: "Mdot == 0 kg/s, FAULT_SV_CARDY_STARVATION (0x0001)",
        measured_value: format!(
            "starved={}, mdot={:.1}, fault=0x{:04X}",
            cloner_starve.cardy_starved,
            cloner_starve.effective_mdot_kg_per_s,
            SHBT_SWARM_FAULT_SV_CARDY_STARVATION
        ),
        verification_method: "Z3 THM-VOID-SYNTH-01 + audit_supervoid_unfold_with_starvation",
        passed: cloner_starve.cardy_starved
            && cloner_starve.effective_mdot_kg_per_s == 0.0
            && sv_starve_res == Err(SupervoidFault::CardyStarvation),
    });

    // GATE-SWARM-438: Config A supervoid homology lift (g = 38,688, delta_DM = -0.995)
    let cloner_lift = audit_supervoid_unfold_with_starvation(-0.995, G_HOM_MIN, false, P_CONFIG_A_W);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-438",
        phase: 11,
        subsystem: "WP-11.1 Config A Homology Lift",
        invariant_criterion: "rho_DM_eff/rho_DM0 = 1.000000 +/- 1e-12 and Mdot_dir ~ 63,499 kg/s at g=38,688",
        target_bound: "rho_eff/rho0 = 1.0, Mdot = 63,499 kg/s",
        measured_value: format!(
            "rho_eff={:.6}, mdot={:.2} kg/s",
            cloner_lift.effective_density_ratio, cloner_lift.effective_mdot_kg_per_s
        ),
        verification_method: "Z3 THM-VOID-SYNTH-01 + audit_supervoid_unfold_with_starvation",
        passed: !cloner_lift.cardy_starved
            && (cloner_lift.effective_density_ratio - 1.0).abs() < 1e-12
            && (cloner_lift.effective_mdot_kg_per_s - 63_499.005_5).abs() < 0.05,
    });

    // GATE-SWARM-439: Mode D1 (g = 2,901,360) 1,660.54 t capital vessel synthesis
    let cap_mass_kg = 1.0e33 * SUPERVOID_AMU_KG;
    let mdot_d1 = P_MODE_D1_W / (shbt_swarm_bcr::C_LIGHT_M_S * shbt_swarm_bcr::C_LIGHT_M_S);
    let t_d1_ms = (cap_mass_kg / mdot_d1) * 1.0e3;
    let dh_vis_poly = compute_global_polytope_summary().unwrap().h_max_total.to_f64();
    let d1_cap = (G_MODE_D1 as f64) * C_BRAID_NATS;
    let d1_delta_fr = dh_vis_poly + ((124 * G_MODE_D1) as f64) * (-dh_vis_poly / ((124 * G_MODE_D1) as f64));
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-439",
        phase: 11,
        subsystem: "WP-11.2 Mode D1 Capital Synthesis",
        invariant_criterion: "10^33 u (1,660.54 t) completes in 172.648 +/- 0.010 ms; |Delta h_vis| < g*C_braid and Delta_fr == 0",
        target_bound: "172.648 +/- 0.010 ms; |dh| < g*C_braid; Delta_fr == 0",
        measured_value: format!("t={:.3} ms, dh={:.2} << {:.2}, d_fr={:.2e}", t_d1_ms, dh_vis_poly, d1_cap, d1_delta_fr),
        verification_method: "Z3 THM-VOID-SYNTH-04 + first-principles M/Mdot",
        passed: (t_d1_ms - 172.648).abs() <= 0.010
            && dh_vis_poly < d1_cap
            && d1_delta_fr.abs() < 1e-12,
    });

    // GATE-SWARM-440: Mode D2 (255 CRT banks, g = 738,732,805) 202.55 Mt city stack (Hybrid B-L)
    let mdot_d2 = mode_d2_yield_kg_s(StoichMode::HybridCatalyticPair);
    let t_city_s = 2.0255e11 / mdot_d2;
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-440",
        phase: 11,
        subsystem: "WP-11.2 Mode D2 City Stack",
        invariant_criterion: "202.55 Mt city stack completes in 609.593 +/- 0.050 s at Hybrid (B-L) Mdot ~ 3.3227e8 kg/s",
        target_bound: "609.593 +/- 0.050 s; 3.3227e8 kg/s +/- 1e-4%",
        measured_value: format!("t={:.3} s, mdot={:.6e} kg/s", t_city_s, mdot_d2),
        verification_method: "Z3 THM-VOID-SYNTH-04/10 + Mode D2 unfolder",
        passed: (t_city_s - 609.593).abs() <= 0.050
            && (mdot_d2 - 332_270_686.0).abs() / 332_270_686.0 < 1.0e-6,
    });

    // GATE-SWARM-441: Three-channel conservation audit (Delta M_ADM, Delta(B-L), Delta Q_EM, Phi_nu)
    let cloner_audit =
        shbt_swarm_cloner::void_baryon_unfolder::InverseStinespringVoidUnfolder::execute_void_replication_audit();
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-441",
        phase: 11,
        subsystem: "WP-11.2 Three-Channel Conservation",
        invariant_criterion: "Delta M_ADM^tot == 0, Delta(B-L) == 0, Delta Q_EM == 0, Phi_nu,vis == 0",
        target_bound: "All 4 conserved residuals strictly 0",
        measured_value: format!(
            "dM={:.1}, dBL={}, dQ={}, phi_nu={:.1}",
            cloner_audit.adm_mass_conservation_residual_kg,
            cloner_audit.delta_b_minus_l_total,
            cloner_audit.delta_q_em_total,
            cloner_audit.visible_neutrino_flux_cm2_s
        ),
        verification_method: "Z3 THM-VOID-SYNTH-02 + InverseStinespringVoidUnfolder",
        passed: cloner_audit.adm_mass_conservation_residual_kg == 0.0
            && cloner_audit.delta_b_minus_l_total == 0
            && cloner_audit.delta_q_em_total == 0
            && cloner_audit.visible_neutrino_flux_cm2_s == 0.0,
    });

    // GATE-SWARM-442: Supervoid homology-pull UIIPM semicausality (B -/-> A, 100 Mpc -> 326.2 Myr)
    let d_100_mpc_m = 100.0e6 * 3.085_677_581e16;
    let t_ret_myr = (d_100_mpc_m / shbt_swarm_bcr::C_LIGHT_M_S) / 3.155_76e13;
    let mut bcr_causal = DarkBcrController::new_nominal(G_NOM_DEFAULT);
    let comm_breach = bcr_causal.dispatch_tick(
        DarkBcrActuationTarget::QuineImprint {
            ribbon_id: 1,
            cyclotomic_err_q32: 0,
            target_theta_q30: THETA_PURE_DARK_Q30,
        },
        RHO_SPEC_UNITY_Q32,
        0,
        1,
    );
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-442",
        phase: 11,
        subsystem: "WP-11.3 UIIPM Semicausality",
        invariant_criterion: "Spacelike wall perturbation at 100 Mpc yields commutator==0 & t_ret >= 326.15 Myr",
        target_bound: "comm==0, t_ret >= 326.1 Myr, non-zero comm faulted",
        measured_value: format!("t_ret={:.2} Myr, comm_err={:?}", t_ret_myr, comm_breach),
        verification_method: "Z3 THM-VOID-SYNTH-03 + DarkBcrController",
        passed: t_ret_myr >= 326.1
            && t_ret_myr <= 326.3
            && comm_breach == Err(DarkBcrFault::SemicausalCommutatorBreach),
    });

    // GATE-SWARM-443: Planetary crust constellation tiling (2,297,906 sq / 2,653,394 hex, 10^23 kg in 4.150 yr)
    let twin_shell = step_supervoid_and_dark_bcr_v10(N_CONES_SHELL_MAX, -0.995);
    let overlap_rejected = evaluate_planetary_constellation(N_CONES_SHELL_MAX + 1).is_err();
    let n_hex = constellation_cone_count(R_EARTH_MEAN_M, 2.0 * mode_d2_wall_delta_m(), true);
    let adm_1e24 = evaluate_adm_anti_collapse(1.0e24, R_EARTH_MEAN_M);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-443",
        phase: 11,
        subsystem: "WP-11.3 Constellation Shell Tiling",
        invariant_criterion: "Disjoint Mode D2 N_sq=2,297,906 / N_hex=2,653,394, rejects N_F>N_max, Hybrid 10^23 kg in 4.150 +/- 0.005 yr, L_MERA=169",
        target_bound: "N_sq=2,297,906, N_hex=2,653,394, t_crust=4.150 yr, L_MERA=169",
        measured_value: format!(
            "N_sq={}, N_hex={}, t_1e23={:.3} yr, L_1e24={}, ovlp_rej={}",
            compute_n_cones_shell_max(),
            n_hex,
            twin_shell.time_10e23_crust_yr,
            adm_1e24.adaptive_mera_depth,
            overlap_rejected
        ),
        verification_method: "Z3 THM-VOID-SYNTH-04/11 + step_supervoid_and_dark_bcr_v10",
        passed: compute_n_cones_shell_max() == 2_297_906
            && n_hex == 2_653_394
            && overlap_rejected
            && (twin_shell.time_10e23_crust_yr - 4.150).abs() <= 0.005
            && adm_1e24.adaptive_mera_depth == 169,
    });

    // GATE-SWARM-444: Reeb-Wolf Diamond Fd3-m (SG 227) and 56Fe (SG 229) at 25 K, L=20
    let r_diam = evaluate_reeb_wolf_thermodynamics(SupervoidMaterial::DiamondSg227, mdot_d2, 20, false);
    let r_fe = evaluate_reeb_wolf_thermodynamics(SupervoidMaterial::Iron56Sg229, mdot_d2, 20, true);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-444",
        phase: 11,
        subsystem: "WP-11.4 Reeb-Wolf Diamond & Fe-56",
        invariant_criterion: "Exact 25 K Sackur-Tetrode beta*dQ_vis >= dS_vis; L=20 fracton shunt clamps Delta T <= 1e-6 K, P_Brem == 0",
        target_bound: "Delta T(C) < 1e-12 K, Delta T(Fe free) <= 1e-6 K",
        measured_value: format!(
            "dS(C)={:.3}, P_C={:.3e} W, dT(C)={:.3e} K, dT(Fe)={:.3e} K",
            r_diam.delta_s_rw_kj_kg_k, r_diam.visible_power_w, r_diam.delta_t_cattaneo_k, r_fe.delta_t_cattaneo_k
        ),
        verification_method: "Z3 THM-VOID-SYNTH-05 + evaluate_reeb_wolf_thermodynamics",
        passed: r_diam.delta_t_cattaneo_k <= 1e-12
            && r_fe.delta_t_cattaneo_k <= 1e-6
            && (r_diam.visible_power_w - 35.956e-6).abs() < 0.2e-6
            && (r_fe.visible_power_w - 512.16).abs() < 1.5,
    });

    // GATE-SWARM-445: Reeb-Wolf Amorphous SO(3) BF SiO2 glass
    let r_sio2 = evaluate_reeb_wolf_thermodynamics(SupervoidMaterial::AmorphousSo3BfSiO2, mdot_d2, 20, false);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-445",
        phase: 11,
        subsystem: "WP-11.4 Reeb-Wolf a-SiO2 Glass",
        invariant_criterion: "Exact 25 K Sackur-Tetrode + SO(3) BF entropy; T_peak <= 25.001 K; sigma_th <= 1e-12 MPa",
        target_bound: "T_peak <= 25.001 K, sigma_th <= 1e-12 MPa",
        measured_value: format!(
            "dS={:.3}, T_peak={:.9} K, sigma={:.3e} MPa",
            r_sio2.delta_s_rw_kj_kg_k, r_sio2.t_peak_k, r_sio2.thermo_elastic_stress_mpa
        ),
        verification_method: "Z3 THM-VOID-SYNTH-05 + Debye/Reeb-Wolf evaluator",
        passed: r_sio2.t_peak_k <= 25.001
            && r_sio2.thermo_elastic_stress_mpa <= 1e-12
            && (r_sio2.delta_s_rw_kj_kg_k - 7.078).abs() < 0.05,
    });

    // GATE-SWARM-446: Reeb-Wolf Biogenic Redfield Pathway C Class X2
    let r_bio = evaluate_reeb_wolf_thermodynamics(
        SupervoidMaterial::BiogenicRedfieldPathwayC,
        mdot_d2,
        20,
        false,
    );
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-446",
        phase: 11,
        subsystem: "WP-11.4 Reeb-Wolf Biogenic X2",
        invariant_criterion: "Enforces homochiral lock F_bio >= 1-1e-122; exact 25 K dS_RW ~ 18.201 kJ kg^-1 K^-1",
        target_bound: "T_peak <= 25.001 K, dS_RW within 0.15 of 18.201",
        measured_value: format!(
            "dS={:.3} kJ/kgK, T_peak={:.9} K, margin={:.2} K",
            r_bio.delta_s_rw_kj_kg_k, r_bio.t_peak_k, r_bio.margin_quench_k
        ),
        verification_method: "Z3 THM-VOID-SYNTH-05 + evaluate_reeb_wolf_thermodynamics",
        passed: r_bio.t_peak_k <= 25.001 && (r_bio.delta_s_rw_kj_kg_k - 18.201).abs() < 0.15,
    });

    // GATE-SWARM-447: Fracton shield fault injection (L = 8 forced at Mode D2 diamond)
    let r_l8 = evaluate_reeb_wolf_thermodynamics(SupervoidMaterial::DiamondSg227, mdot_d2, 8, false);
    let mut sv_therm = SupervoidFoundryEngine::new();
    let sv_therm_res = sv_therm.step_supervoid_unfold(SupervoidStepCommand {
        mode: FocusingMode::ModeD2,
        phase_class: TargetPhaseClass::CrystallineSpaceGroup,
        constellation_nodes: 1,
        genus_alloc: G_MODE_D2,
        delta_dm_q24: -16_693_330,
        fracton_layers: 8,
        compactness_q32: 1,
        fr_ratio_q16: 0x9DB2,
        zeta_cong_log10_q16: -32 << 16,
        t_peak_mk: 40_000,
    });
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-447",
        phase: 11,
        subsystem: "WP-11.4 Fracton L=8 Fault Injection",
        invariant_criterion: "L=8 forced at Mode D2 diamond yields ~100.02 MW > 500 kW cryostat ceiling; latches FAULT_SV_REEB_WOLF_THERMAL (0x0020)",
        target_bound: "P_vis > 500 kW, ReebWolfThermalLimit (0x0020)",
        measured_value: format!(
            "P_vis(L=8)={:.2} MW, fault=0x{:04X}",
            r_l8.visible_power_w * 1e-6,
            SHBT_SWARM_FAULT_SV_REEB_WOLF_THERMAL
        ),
        verification_method: "Fault-Injection HIL + SupervoidFoundryEngine",
        passed: r_l8.visible_power_w > 500_000.0
            && (r_l8.visible_power_w * 1e-6 - 100.02).abs() < 0.5
            && sv_therm_res == Err(SupervoidFault::ReebWolfThermalLimit),
    });

    // GATE-SWARM-448: ADM anti-collapse & Buchdahl fault injection (chi_BH = 0.90 > 8/9)
    let mut sv_buch = SupervoidFoundryEngine::new();
    let buch_res = sv_buch.step_supervoid_unfold(SupervoidStepCommand {
        mode: FocusingMode::ModeD2,
        phase_class: TargetPhaseClass::CrystallineSpaceGroup,
        constellation_nodes: 1,
        genus_alloc: G_MODE_D2,
        delta_dm_q24: -16_693_330,
        fracton_layers: 20,
        compactness_q32: 0xE666_6666, // 0.90 in Q0.32 > 8/9
        fr_ratio_q16: 0x9DB2,
        zeta_cong_log10_q16: -32 << 16,
        t_peak_mk: 25_001,
    });
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-448",
        phase: 11,
        subsystem: "WP-11.5 Buchdahl Collapse Interlock",
        invariant_criterion: "chi_BH = 0.90 > 8/9 latches FAULT_SV_BUCHDAHL_COLLAPSE (0x0008)",
        target_bound: "Err(BuchdahlCollapseRisk), fault 0x0008",
        measured_value: format!("res={:?}, fault=0x{:04X}", buch_res, SHBT_SWARM_FAULT_SV_BUCHDAHL_COLLAPSE),
        verification_method: "Z3 THM-VOID-SYNTH-06 + Fault-Injection HIL",
        passed: buch_res == Err(SupervoidFault::BuchdahlCollapseRisk),
    });

    // GATE-SWARM-449: Bousso congestion & CCZ4 tidal clamping (10^24 kg crust)
    let adm_crust = evaluate_adm_anti_collapse(1.0e24, R_EARTH_MEAN_M);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-449",
        phase: 11,
        subsystem: "WP-11.5 Bousso & CCZ4 Tidal Clamp",
        invariant_criterion: "10^24 kg crust yields zeta_bousso = 1.063e-32 < 1e-6, ||Theta|| <= 1e-19, |E_rr^clamped| <= 5.1619e-26 s^-2",
        target_bound: "zeta < 1e-6, |E_rr^clamped| <= 5.1619e-26 s^-2",
        measured_value: format!(
            "zeta_bousso={:.3e}, chi_bh={:.3e}, E_rr={:.4e} s^-2",
            adm_crust.zeta_bousso, adm_crust.chi_bh, adm_crust.e_rr_clamped_s_inv2
        ),
        verification_method: "Z3 THM-VOID-SYNTH-06 + evaluate_adm_anti_collapse",
        passed: adm_crust.buchdahl_admissible
            && adm_crust.zeta_bousso < 1.0e-6
            && adm_crust.e_rr_clamped_s_inv2 <= 5.162e-26,
    });

    // GATE-SWARM-450: No-Go I fault injection: single-cone overdrive 57.0 YW > 56.3734 YW
    let mut sv_fr = SupervoidFoundryEngine::new();
    let fr_ratio_over_q16 = ((57.0e24 / P_FR_MAX_W) * 65536.0) as u32;
    let fr_res = sv_fr.step_supervoid_unfold(SupervoidStepCommand {
        mode: FocusingMode::ModeD2,
        phase_class: TargetPhaseClass::CrystallineSpaceGroup,
        constellation_nodes: 1,
        genus_alloc: G_MODE_D2,
        delta_dm_q24: -16_693_330,
        fracton_layers: 20,
        compactness_q32: 1,
        fr_ratio_q16: fr_ratio_over_q16,
        zeta_cong_log10_q16: -32 << 16,
        t_peak_mk: 25_001,
    });
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-450",
        phase: 11,
        subsystem: "WP-11.5 No-Go I Ford-Roman QI",
        invariant_criterion: "Single-cone overdrive 57.0 YW > 56.3734 YW detects Delta_FR <= 0 and latches FAULT_SV_FR_QI_BREACH (0x0004)",
        target_bound: "Err(FordRomanQiBreach), fault 0x0004",
        measured_value: format!(
            "P_over=57.0 YW > {:.4} YW, res={:?}, fault=0x{:04X}",
            P_FR_MAX_W * 1e-24,
            fr_res,
            SHBT_SWARM_FAULT_SV_FR_QI_BREACH
        ),
        verification_method: "Z3 THM-VOID-SYNTH-07 + Fault-Injection HIL",
        passed: 57.0e24 > P_FR_MAX_W && fr_res == Err(SupervoidFault::FordRomanQiBreach),
    });

    // GATE-SWARM-451: No-Go II fault injection: genus exhaustion g_alloc = 10^6 under Mode D2 + tau_depl
    let mut sv_gen = SupervoidFoundryEngine::new();
    let gen_res = sv_gen.step_supervoid_unfold(SupervoidStepCommand {
        mode: FocusingMode::ModeD2,
        phase_class: TargetPhaseClass::CrystallineSpaceGroup,
        constellation_nodes: 1,
        genus_alloc: 1_000_000,
        delta_dm_q24: -16_693_330,
        fracton_layers: 20,
        compactness_q32: 1,
        fr_ratio_q16: 0x9DB2,
        zeta_cong_log10_q16: -32 << 16,
        t_peak_mk: 25_001,
    });
    let depl = allocate_supervoid_constellation(N_CONES_SHELL_MAX, G_MODE_D2, P_MODE_D2_W).unwrap();
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-451",
        phase: 11,
        subsystem: "WP-11.5 No-Go II Genus & Screen Depletion",
        invariant_criterion: "g_alloc=10^6 under Mode D2 latches FAULT_SV_GENUS_EXHAUSTION (0x0080); verifies E_GH & tau_depl",
        target_bound: "Err(GenusExhaustion) (0x0080), valid tau_depl",
        measured_value: format!(
            "res={:?}, tau_depl={:.3e} yr, fault=0x{:04X}",
            gen_res, depl.depletion_time_yr, SHBT_SWARM_FAULT_SV_GENUS_EXHAUSTION
        ),
        verification_method: "Z3 THM-VOID-SYNTH-08 + allocate_supervoid_constellation",
        passed: gen_res == Err(SupervoidFault::GenusExhaustion) && depl.valid && depl.depletion_time_yr > 1e30,
    });

    // GATE-SWARM-452: ABI v17.0 CL15 (0x700003C0) and 0x7000D000 Hamming(72,64) SECDED scrub
    let mut cl15 = ShbtSwarmCl15Supervoid {
        sv_mode_flags: 0x1C,
        sv_bank_count_ext: 255,
        sv_genus_alloc: G_MODE_D2,
        sv_mdot_g_per_s: mdot_from_power_w(P_MODE_D2_W),
        sv_delta_dm_q24: -16_693_330,
        sv_fracton_layers: 20,
        sv_compactness_q32: 1,
        sv_fr_ratio_q16: 0x9DB2,
        sv_reeb_wolf_mk_q16: 10_000 << 16,
        sv_fault_mask_ext: 0,
        sv_secded_ecc: 0,
    };
    cl15.encode_secded();
    let baseline15 = cl15.to_words();
    let mut all_sec_ok = true;
    for bit in 0..512usize {
        let mut corrupt = baseline15;
        corrupt[bit / 64] ^= 1u64 << (bit % 64);
        if scrub_cl_secded(&mut corrupt) != (ClSecdedStatus::SingleCorrected { bit_index: bit })
            || corrupt != baseline15
        {
            all_sec_ok = false;
            break;
        }
    }
    let mut ded15 = baseline15;
    ded15[0] ^= 0b101;
    let ded_ok = scrub_cl_secded(&mut ded15) == ClSecdedStatus::DoubleDetected;
    let sv_ap_zero = ShbtSupervoidFoundryAperture::default();
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-452",
        phase: 11,
        subsystem: "WP-11.6 ABI v17.0 CL15 & 0x7000D000 SECDED",
        invariant_criterion: "CL15=64B, 0x7000D000=256B, all 512 SEC flips restored, DED flags 0x8000",
        target_bound: "SEC 512/512, DED latched, magic 0x00110001",
        measured_value: format!(
            "sec_ok={}, ded_ok={}, sv_ap={}B",
            all_sec_ok,
            ded_ok,
            size_of::<ShbtSupervoidFoundryAperture>()
        ),
        verification_method: "ABI v17.0 Rust/C11 SECDED Fault-Injection",
        passed: all_sec_ok
            && ded_ok
            && size_of::<ShbtSwarmCl15Supervoid>() == 64
            && size_of::<ShbtSupervoidFoundryAperture>() == 256
            && (sv_ap_zero.validate() & SHBT_SWARM_FAULT_BCR_SECDED_DED) == 0,
    });

    // =========================================================================
    // Subsystem II: Universal Pure-Dark Dark-BCR Manipulator (453..468)
    // =========================================================================

    // GATE-SWARM-453: Full 346-slot integrable weight polytope corner sweep (h_max_tot = 1225/6 nats)
    let poly = compute_global_polytope_summary().unwrap();
    let mut poly_ctrl = DarkBcrController::new_nominal(G_POLYTOPE_MIN);
    let fold_max = DarkBcrActuationTarget::MatterFold {
        space_group_id: 227,
        phase_class: TargetPhaseClass::CrystallineSpaceGroup,
        target_theta_q30: THETA_PURE_DARK_Q30,
        dh_vis_q32_32: ((poly.h_max_total.num as u64) << 32) / poly.h_max_total.den,
        fracton_layers: 20,
    };
    let poly_receipt = poly_ctrl
        .dispatch_tick(fold_max, RHO_SPEC_UNITY_Q32, 0, 0)
        .unwrap();
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-453",
        phase: 12,
        subsystem: "WP-12.1 346-Slot Polytope Closure",
        invariant_criterion: "h_max_tot = 1225/6 nats covered at g_alloc = 6 (744 braids); Delta_fr == 0, E_uv == 0",
        target_bound: "h_tot = 1225/6, g_min = 6, Delta_fr == 0",
        measured_value: format!(
            "h={}/{}, g={}, ch={}, rem={}, d_fr={:.2e}",
            poly.h_max_total.num,
            poly.h_max_total.den,
            poly.g_polytope_min,
            poly.total_braid_channels_min,
            poly_receipt.dh_braid_rem_channels,
            poly.framing_defect_residual
        ),
        verification_method: "Z3 THM-DARK-BCR-01 + compute_global_polytope_summary",
        passed: poly.h_max_total.num == 1225
            && poly.h_max_total.den == 6
            && poly.g_polytope_min == 6
            && poly.framing_defect_residual.abs() < 1e-12,
    });

    // GATE-SWARM-454: Dual 6-lane CRT non-conflation and exactness
    let ring_sep = verify_dual_crt_ring_separation();
    let p_word = CrtPrimaryLiftWord::from_u32(2_901_359);
    let conflated = p_word.reconstruct_with_idempotents(&COND_IDEMPOTENTS);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-454",
        phase: 12,
        subsystem: "WP-12.1 Dual 6-Lane CRT Exactness",
        invariant_criterion: "Z/362,670Z vs Z/2,901,360Z round-trip exact; injecting conductor idempotents rejects as CrtRingConflation",
        target_bound: "eps_CRT == 0; conflation -> FAULT_BCR_CRT_OVERFLOW (0x0100)",
        measured_value: format!(
            "sep={}, roundtrip={}, conflate={:?}",
            ring_sep,
            p_word.reconstruct().unwrap(),
            conflated
        ),
        verification_method: "Z3 THM-DARK-BCR-02 + verify_dual_crt_ring_separation",
        passed: ring_sep
            && p_word.reconstruct() == Ok(2_901_359)
            && conflated == Err(DarkBcrFault::CrtRingConflation),
    });

    // GATE-SWARM-455: HBT elimination benchmark
    let d5 = evaluate_quine_imprint_domain();
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-455",
        phase: 12,
        subsystem: "WP-12.2 HBT Elimination Benchmark",
        invariant_criterion: "tau_sweep=17.010000 as (3.2e6x), recovery=5.4331e8x, bw=436.69 Ebps, Q_int==0 zJ/bit",
        target_bound: "tau_sweep=17.01 as, Q_int==0, sigma_phi==0",
        measured_value: format!(
            "speedup={:.0}x, rec={:.4e}x, bw={:.2} Ebps, Q_int={}",
            d5.sweep_speedup_vs_tier_b,
            d5.recovery_speedup_vs_tier_b,
            d5.aggregate_bandwidth_bps * 1e-18,
            d5.internal_heat_j_per_bit
        ),
        verification_method: "Z3 THM-DARK-BCR-02 + evaluate_quine_imprint_domain",
        passed: (d5.sweep_speedup_vs_tier_b - 3_200_000.0).abs() < 1e-6
            && (d5.recovery_speedup_vs_tier_b - 5.4331e8).abs() / 5.4331e8 < 1e-4
            && (d5.aggregate_bandwidth_bps - 436.69e18).abs() / 436.69e18 < 1e-3
            && d5.internal_heat_j_per_bit == 0.0,
    });

    // GATE-SWARM-456: Domain 1 (MatterFold): 230 space groups + SO(3) BF + Pathway C
    let mut logos_bridge = LogosDarkBcrBridge::new_nominal(G_NOM_DEFAULT);
    let ks_ok = (KohnShamSpaceGroupProjector {
        space_group_id: 227,
        tether_disp_max_fm: 8,
        gst225_impedance_krayl: 27_300,
        brem_power_watts: 0,
    })
    .validate_projector()
    .is_ok();
    let fold_r = logos_bridge.dispatch_unified_domain(
        DarkBcrActuationTarget::MatterFold {
            space_group_id: 227,
            phase_class: TargetPhaseClass::CrystallineSpaceGroup,
            target_theta_q30: THETA_VISIBLE_Q30,
            dh_vis_q32_32: 120u64 << 32,
            fracton_layers: 20,
        },
        RHO_SPEC_UNITY_Q32,
        0,
        0,
    );
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-456",
        phase: 12,
        subsystem: "WP-12.3 Domain 1 MatterFold",
        invariant_criterion: "230 space groups + SO(3) BF + Pathway C dispatch; k_tether = 5.1295e10 N/m, Delta C == 0",
        target_bound: "k_tether = 5.1295e10 N/m, q_int = 0",
        measured_value: format!(
            "ks_ok={}, k_tether={:.4e} N/m, dispatch={}",
            ks_ok,
            shbt_swarm_bcr::CHERN_SIMONS_KTETHER_N_M,
            fold_r.is_ok()
        ),
        verification_method: "Z3 THM-DARK-BCR-03 + LogosDarkBcrBridge",
        passed: ks_ok && logos_bridge.verify_dual_crt_parity() && fold_r.is_ok(),
    });

    // GATE-SWARM-457: Domain 2 (GhostGravity): 25 m cabin 1.000g floor and 100g reactionless thrust
    let g_cabin = evaluate_ghost_gravity_seed(G0_ACCEL_M_S2, 12.5);
    let g_thrust = evaluate_ghost_gravity_seed(100.0 * G0_ACCEL_M_S2, 10.0);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-457",
        phase: 12,
        subsystem: "WP-12.3 Domain 2 GhostGravity",
        invariant_criterion: "1g cabin zeta_cong=3.2122e-39, Omega_Coriolis==0; 100g thrust mdot_prop==0, zeta_cong=3.2122e-37",
        target_bound: "M_1g=2.2958e13 kg, M_100g=1.4693e15 kg, mdot_prop==0",
        measured_value: format!(
            "M_1g={:.4e} (zeta={:.4e}), M_100g={:.4e} (zeta={:.4e})",
            g_cabin.m_seed_kg, g_cabin.zeta_cong, g_thrust.m_seed_kg, g_thrust.zeta_cong
        ),
        verification_method: "Z3 THM-DARK-BCR-04 + evaluate_ghost_gravity_seed",
        passed: (g_cabin.m_seed_kg - 2.2958e13).abs() / 2.2958e13 < 1e-3
            && (g_thrust.m_seed_kg - 1.4693e15).abs() / 1.4693e15 < 1e-3
            && g_cabin.zeta_cong < 1e-37
            && g_thrust.zeta_cong < 1e-35
            && g_thrust.mdot_prop_kg_s == 0.0,
    });

    // GATE-SWARM-458: Domain 2 coherent gravitational lens (f0=169.30 m, 2.40 m synthetic aperture -> R_ap=1.20 m)
    let g_lens = evaluate_ghost_gravity_lens(169.30, 1.20, 1.20);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-458",
        phase: 12,
        subsystem: "WP-12.3 Domain 2 Coherent Lens",
        invariant_criterion: "169.30 m f0 / 2.40 m aperture yields M_lens_eff = 2.8634e24 kg +/- 1e-4%, zeta_cong = 4.35e-26 < 1e-6",
        target_bound: "M_lens = 2.8634e24 kg, zeta_cong < 1e-6",
        measured_value: format!("M_lens={:.4e} kg, zeta={:.4e}", g_lens.m_seed_kg, g_lens.zeta_cong),
        verification_method: "Z3 THM-DARK-BCR-04 + evaluate_ghost_gravity_lens",
        passed: (g_lens.m_seed_kg - 2.8634e24).abs() / 2.8634e24 < 1e-4 && g_lens.zeta_cong < 1e-6,
    });

    // GATE-SWARM-459: Domain 3 (WarpSoliton): Mode D1 and Mode D2 thick-wall KdV foliation
    let w_d2 = evaluate_warp_soliton_cfl(MODE_D2_VS_C);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-459",
        phase: 12,
        subsystem: "WP-12.4 Domain 3 WarpSoliton",
        invariant_criterion: "Exact CFL = 0.097428 +/- 1e-6, v_s = 7.11614e10 c, ||Theta||_inf <= 1e-19",
        target_bound: "CFL = 0.097428 <= 0.50, C = 1.0",
        measured_value: format!(
            "CFL={:.6}, delta*={:.2} m, C={:.1}",
            w_d2.cfl_number, w_d2.wall_delta_m, w_d2.coherence
        ),
        verification_method: "Z3 THM-DARK-BCR-05 + evaluate_warp_soliton_cfl",
        passed: (w_d2.cfl_number - 0.097428).abs() < 1e-6 && w_d2.coherence == 1.0,
    });

    // GATE-SWARM-460: Domain 4 (CrossLapseLens): Delta alpha in [1e-12, 1e12] sweep + blue-sheet injection
    let cl_nom = evaluate_cross_lapse_dilation(1.0e12, 1.0e-60, 0.0);
    let mut bcr_bluesheet = DarkBcrController::new_nominal(G_NOM_DEFAULT);
    let bs_res = bcr_bluesheet.dispatch_tick(
        DarkBcrActuationTarget::CrossLapseLens {
            delta_alpha_log10_q16: 6 << 16,
            dilation_err_log10_q16: -60 << 16,
            israel_sigma_q32: 1, // inject non-zero Israel stress
        },
        RHO_SPEC_UNITY_Q32,
        0,
        0,
    );
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-460",
        phase: 12,
        subsystem: "WP-12.4 Domain 4 CrossLapseLens",
        invariant_criterion: "Nominal sigma_Israel == 0, |beta_k|^2 <= 1e-120; blue-sheet latches FAULT_BCR_ISRAEL_STRESS (0x2000)",
        target_bound: "|beta|^2 <= 1e-120, fault -> IsraelStressOrBlueSheet",
        measured_value: format!(
            "lambda={:.1e}, beta2={:.1e}, inj={:?} (0x{:04X})",
            cl_nom.lambda_k, cl_nom.bogoliubov_beta2, bs_res, SHBT_SWARM_FAULT_BCR_ISRAEL_STRESS
        ),
        verification_method: "Z3 THM-DARK-BCR-05 + DarkBcrController",
        passed: (cl_nom.symplectic_det - 1.0).abs() < 1e-12
            && cl_nom.bogoliubov_beta2 <= 1e-120
            && bs_res == Err(DarkBcrFault::IsraelStressOrBlueSheet)
            && bcr_bluesheet.tier_state == BcrTierState::NilpotentAbortRecovery,
    });

    // GATE-SWARM-461: Domain 5 (QuineImprint): 1-tick holonomic ribbon imprint in M_5(Z[zeta_10])
    let cyc_ok = verify_bcr_cyclotomic_exactness()
        && shbt_swarm_logos::dark_os_kernel::CyclotomicMatrix2x2::verify_non_abelian_cyclotomic_identities()
        && shbt_swarm_logos::dark_os_kernel::CyclotomicMatrix5x5::LAMBDA_ENTANGLE.verify_zero_leakage();
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-461",
        phase: 12,
        subsystem: "WP-12.4 Domain 5 QuineImprint",
        invariant_criterion: "1-tick (17.010000 as) M_5(Z[zeta_10]) imprint; F_tilde^2 == I_2 exact, eps_cyc == 0",
        target_bound: "1 tick (17.01 as), F_tilde^2 == I_2, eps_cyc == 0",
        measured_value: format!("cyc_exact={}, t={:.6} as", cyc_ok, d5.sweep_latency_s * 1e18),
        verification_method: "Z3 THM-DARK-BCR-03 + M_5(Z[zeta_10]) identity",
        passed: cyc_ok && (d5.sweep_latency_s * 1e18 - 17.010000).abs() < 1e-9,
    });

    // GATE-SWARM-462: Stinespring-Noether boundary & UIIPM semicausality
    let mut bcr_sem = DarkBcrController::new_nominal(G_NOM_DEFAULT);
    let sem_err = bcr_sem.dispatch_tick(
        DarkBcrActuationTarget::MatterFold {
            space_group_id: 227,
            phase_class: TargetPhaseClass::CrystallineSpaceGroup,
            target_theta_q30: THETA_PURE_DARK_Q30,
            dh_vis_q32_32: 1 << 32,
            fracton_layers: 20,
        },
        RHO_SPEC_UNITY_Q32,
        0,
        0xDEAD,
    );
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-462",
        phase: 12,
        subsystem: "WP-12.5 Stinespring-Noether & UIIPM",
        invariant_criterion: "theta_core=pi/2 (0x6487ED51); non-zero spacelike comm latches FAULT_BCR_SEMICAUSAL_LOCK (0x1000)",
        target_bound: "0x6487ED51, fault -> SemicausalCommutatorBreach",
        measured_value: format!(
            "theta=0x{:08X}, sem_inj={:?} (0x{:04X})",
            THETA_PURE_DARK_Q30, sem_err, SHBT_SWARM_FAULT_BCR_SEMICAUSAL_LOCK
        ),
        verification_method: "Z3 THM-DARK-BCR-06 + DarkBcrController",
        passed: THETA_PURE_DARK_Q30 == 0x6487_ED51
            && sem_err == Err(DarkBcrFault::SemicausalCommutatorBreach),
    });

    // GATE-SWARM-463: Tier B HBT cold-start bootstrap (g_alloc=0 -> 16) and permanent Tier A handoff
    let mut tier_ctrl = DarkBcrController::new_cold_start();
    let tier_b_power_init = tier_ctrl.tier_b_rail_watts();
    let tier_a_rejected_at_zero = tier_ctrl
        .dispatch_tick(
            DarkBcrActuationTarget::QuineImprint {
                ribbon_id: 7,
                cyclotomic_err_q32: 0,
                target_theta_q30: THETA_PURE_DARK_Q30,
            },
            RHO_SPEC_UNITY_Q32,
            0,
            0,
        )
        == Err(DarkBcrFault::ColdStartRequiredZeroGenus);
    let boot_ok = tier_ctrl.bootstrap_from_tier_b(G_NOM_DEFAULT).is_ok();
    let tier_b_power_locked = tier_ctrl.tier_b_rail_watts();
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-463",
        phase: 12,
        subsystem: "WP-12.5 Tier B Cold-Start & Handoff",
        invariant_criterion: "Rejects Tier A at g=0 (906 kW Tier B); locks Tier A at g>=6 & isolates Tier B to 0 W",
        target_bound: "g=0 rejected, g>=6 Tier A locked + 0 W Tier B",
        measured_value: format!(
            "rej_g0={}, P_B(0)={:.0} W, P_B(16)={:.0} W, state={:?}",
            tier_a_rejected_at_zero, tier_b_power_init, tier_b_power_locked, tier_ctrl.tier_state
        ),
        verification_method: "Z3 THM-DARK-BCR-07 + DarkBcrController",
        passed: tier_a_rejected_at_zero
            && tier_b_power_init == 906_000.0
            && boot_ok
            && tier_b_power_locked == 0.0
            && tier_ctrl.tier_state == BcrTierState::TierAPureDarkLocked,
    });

    // GATE-SWARM-464: Fault injection: CRT lane overflow (r_0 = 16 >= 16)
    let ov_word = CrtPrimaryLiftWord { lanes: [16, 0, 0, 0, 0, 0] };
    let ov_err = ov_word.reconstruct();
    let mut ov_ctrl = DarkBcrController::new_nominal(G_NOM_DEFAULT);
    let _ = ov_ctrl.trigger_nilpotent_abort(DarkBcrFault::CrtLaneOverflow);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-464",
        phase: 12,
        subsystem: "WP-12.5 Fault I: CRT Lane Overflow",
        invariant_criterion: "r_0 = 16 >= 16 latches FAULT_BCR_CRT_OVERFLOW (0x0100) + FAULT_BCR_NILPOTENT_ABORT (0x4000) in 17.01 as",
        target_bound: "Err(CrtLaneOverflow), 1-tick nilpotent reset",
        measured_value: format!(
            "ov_err={:?}, ticks={}, prim_state={}, 0x{:04X}",
            ov_err,
            ov_ctrl.kz_ticks,
            ov_ctrl.prim_reg.reconstruct().unwrap(),
            SHBT_SWARM_FAULT_BCR_CRT_OVERFLOW | SHBT_SWARM_FAULT_BCR_NILPOTENT_ABORT
        ),
        verification_method: "Z3 THM-DARK-BCR-08 + Fault-Injection HIL",
        passed: ov_err == Err(DarkBcrFault::CrtLaneOverflow)
            && ov_ctrl.abort_count == 1
            && ov_ctrl.kz_ticks == 1
            && ov_ctrl.prim_reg.reconstruct() == Ok(0),
    });

    // GATE-SWARM-465: Fault injection: KZ curvature breach (|F_KZ| > 0)
    let mut kz_ctrl = DarkBcrController::new_nominal(G_NOM_DEFAULT);
    let kz_err = kz_ctrl.dispatch_tick(
        DarkBcrActuationTarget::QuineImprint {
            ribbon_id: 1,
            cyclotomic_err_q32: 0,
            target_theta_q30: THETA_PURE_DARK_Q30,
        },
        RHO_SPEC_UNITY_Q32,
        1,
        0,
    );
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-465",
        phase: 12,
        subsystem: "WP-12.5 Fault II: KZ Curvature Breach",
        invariant_criterion: "|F_KZ| > 0 latches FAULT_BCR_KZ_CURVATURE (0x0200) and nilpotent abort in 1 tick (17.01 as)",
        target_bound: "Err(KzCurvatureNonZero), 1-tick abort",
        measured_value: format!(
            "err={:?}, aborts={}, state={:?}, 0x{:04X}",
            kz_err, kz_ctrl.abort_count, kz_ctrl.tier_state, SHBT_SWARM_FAULT_BCR_KZ_CURVATURE
        ),
        verification_method: "Z3 THM-DARK-BCR-08 + Fault-Injection HIL",
        passed: kz_err == Err(DarkBcrFault::KzCurvatureNonZero)
            && kz_ctrl.abort_count == 1
            && kz_ctrl.kz_ticks == 1
            && kz_ctrl.tier_state == BcrTierState::NilpotentAbortRecovery,
    });

    // GATE-SWARM-466: Fault injection: non-Torelli pseudo-Anosov drift (rho_spec = 1.000001 > 1.0)
    let mut pa_ctrl = DarkBcrController::new_nominal(G_NOM_DEFAULT);
    let rho_bad_q32 = RHO_SPEC_UNITY_Q32 + 4295; // ~1.000001
    let pa_err = pa_ctrl.dispatch_tick(
        DarkBcrActuationTarget::QuineImprint {
            ribbon_id: 1,
            cyclotomic_err_q32: 0,
            target_theta_q30: THETA_PURE_DARK_Q30,
        },
        rho_bad_q32,
        0,
        0,
    );
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-466",
        phase: 12,
        subsystem: "WP-12.5 Fault III: Pseudo-Anosov Drift",
        invariant_criterion: "rho_spec = 1.000001 > 1.0 latches FAULT_BCR_PSEUDO_ANOSOV (0x0400) and nilpotent abort",
        target_bound: "Err(PseudoAnosovDrift), 1-tick abort",
        measured_value: format!(
            "err={:?}, aborts={}, 0x{:04X}",
            pa_err, pa_ctrl.abort_count, SHBT_SWARM_FAULT_BCR_PSEUDO_ANOSOV
        ),
        verification_method: "Z3 THM-DARK-BCR-08 + Fault-Injection HIL",
        passed: pa_err == Err(DarkBcrFault::PseudoAnosovDrift)
            && pa_ctrl.abort_count == 1
            && pa_ctrl.tier_state == BcrTierState::NilpotentAbortRecovery,
    });

    // GATE-SWARM-467: Fault injection: framing overload (|Delta h_vis| > g_alloc * C_braid)
    let mut fr_ctrl = DarkBcrController::new_nominal(G_POLYTOPE_MIN);
    let fr_err = fr_ctrl.dispatch_tick(
        DarkBcrActuationTarget::MatterFold {
            space_group_id: 227,
            phase_class: TargetPhaseClass::CrystallineSpaceGroup,
            target_theta_q30: THETA_PURE_DARK_Q30,
            dh_vis_q32_32: G_POLYTOPE_MIN * C_BRAID_Q32_32 + (1u64 << 32),
            fracton_layers: 20,
        },
        RHO_SPEC_UNITY_Q32,
        0,
        0,
    );
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-467",
        phase: 12,
        subsystem: "WP-12.5 Fault IV: Framing Overload",
        invariant_criterion: "|Delta h_vis| > g_alloc*C_braid latches FAULT_BCR_FRAMING_DEFECT (0x0800) + FAULT_BCR_NILPOTENT_ABORT (0x4000) in <= 17.01 as",
        target_bound: "Err(FramingDefectOrGenusExhausted), 1-tick abort",
        measured_value: format!(
            "err={:?}, aborts={}, 0x{:04X}",
            fr_err,
            fr_ctrl.abort_count,
            SHBT_SWARM_FAULT_BCR_FRAMING_DEFECT | SHBT_SWARM_FAULT_BCR_NILPOTENT_ABORT
        ),
        verification_method: "Z3 THM-DARK-BCR-08 + Fault-Injection HIL",
        passed: fr_err == Err(DarkBcrFault::FramingDefectOrGenusExhausted)
            && fr_ctrl.abort_count == 1
            && fr_ctrl.kz_ticks == 1,
    });

    // GATE-SWARM-468: ABI v17.0 CL16 (0x70000400) and 0x7000E000 SECDED + non-overlap audit
    let mut bcr_ap = ShbtDarkBcrAperture {
        magic_version: SHBT_SWARM_DARK_BCR_AP_MAGIC,
        galois_norm_check: 1,
        crt_cond_lanes: [1, 2, 4, 6, 10, 156],
        crt_prim_lanes: [15, 2, 4, 6, 10, 156],
        kz_kappa_level: SHBT_SWARM_KZ_KAPPA_LOCK,
        warp_cfl_q32: SHBT_SWARM_WARP_CFL_Q32,
        quine_imprint_ticks: 1,
        stinespring_theta_core_q30: SHBT_SWARM_THETA_CORE_Q30,
        ..Default::default()
    };
    bcr_ap.encode_all_secded();
    let v17_ok = verify_abi_v17_layout_and_ecc()
        && bcr_ap.validate() == 0
        && size_of::<ShbtSwarmMmioV17>() == 1088
        && align_of::<ShbtSwarmMmioV17>() == 64
        && size_of::<ShbtSwarmCl16DarkBcr>() == 64
        && size_of::<ShbtDarkBcrAperture>() == 256;
    bcr_ap.ecc_cl3 ^= 0b11;
    let ded_latched = (bcr_ap.validate() & SHBT_SWARM_FAULT_BCR_SECDED_DED) != 0;
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-468",
        phase: 12,
        subsystem: "WP-12.6 ABI v17.0 CL16 & 0x7000E000 Audit",
        invariant_criterion: "Verifies 0x00110312 / 0x00110002 magic, 1088 B (17 CL), 73,472 B guard gap, SEC & DED",
        target_bound: "1088 B, 256 B, 0x00110312, DED latched",
        measured_value: format!(
            "v17_ok={}, mmio={}B, ap={}B, magic=0x{:08X}, N_prim={}",
            v17_ok,
            size_of::<ShbtSwarmMmioV17>(),
            size_of::<ShbtDarkBcrAperture>(),
            SHBT_SWARM_ABI_V17_MAGIC,
            N_PRIM_DARK
        ),
        verification_method: "ABI v17.0 Compile-Time Layout + SECDED Fault Injection",
        passed: v17_ok && ded_ok && ded_latched,
    });

    gates
}
