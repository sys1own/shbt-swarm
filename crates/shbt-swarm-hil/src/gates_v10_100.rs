//! `crates/shbt-swarm-hil/src/gates_v10_100.rs`
//! Release v10.100 / ABI v18.0 (`0x00120312`) Hardware-in-the-Loop Gates:
//! `GATE-SWARM-469` .. `GATE-SWARM-474` (Phase 6.4 Dark-BCR First-Principles Closures)
//! `GATE-SWARM-475` .. `GATE-SWARM-480` (Phase 6.3 Supervoid Synthesis First-Principles Closures)
//! `GATE-SWARM-481` .. `GATE-SWARM-488` (Phase 6.2 Dark-Warp / Courier First-Principles Closures)
//! `GATE-SWARM-489` .. `GATE-SWARM-492` (Cross-System Multi-Domain Arbiter & ABI v18.0 Closure).

use crate::GateAuditResult;
use shbt_swarm_bcr::{
    compute_morse_nucleation_floor_j, connes_frobenius_bch_counterterm,
    connes_frobenius_bch_residual, domain2_recoil_power_w, gradient_aware_genus,
    max_dtheta_dt_boot, pendry_reactive_power_floor_w, required_comm_genus,
    simulate_lindblad_brillouin_boot, verify_d5_spinor_vertex_convexity,
    verify_gauge_blind_ward_takahashi, MetricHoldAbortBallast, MultiLimbCrtPhase,
    SupervoidFault, COND_IDEMPOTENTS, DYNKIN_SLOTS_TOTAL, G_COMM_MIN_436_EBPS, G_MODE_D2,
    MODE_D2_VS_C, N_CONES_SHELL_MAX, PRIM_IDEMPOTENTS, R_BCR_346_COPIES_BPS,
    TAU_KZ_S, TIER_B_HOUSEKEEPING_W, TIER_B_SWEEP_S,
};
use shbt_swarm_cloner::void_baryon_unfolder::{
    audit_esw_retarded_no_signaling, brown_york_1au_dark_flux_w_m2, cheeger_percolation_rho_eff,
    P_VOID_LOITER_CANONICAL_W, RHO_DM_CANONICAL_KG_M3,
};
use shbt_swarm_courier::{
    adm_bulk_energy_j, audit_atomic_ramp_stepping, audit_capsule_tidal_safety,
    bulk_peak_shear_rate, kappa_ghy_first_principles, kp_zk_required_bcr_gain,
    simulate_corridor_branch, solve_invariant_ramjet_equilibrium, super_kdv_safe_capsule_radius_m,
    single_tick_bluesheet_growth, true_white_horizon_kappa_wh, CourierPowerMode, GhyBranch,
};
use shbt_swarm_foundry::supervoid_foundry::{
    audit_b_minus_l_stoich_ceiling, audit_shell_buckling, cattaneo_vernotte_shock_k,
    compact_cinf_waveguide, constellation_cone_count, mode_d2_wall_delta_m, mode_d2_yield_kg_s,
    raw_sech2_midpoint_overlap, reeb_wolf_relative_entropy_floor, sackur_tetrode_25k_over_r,
    ShellStructuralSupport, StoichMode, COMPACT_KERNEL_ALPHA_DEFAULT, LN_D_HORIZON_SCREEN,
    P_FR_DOCK_INTERLOCK_W, P_FR_KZ_MODULAR_W, R_EARTH_MEAN_M,
};
use shbt_swarm_logos::dark_os_kernel::CoInductiveMultiDomainArbiter;
use shbt_swarm_mar312x::DARK_ZPE_VOID_LOITER_W;
use shbt_swarm_mmio::{
    verify_abi_v18_layout_and_ecc, ShbtClosureSummaryCl17, ShbtPhysicsClosureApertureV18,
    ShbtSwarmMmioV18, SHBT_CLOSURE_APERTURE_MAGIC, SHBT_SWARM_ABI_V18_MAGIC,
    SHBT_DARK_ZPE_CH1_DM_POWER_W_NOMINAL, SHBT_V18_FAULT_SECDED_DED,
};
use shbt_swarm_omega::CosmologicalDmRelaxer;
use shbt_swarm_shield::{
    audit_peculiar_velocity_preboost, compute_msf_tilt_margin_mps, verify_visible_ppn_zero_aether,
    ChronologyFault,
};
use shbt_swarm_sim::galactic_multiphysics::{step_physics_closure_v10_100, LifecycleTrack};
use std::mem::{align_of, offset_of, size_of};

pub fn evaluate_v10_100_physics_closure_gates() -> Vec<GateAuditResult> {
    let mut gates = Vec::with_capacity(24);

    // =========================================================================
    // Phase 6.4 Dark-BCR First-Principles Closures (GATE-SWARM-469 .. 474)
    // =========================================================================

    // GATE-SWARM-469: Connes-Frobenius conformal-dilation-plus-Dyson BCH counter-term
    let h_max_tot = 1225.0 / 6.0;
    let t_mod = shbt_swarm_bcr::T_MOD_KZ_STEP;
    let ct = connes_frobenius_bch_counterterm(h_max_tot, t_mod);
    let bch_with_ct = connes_frobenius_bch_residual(h_max_tot, t_mod, true);
    let bch_no_ct = connes_frobenius_bch_residual(h_max_tot, t_mod, false);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-469",
        phase: 13,
        subsystem: "Phase 6.4 Dark-BCR Connes-Frobenius BCH",
        invariant_criterion: "Unitary conformal-dilation-plus-Dyson counter-term C_BCH nulls O(tau_KZ^2) [u_t, Y_dark] BCH residual (2.5252e-5 -> 0 <= 1e-120)",
        target_bound: "bch_ct <= 1e-120; raw in [2.52e-5, 2.53e-5]",
        measured_value: format!("t_mod={:.6e}, ct={:.5}, res_ct={:.1e}, raw={:.4e}", t_mod, ct, bch_with_ct, bch_no_ct),
        verification_method: "Z3 THM-DARK-BCR-09 + connes_frobenius_bch_residual",
        passed: (t_mod - 1.0 / (640.0 * core::f64::consts::PI)).abs() < 1e-15
            && bch_with_ct <= 1.0e-120
            && (bch_no_ct - 2.5252e-5).abs() < 1.0e-8,
    });

    // GATE-SWARM-470: 10-limb CRT continuous quantization & single-limb No-Go + dual CRT sums
    let limb1 = MultiLimbCrtPhase::<1>::from_continuous_phase_rad(1.234_567);
    let limb10 = MultiLimbCrtPhase::<10>::from_continuous_phase_rad(1.234_567);
    let cond_sum: u64 = COND_IDEMPOTENTS.iter().map(|&x| x as u64).sum();
    let prim_sum: u64 = PRIM_IDEMPOTENTS.iter().map(|&x| x as u64).sum();
    let beta_10 = limb10.bogoliubov_leakage_bound();
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-470",
        phase: 13,
        subsystem: "Phase 6.4 Dark-BCR 10-Limb CRT Quantization",
        invariant_criterion: "10-limb CRT achieves |beta_k|^2 <= 5.53e-129, rejects 1-limb continuous dispatch; dual CRT sums 1,450,681 & 8,704,081",
        target_bound: "|beta_10|^2 <= 5.53e-129, 1-limb rejected",
        measured_value: format!(
            "beta10={:.3e}, sum_c={}, sum_p={}",
            beta_10, cond_sum, prim_sum
        ),
        verification_method: "Z3 THM-DARK-BCR-09 + MultiLimbCrtPhase::<10>",
        passed: limb1.validate_for_continuous_field().is_err()
            && limb10.validate_for_continuous_field().is_ok()
            && beta_10 <= 5.53e-129
            && cond_sum == 1_450_681
            && prim_sum == 8_704_081,
    });

    // GATE-SWARM-471: D5 affine Weyl spinor convexity & Virasoro gradient-aware genus
    let (h_tot, v_so10) = verify_d5_spinor_vertex_convexity();
    let g_headroom = gradient_aware_genus(25.0);
    let g_lifted = gradient_aware_genus(26.0);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-471",
        phase: 13,
        subsystem: "Phase 6.4 Dark-BCR Weyl & Virasoro Genus",
        invariant_criterion: "D5 spinor vertices 312*omega_{4,5} maximize h=195 (h_tot=1225/6); dynamic lift above g=6 for dh_grad > 25.0129",
        target_bound: "h_tot=1225/6, v[3]=v[4]=195, g(26)>6",
        measured_value: format!(
            "h_tot={:.4}, v45={:.1}, g(25)={}, g(26)={}",
            h_tot, v_so10[3], g_headroom, g_lifted
        ),
        verification_method: "Z3 THM-DARK-BCR-10 + verify_d5_spinor_vertex_convexity",
        passed: (h_tot - (1225.0 / 6.0)).abs() < 1e-12
            && v_so10[3] == 195.0
            && v_so10[4] == 195.0
            && g_headroom == 6
            && g_lifted > 6,
    });

    // GATE-SWARM-472: Cold-start Morse nucleation floor & GKSL Brillouin sweep isolation
    let e_nuc = compute_morse_nucleation_floor_j(6);
    let e_pulse = TIER_B_HOUSEKEEPING_W * TIER_B_SWEEP_S;
    let dtheta_max = max_dtheta_dt_boot(TIER_B_SWEEP_S);
    let omega_kz_rad_s = (2.0 * core::f64::consts::PI) / TAU_KZ_S;
    let (_n_b, e_b_trans) = simulate_lindblad_brillouin_boot(TIER_B_SWEEP_S);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-472",
        phase: 13,
        subsystem: "Phase 6.4 Dark-BCR Cold-Start & Brillouin",
        invariant_criterion: "Morse nucleation floor 2.022e-14 J cleared by >2.4e9x (4.93e-5 J); sweep rate << omega_KZ; post-airbridge E_B <= 1e-10 J",
        target_bound: "E_pulse/E_nuc > 2.4e9, E_B <= 1e-10 J",
        measured_value: format!(
            "ratio={:.3e}x, dth={:.3e}, E_B={:.3e} J",
            e_pulse / e_nuc,
            dtheta_max,
            e_b_trans
        ),
        verification_method: "Z3 THM-DARK-BCR-11 + simulate_lindblad_brillouin_boot",
        passed: (e_nuc - 2.0217e-14).abs() / 2.0217e-14 < 1e-3
            && (e_pulse / e_nuc) > 2.4e9
            && dtheta_max < 2.1e10
            && dtheta_max < omega_kz_rad_s * 1.0e-6
            && e_b_trans <= 1.0e-10,
    });

    // GATE-SWARM-473: Gauge-blind Ward-Takahashi, Domain 2 recoil, & metric-hold ballast abort
    let (j_vis, g_src) = verify_gauge_blind_ward_takahashi(core::f64::consts::FRAC_PI_2, 1.0e20);
    let p_rec = domain2_recoil_power_w(16_406.59, 100.0, 0.10 * shbt_swarm_bcr::C_LIGHT_M_S);
    let uncomp = MetricHoldAbortBallast::execute_two_stage_metric_hold_abort(2.8634e24, 169.30, false);
    let comp = MetricHoldAbortBallast::execute_two_stage_metric_hold_abort(2.8634e24, 169.30, true).unwrap();
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-473",
        phase: 13,
        subsystem: "Phase 6.4 Dark-BCR WT Gravity & Abort Hold",
        invariant_criterion: "Zero visible EM current with universal G_munu coupling; Domain 2 P_rec = F.v; 2-stage ballast clamps |h_GW| <= 1e-120",
        target_bound: "J_vis == 0, |h_GW| <= 1e-120",
        measured_value: format!(
            "J_vis={:.1e}, P_rec={:.2e} W, h_GW={:.2e}",
            j_vis, p_rec, comp.max_gw_strain
        ),
        verification_method: "Z3 THM-DARK-BCR-12 + MetricHoldAbortBallast",
        passed: j_vis.abs() < 1e-30
            && g_src > 0.0
            && (p_rec - 482.35e12).abs() / 482.35e12 < 1e-3
            && uncomp.is_err()
            && comp.max_gw_strain <= 1.0e-120,
    });

    // GATE-SWARM-474: Communication genus floor g >= 87 & Pendry reversible KMS power floor
    let g_comm = required_comm_genus(R_BCR_346_COPIES_BPS);
    let p_react = pendry_reactive_power_floor_w(R_BCR_346_COPIES_BPS, DYNKIN_SLOTS_TOTAL as u32);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-474",
        phase: 13,
        subsystem: "Phase 6.4 Dark-BCR 436.69 Ebps KMS Floor",
        invariant_criterion: "436.69 Ebps (M=346 VOA) enforces g_comm >= 87 and reversible KMS reactive power floor >= 26,666.20 W",
        target_bound: "g_comm == 87, P_KMS >= 26,666.20 W",
        measured_value: format!("g_comm={}, P_KMS={:.2} W", g_comm, p_react),
        verification_method: "Z3 THM-DARK-BCR-12 + pendry_reactive_power_floor_w",
        passed: g_comm == G_COMM_MIN_436_EBPS
            && g_comm >= 87
            && p_react >= 26_666.20,
    });

    // =========================================================================
    // Phase 6.3 Supervoid Synthesis Closures (GATE-SWARM-475 .. 480)
    // =========================================================================

    // GATE-SWARM-475: Cheeger-Betti smooth percolation & Brown-York 1 AU dark flux
    let rho_100mpc = cheeger_percolation_rho_eff(38_688, -0.995, 100.0);
    let rho_starve = cheeger_percolation_rho_eff(1_557, -0.995, 100.0);
    let f_1au = brown_york_1au_dark_flux_w_m2((N_CONES_SHELL_MAX as f64) * 34.726e24);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-475",
        phase: 14,
        subsystem: "Phase 6.3 Supervoid Percolation & Brown-York",
        invariant_criterion: "Cheeger percolation locks g_hom=38,688=312x124 at 100 Mpc; Brown-York 1 AU flux in [2.83e8, 2.84e8] W/m^2",
        target_bound: "rho_eff==rho_DM(38688), F_1AU ~ 2.8374e8 W/m^2",
        measured_value: format!("rho={:.6e}, F_1AU={:.4e} W/m^2", rho_100mpc, f_1au),
        verification_method: "Z3 THM-VOID-SYNTH-09 + cheeger_percolation_rho_eff",
        passed: (rho_100mpc - RHO_DM_CANONICAL_KG_M3).abs() < 1e-40
            && rho_starve < 0.02 * RHO_DM_CANONICAL_KG_M3
            && f_1au >= 2.83e8
            && f_1au <= 2.84e8,
    });

    // GATE-SWARM-476: ESW retarded-correlation no-signaling
    let esw_causal = audit_esw_retarded_no_signaling(326.16, 13_800.0);
    let esw_superluminal_rejected = !audit_esw_retarded_no_signaling(326.16, 300.0);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-476",
        phase: 14,
        subsystem: "Phase 6.3 Supervoid ESW No-Signaling",
        invariant_criterion: "Eggeling-Schlingemann-Werner retarded J^-(x_B) ordering satisfied for t_cosmo > t_light, superluminal rejected",
        target_bound: "retarded ok, superluminal rejected",
        measured_value: format!("causal={}, superluminal_rej={}", esw_causal, esw_superluminal_rejected),
        verification_method: "Z3 THM-VOID-SYNTH-09 + audit_esw_retarded_no_signaling",
        passed: esw_causal && esw_superluminal_rejected,
    });

    // GATE-SWARM-477: Mode D2 (B-L) stoichiometric ceiling (Hybrid & Strict CPT Pair)
    let mdot_hyb = mode_d2_yield_kg_s(StoichMode::HybridCatalyticPair);
    let mdot_str = mode_d2_yield_kg_s(StoichMode::StrictCptPair);
    let unphys_rejected = audit_b_minus_l_stoich_ceiling(3.863_789e8, StoichMode::HybridCatalyticPair)
        == Err(SupervoidFault::BMinusLOrAdmDrift);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-477",
        phase: 14,
        subsystem: "Phase 6.3 Supervoid (B-L) Pair-Creation Cap",
        invariant_criterion: "Mode D2 yield clamps to 3.3227e8 kg/s (Hybrid) & 1.9319e8 kg/s (Strict); rejects 1:1 bosonic 3.8638e8 kg/s",
        target_bound: "Hyb=3.3227e8, Str=1.9319e8, 3.8638e8 rejected",
        measured_value: format!("Hyb={:.4e}, Str={:.4e}, rej={}", mdot_hyb, mdot_str, unphys_rejected),
        verification_method: "Z3 THM-VOID-SYNTH-10 + audit_b_minus_l_stoich_ceiling",
        passed: (mdot_hyb - 332_270_686.0).abs() / 332_270_686.0 < 1e-6
            && (mdot_str - 193_189_438.0).abs() / 193_189_438.0 < 1e-6
            && unphys_rejected,
    });

    // GATE-SWARM-478: Compact C^inf_c waveguide zero overlap & square/hex constellation counts
    let comp_overlap = compact_cinf_waveguide(2.0, COMPACT_KERNEL_ALPHA_DEFAULT);
    let raw_overlap = raw_sech2_midpoint_overlap(2.0);
    let d_eff = 2.0 * mode_d2_wall_delta_m();
    let n_sq = constellation_cone_count(R_EARTH_MEAN_M, d_eff, false);
    let n_hex = constellation_cone_count(R_EARTH_MEAN_M, d_eff, true);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-478",
        phase: 14,
        subsystem: "Phase 6.3 Supervoid Compact C^inf_c Kernel",
        invariant_criterion: "Compact C^inf_c (alpha=0.010) achieves exact 0.0 overlap at u=2 while preserving 2,297,906 sq / 2,653,394 hex cones",
        target_bound: "f_comp(2)==0.0, raw_sech2(2)>0.07, N_sq/N_hex exact",
        measured_value: format!(
            "comp={:.1}, raw={:.4}, sq={}, hex={}",
            comp_overlap, raw_overlap, n_sq, n_hex
        ),
        verification_method: "Z3 THM-VOID-SYNTH-11 + compact_cinf_waveguide",
        passed: comp_overlap == 0.0
            && raw_overlap > 0.07
            && n_sq == 2_297_906
            && n_hex == 2_653_394,
    });

    // GATE-SWARM-479: Mass-independent Zoelly thin-shell buckling across 6 classes
    let (r_dia, s_dia) = audit_shell_buckling(3_515.0, 1_050.0e9, 0.10, R_EARTH_MEAN_M, 0.20);
    let (r_fe, s_fe) = audit_shell_buckling(7_874.0, 211.0e9, 0.29, R_EARTH_MEAN_M, 1.0);
    let (_, s_si) = audit_shell_buckling(2_329.0, 165.0e9, 0.22, R_EARTH_MEAN_M, 0.20);
    let (_, s_sio2) = audit_shell_buckling(2_203.0, 73.0e9, 0.17, R_EARTH_MEAN_M, 0.20);
    let (_, s_al) = audit_shell_buckling(2_700.0, 70.0e9, 0.35, R_EARTH_MEAN_M, 0.20);
    let (_, s_bio) = audit_shell_buckling(1_100.0, 12.0e9, 0.35, R_EARTH_MEAN_M, 0.20);
    let dom2_mandated = [s_fe, s_si, s_sio2, s_al, s_bio]
        .iter()
        .all(|&s| s == ShellStructuralSupport::Domain2CounterSupportRequired);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-479",
        phase: 14,
        subsystem: "Phase 6.3 Supervoid Zoelly Shell Buckling",
        invariant_criterion: "Bare 12C passes (0.863 < 1) while 56Fe, 28Si, SiO2, 27Al, & Bio mandate Domain 2 radial counter-gravity",
        target_bound: "r_12C < 1, 5 non-diamond shells require Domain 2",
        measured_value: format!("r_C={:.3}, r_Fe={:.3}, dom2_all5={}", r_dia, r_fe, dom2_mandated),
        verification_method: "Z3 THM-VOID-SYNTH-11 + audit_shell_buckling",
        passed: r_dia < 1.0
            && (r_dia - 0.863).abs() < 0.02
            && s_dia == ShellStructuralSupport::SelfSupportingSolid
            && r_fe > 4.0
            && dom2_mandated,
    });

    // GATE-SWARM-480: Exact 25 K Sackur-Tetrode, Type II_1 Reeb-Wolf, CV shock & dual QI
    let st_c = sackur_tetrode_25k_over_r(12.0, 1, 1.0);
    let d_min = reeb_wolf_relative_entropy_floor(2.2316e59, LN_D_HORIZON_SCREEN);
    let dt_cv_fe = cattaneo_vernotte_shock_k(3.416e-6, 7_874.0, 5.238, 5_120.0);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-480",
        phase: 14,
        subsystem: "Phase 6.3 Supervoid Reeb-Wolf II_1 & Dual QI",
        invariant_criterion: "25 K ST + Type II_1 screen D_min <= 1.89e-126 nats, CV 56Fe jump <= 2.81e-14 K, tau_dock (56.37 YW) vs tau_KZ (6.49e44 W)",
        target_bound: "D_min <= 1.89e-126, dT_Fe <= 2.81e-14 K, dual QI ok",
        measured_value: format!(
            "ST_C={:.3}, D_min={:.2e}, dT_Fe={:.3e} K",
            st_c, d_min, dt_cv_fe
        ),
        verification_method: "Z3 THM-VOID-SYNTH-12 + Reeb-Wolf / Cattaneo-Vernotte",
        passed: st_c > 8.0
            && d_min <= 1.89e-126
            && dt_cv_fe <= 2.81e-14
            && P_FR_DOCK_INTERLOCK_W > 56.37e24
            && P_FR_KZ_MODULAR_W > 6.48e44,
    });

    // =========================================================================
    // Phase 6.2 Dark-Warp / Courier First-Principles Closures (481 .. 488)
    // =========================================================================

    // GATE-SWARM-481: Holographic GHY Branches B1/B2/B3 & bulk ADM scaling No-Go
    let k_b0 = kappa_ghy_first_principles(GhyBranch::B0LegacyV10);
    let k_b1 = kappa_ghy_first_principles(GhyBranch::B1DarkOnlyHLambda);
    let k_b2 = kappa_ghy_first_principles(GhyBranch::B2CanonicalScreenNsat);
    let b2_hor = simulate_corridor_branch(
        5,
        46.5e9,
        CourierPowerMode::RegimeIiiApexD2,
        GhyBranch::B2CanonicalScreenNsat,
    );
    let b3_hor = simulate_corridor_branch(
        5,
        46.5e9,
        CourierPowerMode::RegimeIiiApexD2,
        GhyBranch::B3StrictLinearK,
    );
    let e_adm = adm_bulk_energy_j(MODE_D2_VS_C, 3_724.657);
    let b1_rel_err = (k_b1 - k_b0).abs() / k_b0;
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-481",
        phase: 15,
        subsystem: "Phase 6.2 Dark-Warp Holographic GHY B1-B3",
        invariant_criterion: "GHY kappa matches B1 (-0.0016%), B2 (7.258e10 c, 234.02 d), B3 (4.082e10 c, 416.03 d); bulk ADM scaling flagged",
        target_bound: "|rel(B1)| < 1e-4, B2~7.258e10c, B3~4.082e10c",
        measured_value: format!(
            "B1={:.5e}, B2={:.4e}c/{:.2}d, B3={:.4e}c/{:.2}d, E_ADM={:.2e}",
            k_b1,
            b2_hor.peak_vs_c,
            b2_hor.flight_time_s / 86_400.0,
            b3_hor.peak_vs_c,
            b3_hor.flight_time_s / 86_400.0,
            e_adm
        ),
        verification_method: "Z3 THM-ZPE-WARP-13 + kappa_ghy_first_principles",
        passed: b1_rel_err < 1.0e-4
            && (k_b2 - 2.871_544_35e11).abs() / 2.871_544_35e11 < 1e-4
            && (b2_hor.peak_vs_c - 7.257_55e10).abs() / 7.257_55e10 < 1e-3
            && (b3_hor.peak_vs_c - 4.082_45e10).abs() / 4.082_45e10 < 1e-3
            && e_adm > 1.0e67,
    });

    // GATE-SWARM-482: True white-horizon surface gravity kappa_WH vs bulk shear
    let kappa_wh = true_white_horizon_kappa_wh(MODE_D2_VS_C, 3_724.657);
    let bulk_shear = bulk_peak_shear_rate(MODE_D2_VS_C, 3_724.657);
    let bs_growth = single_tick_bluesheet_growth(kappa_wh);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-482",
        phase: 15,
        subsystem: "Phase 6.2 Dark-Warp White-Horizon Kappa_WH",
        invariant_criterion: "True kappa_WH = 1.610e5 s^-1 separated from bulk shear 4.409e15 s^-1; 1-tick graviton growth 5.476e-12 < 1e-11",
        target_bound: "kappa_WH ~ 1.610e5, shear ~ 4.409e15, growth < 1e-11",
        measured_value: format!(
            "k_WH={:.4e} s^-1, shear={:.4e} s^-1, growth={:.4e}",
            kappa_wh, bulk_shear, bs_growth
        ),
        verification_method: "Z3 THM-ZPE-WARP-14 + true_white_horizon_kappa_wh",
        passed: (kappa_wh - 1.609_772e5).abs() / 1.609_772e5 < 1e-3
            && (bulk_shear - 4.409_171e15).abs() / 4.409_171e15 < 1e-3
            && bs_growth < 1.0e-11,
    });

    // GATE-SWARM-483: 3+1D KP/ZK ell=2,3 stabilization via Dark-BCR gain
    let kp_zk_gain = kp_zk_required_bcr_gain(MODE_D2_VS_C, 3_724.657);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-483",
        phase: 15,
        subsystem: "Phase 6.2 Dark-Warp 3+1D KP/ZK Suppression",
        invariant_criterion: "3+1D KP/ZK ell=2,3 transverse modes satisfy Im(omega_ell) < 0 for Dark-BCR gain >= 2.9394e15 s^-1",
        target_bound: "Gamma_BCR >= 2.9394e15 s^-1",
        measured_value: format!("Gamma_BCR={:.4e} s^-1 (tau_KZ={:.2e} s)", kp_zk_gain, TAU_KZ_S),
        verification_method: "Z3 THM-ZPE-WARP-14 + kp_zk_required_bcr_gain",
        passed: kp_zk_gain >= 2.9394e15,
    });

    // GATE-SWARM-484: Origin tidal gate: bare KdV (p=1) vs Super-KdV (p=4)
    let r_max_kdv = super_kdv_safe_capsule_radius_m(MODE_D2_VS_C, 3_724.657, 1);
    let r_max_skdv4 = super_kdv_safe_capsule_radius_m(MODE_D2_VS_C, 3_724.657, 4);
    let kdv_macro_rej = audit_capsule_tidal_safety(1.0, MODE_D2_VS_C, 3_724.657, 1).is_err();
    let skdv_macro_ok = audit_capsule_tidal_safety(4.0, MODE_D2_VS_C, 3_724.657, 4).is_ok();
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-484",
        phase: 15,
        subsystem: "Phase 6.2 Dark-Warp Super-KdV p=4 Tidal",
        invariant_criterion: "Bare KdV (p=1) limits to 0.192 A and rejects R_cap=1 m; Super-KdV (p=4) passes R_cap <= 4.414 m",
        target_bound: "p=1 R_max ~ 1.917e-11 m, p=4 R_max ~ 4.414 m",
        measured_value: format!(
            "R_p1={:.3e} m, R_p4={:.3} m, p1_rej={}, p4_ok={}",
            r_max_kdv, r_max_skdv4, kdv_macro_rej, skdv_macro_ok
        ),
        verification_method: "Z3 THM-ZPE-WARP-14 + super_kdv_safe_capsule_radius_m",
        passed: (r_max_kdv - 1.9173e-11).abs() / 1.9173e-11 < 1e-2
            && r_max_skdv4 > 4.0
            && (r_max_skdv4 - 4.4144).abs() < 0.05
            && kdv_macro_rej
            && skdv_macro_ok,
    });

    // GATE-SWARM-485: Dual-frame invariant ramjet equilibrium (Mode A-Baseline vs Mode A*)
    let mode_a_base = solve_invariant_ramjet_equilibrium(1, GhyBranch::B1DarkOnlyHLambda);
    let mode_a_star = solve_invariant_ramjet_equilibrium(1_000, GhyBranch::B1DarkOnlyHLambda);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-485",
        phase: 15,
        subsystem: "Phase 6.2 Dark-Warp Mode A-Base & Mode A*",
        invariant_criterion: "Observer-frame-invariant ramjet splits Mode A-Base (N_hom=1: 1.886e6 c, 16.00 h ext / 57.59 s cabin) from Mode A* (N_hom=1000: 9.125e8 c)",
        target_bound: "N=1 ~ 1.886e6 c; N=1000 ~ 9.125e8 c",
        measured_value: format!(
            "A_base={:.3e}c ({:.2}h/{:.2}s), A*={:.3e}c",
            mode_a_base.equilibrium_vs_c,
            mode_a_base.exterior_recharge_s / 3600.0,
            mode_a_base.cabin_recharge_s,
            mode_a_star.equilibrium_vs_c
        ),
        verification_method: "Z3 THM-ZPE-WARP-15 + solve_invariant_ramjet_equilibrium",
        passed: (mode_a_base.equilibrium_vs_c - 1.8858e6).abs() / 1.8858e6 < 1e-2
            && (mode_a_base.exterior_recharge_s / 3600.0 - 16.00).abs() < 0.05
            && (mode_a_base.cabin_recharge_s - 57.59).abs() < 0.05
            && (mode_a_star.equilibrium_vs_c - 9.1248e8).abs() / 9.1248e8 < 1e-2
            && mode_a_star.beats_legacy_config_c,
    });

    // GATE-SWARM-486: Visible PPN preferred-frame parameters alpha_1,2,3 == 0.0
    let (a1, a2, a3) = verify_visible_ppn_zero_aether();
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-486",
        phase: 15,
        subsystem: "Phase 6.2 Dark-Warp Visible PPN Zero Aether",
        invariant_criterion: "Exact visible PPN preferred-frame parameters vanish identically (alpha_1 = alpha_2 = alpha_3 == 0.0)",
        target_bound: "(0.0, 0.0, 0.0)",
        measured_value: format!("({:.1}, {:.1}, {:.1})", a1, a2, a3),
        verification_method: "Z3 THM-ZPE-WARP-16 + verify_visible_ppn_zero_aether",
        passed: a1 == 0.0 && a2 == 0.0 && a3 == 0.0,
    });

    // GATE-SWARM-487: Martel-Shapiro peculiar-velocity -v_pec pre-boost alignment
    let dv_margin = compute_msf_tilt_margin_mps(MODE_D2_VS_C);
    let preboost_ok = audit_peculiar_velocity_preboost(3_000.0, 1.0e-3, MODE_D2_VS_C).is_ok();
    let tilt_breach = audit_peculiar_velocity_preboost(3_000.0, 5.0e-3, MODE_D2_VS_C)
        == Err(ChronologyFault::FoliationTiltExceedsMargin);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-487",
        phase: 15,
        subsystem: "Phase 6.2 Dark-Warp MSF Peculiar Pre-Boost",
        invariant_criterion: "v_pec <= 3,000 km/s enforces MSF residual < 4.2129 mm/s (H^1 == 0); excessive tilt fault-latched",
        target_bound: "margin in (4.2e-3, 4.3e-3) m/s, excessive tilt rejected",
        measured_value: format!(
            "margin={:.4} mm/s, ok={}, tilt_rej={}",
            dv_margin * 1e3,
            preboost_ok,
            tilt_breach
        ),
        verification_method: "Z3 THM-ZPE-WARP-16 + audit_peculiar_velocity_preboost",
        passed: dv_margin > 4.2e-3
            && dv_margin < 4.3e-3
            && preboost_ok
            && tilt_breach,
    });

    // GATE-SWARM-488: Atomic single-handle minimum-jerk ramp & Dai-Freed cancellation
    let ramp = audit_atomic_ramp_stepping(6, G_MODE_D2, 232.952e-6);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-488",
        phase: 15,
        subsystem: "Phase 6.2 Dark-Warp Atomic Ramp & Dai-Freed",
        invariant_criterion: "232.952 us ramp yields dg_peak*tau_KZ = 1.0114e-4 <= 1.02e-4, eta_APS==0, Q_decel==0, |beta_step|^2 <= 1e-120",
        target_bound: "dg_tick <= 1.02e-4, log10(beta^2) <= -120, eta_APS==0",
        measured_value: format!(
            "dg_tick={:.4e}, dt={:.2} fs, log10b={:.1e}",
            ramp.dg_peak_per_tick,
            ramp.dt_min_handle_s * 1e15,
            ramp.log10_step_bogoliubov
        ),
        verification_method: "Z3 THM-ZPE-WARP-16 + audit_atomic_ramp_stepping",
        passed: ramp.atomic_single_handle
            && ramp.dg_peak_per_tick <= 1.02e-4
            && (ramp.dg_peak_per_tick - 1.0114e-4).abs() / 1.0114e-4 < 1e-3
            && ramp.eta_aps_mod1 == 0.0
            && ramp.q_decel_w == 0.0
            && ramp.log10_step_bogoliubov <= -120.0,
    });

    // =========================================================================
    // Cross-System Multi-Domain Arbiter & ABI v18.0 Closure (489 .. 492)
    // =========================================================================

    // GATE-SWARM-489: Co-Inductive Multi-Domain Genus Arbiter across 2,297,906 constellation cones
    let n_sq_u64 = N_CONES_SHELL_MAX as u64;
    let arb = CoInductiveMultiDomainArbiter::allocate(
        [16 * n_sq_u64, 16 * n_sq_u64, G_MODE_D2 * n_sq_u64, 38_688 * n_sq_u64, 87 * n_sq_u64],
        [204.167, 100.0, 2.8217e10, 10.0, 100.0],
    )
    .unwrap();
    let arb_under_rej =
        CoInductiveMultiDomainArbiter::allocate([5, 6, 6, 38_688, 87], [10.0; 5]).is_err();
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-489",
        phase: 15,
        subsystem: "Cross-System Arbiter Constellation Pool",
        invariant_criterion: "Unified 5-domain genus pool handles 1.6976e15 handles (585,114,472 CRT banks) with sum Delta_fr == 0",
        target_bound: "g_tot=1,697,627,719,844,472, d_fr==0",
        measured_value: format!(
            "g_tot={}, banks={}, d_fr={:.1}",
            arb.total_genus, arb.crt_bank_high_watermark, arb.additive_framing_defect
        ),
        verification_method: "Z3 THM-CROSS-ARB-01 + CoInductiveMultiDomainArbiter",
        passed: arb.total_genus == 1_697_627_719_844_472
            && arb.crt_bank_high_watermark == 585_114_472
            && arb.additive_framing_defect == 0.0
            && arb_under_rej,
    });

    // GATE-SWARM-490: Pure-dark exponential Logos vs visible baryonic linear Void lifecycle tracks
    let rep_dark =
        step_physics_closure_v10_100(N_CONES_SHELL_MAX, LifecycleTrack::PureDarkExponentialLogos);
    let rep_vis =
        step_physics_closure_v10_100(N_CONES_SHELL_MAX, LifecycleTrack::VisibleBaryonicLinearVoid);
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-490",
        phase: 15,
        subsystem: "Cross-System Arbiter Two-Track Lifecycle",
        invariant_criterion: "Enforces strict separation between PureDarkExponentialLogos and VisibleBaryonicLinearVoid synthesis tracks",
        target_bound: "both tracks valid & non-conflated",
        measured_value: format!(
            "dark_ok={}, vis_ok={}, track_sep={}",
            rep_dark.passed,
            rep_vis.passed,
            rep_dark.lifecycle_track != rep_vis.lifecycle_track
        ),
        verification_method: "THM-CROSS-ARB-02 + step_physics_closure_v10_100",
        passed: rep_dark.passed
            && rep_vis.passed
            && rep_dark.lifecycle_track != rep_vis.lifecycle_track
            && rep_dark.abi_v18_fault_mask == 0
            && rep_vis.abi_v18_fault_mask == 0,
    });

    // GATE-SWARM-491: Canonical Planck ambient DM density & 187.79 MW loiter power cross-crate lock
    let dm_relaxer = CosmologicalDmRelaxer::new();
    let dm_unified = (RHO_DM_CANONICAL_KG_M3 - 2.218_542_342_6e-27).abs() < 1.0e-35
        && P_VOID_LOITER_CANONICAL_W == 187_793_131.0
        && SHBT_DARK_ZPE_CH1_DM_POWER_W_NOMINAL == 187_793_131
        && DARK_ZPE_VOID_LOITER_W == 187_793_131
        && dm_relaxer.ship_void_loiter_w == 187_793_131;
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-491",
        phase: 15,
        subsystem: "Cross-System Canonical Cosmology Lock",
        invariant_criterion: "Canonical rho_DM,0 = 2.218542e-27 kg/m^3 & 0.10c loiter = 187,793,131 W unified across cloner/mmio/mar312x/omega",
        target_bound: "rho=2.218542e-27, P_loiter=187793131 W",
        measured_value: format!(
            "rho={:.6e}, P_loiter={} W",
            RHO_DM_CANONICAL_KG_M3, dm_relaxer.ship_void_loiter_w
        ),
        verification_method: "Z3 THM-CROSS-ARB-02 + Cross-Crate Constant Lock",
        passed: dm_unified,
    });

    // GATE-SWARM-492: ABI v18.0 (0x00120312) MMIO layout, 0x7000F000 SECDED, & 69,376 B SRAM guard gap
    let mut ap18 = ShbtPhysicsClosureApertureV18::new_nominal();
    let ap_clean = ap18.validate() == 0;
    ap18.cl2_secded_ecc ^= 0b11;
    let ap_ded = (ap18.validate() & SHBT_V18_FAULT_SECDED_DED) != 0;
    let layout_v18 = verify_abi_v18_layout_and_ecc()
        && size_of::<ShbtClosureSummaryCl17>() == 64
        && align_of::<ShbtClosureSummaryCl17>() == 64
        && offset_of!(ShbtClosureSummaryCl17, secded_ecc_crc32) == 0x3C
        && size_of::<ShbtSwarmMmioV18>() == 1_152
        && align_of::<ShbtSwarmMmioV18>() == 64
        && offset_of!(ShbtSwarmMmioV18, cl17) == 0x0440
        && size_of::<ShbtPhysicsClosureApertureV18>() == 256
        && align_of::<ShbtPhysicsClosureApertureV18>() == 64
        && SHBT_SWARM_ABI_V18_MAGIC == 0x0012_0312
        && SHBT_CLOSURE_APERTURE_MAGIC == 0x0012_0001;
    gates.push(GateAuditResult {
        gate_id: "GATE-SWARM-492",
        phase: 15,
        subsystem: "ABI v18.0 CL17 & 0x7000F000 Audit",
        invariant_criterion: "Verifies 0x00120312 / 0x00120001, 1152 B (18 CL), CL17=64 B, 0x7000F000=256 B, 69,376 B SRAM guard gap, SECDED",
        target_bound: "1152 B, 256 B, gap=69376 B, DED latched",
        measured_value: format!(
            "v18_ok={}, mmio={}B, ap={}B, gap={}B",
            layout_v18 && ap_clean && ap_ded,
            size_of::<ShbtSwarmMmioV18>(),
            size_of::<ShbtPhysicsClosureApertureV18>(),
            0x7002_0000usize - (0x7000_F000usize + 256)
        ),
        verification_method: "ABI v18.0 Compile-Time Layout + SECDED Fault Injection",
        passed: layout_v18 && ap_clean && ap_ded,
    });

    gates
}
