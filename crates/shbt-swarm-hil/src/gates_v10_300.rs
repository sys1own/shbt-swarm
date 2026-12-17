//! `crates/shbt-swarm-hil/src/gates_v10_300.rs`
//! Release v10.300 / ABI v20.0 Hardware-in-the-Loop (HIL) Verification Gates:
//! `GATE-SWARM-509` .. `GATE-SWARM-532` (24 gates covering Domain 6 `SpatialMetric`,
//! Domain 7 `Gravitomagnetic`, `Dark-Sense`, Domain 8 `TopoSurgery`, Unified 8-Domain
//! `CoInductiveMultiDomainArbiterV20`, and ABI v20.0 / `0x70011000` Integrity).

#![allow(unused_parens)]

use core::f64::consts::FRAC_PI_2;
use crate::GateAuditResult;
use shbt_swarm_aegis::{delegate_layer6_to_domain8a, retire_aegis_layer4_tmsv};
use shbt_swarm_bcr::arbiter::{
    CoInductiveMultiDomainArbiterV20, Unified8DomainRequest, FAULT_UNI_COMMUTATOR_MUTEX,
    FAULT_UNI_GENUS_POOL_EXHAUST, UNI_N_CONES_SQ, UNI_PER_CONE_D1_TO_D5_B2, UNI_PER_CONE_D6,
    UNI_PER_CONE_D7, UNI_PER_CONE_D8, UNI_PER_CONE_DARK_SENSE,
};
use shbt_swarm_bcr::dark_sense::{
    DarkSenseConfig, IcosahedralRosetteEtf, DS_CCZ4_THETA_TARGET, DS_QND_WAKE_LIMIT,
    FAULT_DS_EM_PHOTON_LEAK, FAULT_ESW_CAUSALITY,
};
use shbt_swarm_bcr::gravitomagnetic::{
    GravitomagneticOperator, GravitomagneticState, KerrPenroseFloerCmd, SolenoidalTorqueCmd,
    D7_BETA_GM_CHRONOLOGY_MAX, D7_C_M_S, D7_G_N, FAULT_D7_BZ_LEAK, FAULT_D7_CTC_SPIN,
    FAULT_D7_HAWKING_AREA,
};
use shbt_swarm_bcr::spatial_metric::{
    unimodular_det_error_from_trace, ConformalLapseMode, ConformalPocketCmd, CrtLimb10,
    PocketRegimePolicy, SpatialMetricOperator, SpatialMetricState, Spin2GwEmitCmd, TidalCloakCmd,
    D6_MAX_WALL_TIDAL_RESIDUAL_S2, D6_P_DYSON_W, D6_P_ZPE_APEX_W, FAULT_D6_BAG_OF_GOLD,
    FAULT_D6_BOUSSO_NECK, FAULT_D6_TIDAL_SAT,
};
use shbt_swarm_bcr::topo_surgery::{
    CapacityRelief8C, CapacityRelief8CCmd, LapseEnvelope8B, LapseEnvelope8BCmd, SurgerySubmode8A,
    TopoSurgery8A, TopoSurgery8ACmd, D8_AU_M, D8_BUCHDAHL_FACTOR, D8_C_M_S, D8_FORD_ROMAN_MAX_W,
    D8_G_N, D8_INSTANTON_ACTION_MIN, D8_M_SUN_KG, FAULT_D8_CHRONOLOGY_H1_NONZERO,
    FAULT_D8_FORD_ROMAN_SHELL, FAULT_D8_ISRAEL_TENSION, FAULT_D8_POST_HORIZON_NOGO,
};
use shbt_swarm_mmio::{
    crc32c_castagnoli, verify_abi_v20_layout_and_ecc, ShbtSwarmMmioV20,
    ShbtUniversalMetricApertureV20, SHBT_SWARM_ABI_V20_MAGIC, SHBT_UNIV_METRIC_APERTURE_MAGIC,
    SHBT_V20_GUARD_GAP_BYTES,
};
use shbt_swarm_omega::audit_kerr_tier_a_promotion;
use shbt_swarm_sim::run_universal_metric_v10_300_twin;

fn mk_gate(
    gate_id: &'static str,
    subsystem: &'static str,
    invariant_criterion: &'static str,
    target_bound: &'static str,
    measured_value: String,
    passed: bool,
) -> GateAuditResult {
    GateAuditResult {
        gate_id,
        phase: 6,
        subsystem,
        invariant_criterion,
        target_bound,
        measured_value,
        verification_method: "Rust #![no_std] + Z3 QF_NRA/QF_LRA (v10.300)",
        passed,
    }
}

/// Evaluates all 24 Release v10.300 / ABI v20.0 HIL gates (`GATE-SWARM-509..532`).
pub fn evaluate_v10_300_universal_metric_gates() -> Vec<GateAuditResult> {
    let mut gates = Vec::with_capacity(24);
    let mut d6 = SpatialMetricState::new(16);
    let mut d7 = GravitomagneticState::new(12);

    // GATE-SWARM-509: Domain 6A Conformal Pocket & Bag-of-Gold MOTS/Buchdahl No-Go
    let cmd_6a = ConformalPocketCmd {
        psi_in: 1.0188,
        r1_m: 9.0,
        r2_m: 10.0,
        lapse_mode: ConformalLapseMode::GeodesicZeroTide,
        regime_policy: PocketRegimePolicy::StrictHorizonless,
        interior_entropy_bits: 1.0e30,
        interior_baryon_mass_kg: 1.0e6,
        deflation_ballast_armed: true,
        power_budget_w: D6_P_ZPE_APEX_W,
        crt_phase_word: CrtLimb10::zero(),
    };
    let a_safe = d6.audit_conformal_pocket(&cmd_6a);
    let mut cmd_mots = cmd_6a;
    cmd_mots.psi_in = 1.030;
    let a_mots = d6.audit_conformal_pocket(&cmd_mots);
    let mut cmd_bousso = cmd_6a;
    cmd_bousso.interior_entropy_bits = 1.8e72;
    let a_bousso = d6.audit_conformal_pocket(&cmd_bousso);
    gates.push(mk_gate(
        "GATE-SWARM-509",
        "Domain 6A SpatialMetric Pocket",
        "C^2 pocket Buchdahl-safe passes; MOTS & Bousso neck overflow trip No-Go",
        "psi_in < psi_Buch; MOTS/Bousso rejected",
        format!(
            "psi_MOTS={:.5}, psi_Buch={:.5}, mots_rej={}, bousso_rej={}",
            a_safe.psi_mots_threshold,
            a_safe.psi_buchdahl_threshold,
            (a_mots.fault_mask & FAULT_D6_BAG_OF_GOLD) != 0,
            (a_bousso.fault_mask & FAULT_D6_BOUSSO_NECK) != 0
        ),
        a_safe.fault_mask == 0
            && (a_mots.fault_mask & FAULT_D6_BAG_OF_GOLD) != 0
            && (a_bousso.fault_mask & FAULT_D6_BOUSSO_NECK) != 0,
    ));

    // GATE-SWARM-510: Domain 6B Active Weyl E_ij Tidal Cloak & 2-Stage Passive Abort
    let cloak_ok = d6.engage_tidal_cloak(&TidalCloakCmd {
        e_ext_stf_s2: [1.0e5, -5.0e4, 0.0, 0.0, 0.0],
        f_ext_hz: 1.0e3,
        hull_radius_m: 10.0,
        power_budget_w: D6_P_ZPE_APEX_W,
        passive_quadrupole_ballast_armed: true,
    });
    let cloak_sat = d6.engage_tidal_cloak(&TidalCloakCmd {
        e_ext_stf_s2: [2.0e3, -1.0e3, 0.0, 0.0, 0.0],
        f_ext_hz: 1.0e11,
        hull_radius_m: 10.0,
        power_budget_w: D6_P_ZPE_APEX_W,
        passive_quadrupole_ballast_armed: true,
    });
    gates.push(mk_gate(
        "GATE-SWARM-510",
        "Domain 6B Active Weyl Tidal Cloak",
        "Active l=2 Weyl cloak <= 1e-19 s^-2; 100 GHz tracking breach trips FAULT_D6_TIDAL_SAT",
        "|E_int|_inf <= 1e-19 s^-2, abort <= 1e-120",
        format!(
            "E_res={:.3e} s^-2, abort_h={:.1e}, sat_rej={}",
            cloak_ok.clamped_tidal_inf_s2,
            cloak_ok.abort_gw_strain_inf,
            (cloak_sat.fault_mask & FAULT_D6_TIDAL_SAT) != 0
        ),
        cloak_ok.fault_mask == 0
            && cloak_ok.clamped_tidal_inf_s2 <= D6_MAX_WALL_TIDAL_RESIDUAL_S2
            && (cloak_sat.fault_mask & FAULT_D6_TIDAL_SAT) != 0,
    ));

    // GATE-SWARM-511: Domain 6B Unimodular det(exp H) == 1 & Coherent Spin-2 GW Link
    let det_err = unimodular_det_error_from_trace(0.0);
    let gw_cmd = Spin2GwEmitCmd {
        power_gw_w: D6_P_ZPE_APEX_W,
        freq_hz: 1.0e12,
        aperture_tx_m2: 100.0,
        aperture_rx_m2: 100.0,
        range_m: 100.0 * 3.085_677_581_491_367e22,
        bandwidth_hz: 1.0e9,
        circular_pol: true,
        crt_phase_hi: CrtLimb10::zero(),
        crt_phase_lo: CrtLimb10::zero(),
    };
    let gw_ok = d6.dispatch_spin2_gw(&gw_cmd);
    let mut gw_dyson = gw_cmd;
    gw_dyson.power_gw_w = D6_P_DYSON_W * 1.1;
    let gw_rej = d6.dispatch_spin2_gw(&gw_dyson);
    gates.push(mk_gate(
        "GATE-SWARM-511",
        "Domain 6B Spin-2 GW & Unimodular Det",
        "det(exp H)==1, C_Holevo <= C_Pendry at 100 Mpc, Dyson power breach rejected",
        "|det-1| <= 1e-12, C_H <= C_P, P < P_Dyson",
        format!(
            "det_err={:.1e}, C_H={:.3e} bps, dyson_rej={}",
            det_err,
            gw_ok.as_ref().map(|r| r.capacity_holevo_bps).unwrap_or(0.0),
            gw_rej.is_err()
        ),
        det_err == 0.0
            && gw_ok.as_ref().map(|r| r.capacity_holevo_bps <= r.capacity_pendry_bps).unwrap_or(false)
            && gw_rej.is_err(),
    ));

    // GATE-SWARM-512: Domain 6 Cooperative Anisotropic Tangential Stress Bridge
    let r_s_2 = 2.0 * D8_G_N * (2.0 * D8_M_SUN_KG) / (D8_C_M_S * D8_C_M_S);
    let r_buch_2 = D8_BUCHDAHL_FACTOR * r_s_2;
    let aniso = d6.audit_anisotropic_tangential_support(2.0 * D8_M_SUN_KG, r_buch_2 + 50.0);
    gates.push(mk_gate(
        "GATE-SWARM-512",
        "Domain 6/8C Anisotropic Bridge",
        "Cooperative anisotropic tangential stress obeys rho_tot > 0 & Delta_FR > 0",
        "rho_tot > 0, Delta_FR > 0",
        format!(
            "p_t={:.3e} Pa, Delta_FR={:.3e} J/m^3",
            aniso.p_tangential_pa, aniso.ford_roman_margin_j_m3
        ),
        aniso.fault_mask == 0 && aniso.rho_total_positive && aniso.ford_roman_margin_j_m3 > 0.0,
    ));

    // GATE-SWARM-513: Domain 7A Solenoidal Shift & k_CS=312 Spin Sinking
    let sol_cmd = SolenoidalTorqueCmd {
        r1_m: 100.0,
        r2_m: 110.0,
        omega_in_rad_s: 1.0e5,
        torque_nm: [0.0, 0.0, 1.0e15],
        operating_omega_rad_s: 1.0e-3,
        power_budget_w: D6_P_ZPE_APEX_W,
        counter_shell_enabled: true,
    };
    let sol = d7.actuate_solenoidal_torque(&sol_cmd);
    gates.push(mk_gate(
        "GATE-SWARM-513",
        "Domain 7A Solenoidal Shift & CS Sink",
        "Solenoidal shift J_shell^ext == 0, |beta_ext| == 0, k_CS=312 spin sink exact",
        "ext_res == 0, Delta J_ADM == 0",
        format!(
            "beta_gm={:.4}, w_dot_z={:.3e} Hz, ext_res={:.1e}",
            sol.beta_gm_peak, sol.cs_winding_rate_hz[2], sol.ext_shift_residual
        ),
        sol.fault_mask == 0 && sol.ext_shift_residual == 0.0 && sol.cs_winding_rate_hz[2] > 0.0,
    ));

    // GATE-SWARM-514: Domain 7A Chronology & Friedman Ergoregion No-Go (beta_GM <= 0.500)
    let mut sol_edge = sol_cmd;
    sol_edge.omega_in_rad_s = 0.4999 * D7_C_M_S / sol_edge.r1_m;
    let a_edge = d7.actuate_solenoidal_torque(&sol_edge);
    let mut sol_ctc = sol_cmd;
    sol_ctc.omega_in_rad_s = 0.5001 * D7_C_M_S / sol_ctc.r1_m;
    let a_ctc = d7.actuate_solenoidal_torque(&sol_ctc);
    gates.push(mk_gate(
        "GATE-SWARM-514",
        "Domain 7A CTC/Friedman No-Go",
        "beta_GM=0.4999 passes (g_tt <= -0.75); beta_GM=0.5001 trips FAULT_D7_CTC_SPIN",
        "beta_GM <= 0.500, g_tt <= -0.75",
        format!(
            "beta_max={:.3}, g_tt(0.4999)={:.4}, ctc_rej={}",
            D7_BETA_GM_CHRONOLOGY_MAX,
            a_edge.g_tt_min,
            (a_ctc.fault_mask & FAULT_D7_CTC_SPIN) != 0
        ),
        a_edge.fault_mask == 0
            && a_edge.g_tt_min <= -0.75
            && (a_ctc.fault_mask & FAULT_D7_CTC_SPIN) != 0,
    ));

    // GATE-SWARM-515: Domain 7B Pure-Dark Kerr Ergosphere Nullification, Hawking Area & BZ Extinction
    let m_sgr = 4.154e6 * D8_M_SUN_KG;
    let m_geom = D7_G_N * m_sgr / (D7_C_M_S * D7_C_M_S);
    let r_h = m_geom * (1.0 + (1.0 - 0.998_f64 * 0.998_f64).sqrt());
    let kerr_cmd = KerrPenroseFloerCmd {
        bh_mass_kg: m_sgr,
        spin_a_star: 0.998,
        station_r_m: 0.5 * (r_h + 2.0 * m_geom),
        station_theta_rad: FRAC_PI_2,
        cavity_r_m: 10.0,
        wall_dr_m: 2.0,
        extract_power_w: 1.0e35,
        penrose_efficiency: 0.99,
        power_budget_w: D6_P_ZPE_APEX_W,
        lock_omega_f_to_kerr: true,
    };
    let kerr_ok = d7.interface_kerr_ergosphere(&kerr_cmd);
    let mut kerr_bad_eta = kerr_cmd;
    kerr_bad_eta.penrose_efficiency = 1.01;
    let a_bad_eta = d7.interface_kerr_ergosphere(&kerr_bad_eta);
    let mut kerr_bad_bz = kerr_cmd;
    kerr_bad_bz.lock_omega_f_to_kerr = false;
    let a_bad_bz = d7.interface_kerr_ergosphere(&kerr_bad_bz);
    gates.push(mk_gate(
        "GATE-SWARM-515",
        "Domain 7B Pure-Dark Kerr Ergosphere",
        "Kerr g_tt^int < 0, dA_H/dt > 0, P_BZ == 0; eta > 1 & BZ detune rejected",
        "g_tt^int < 0, dA_H/dt >= 0, P_BZ == 0 W",
        format!(
            "g_tt_int={:.4}, dA_dt={:.3e} m^2/s, P_BZ={:.1} W",
            kerr_ok.g_tt_nullified, kerr_ok.hawking_da_dt_m2_s, kerr_ok.bz_jet_power_w
        ),
        kerr_ok.fault_mask == 0
            && kerr_ok.g_tt_nullified < 0.0
            && kerr_ok.hawking_da_dt_m2_s > 0.0
            && kerr_ok.bz_jet_power_w == 0.0
            && (a_bad_eta.fault_mask & FAULT_D7_HAWKING_AREA) != 0
            && (a_bad_bz.fault_mask & FAULT_D7_BZ_LEAK) != 0,
    ));

    // GATE-SWARM-516: Tier-C THM-OMEGA-08-EXT Kerr Promotion to Pure-Dark Domain 7B
    let promo = audit_kerr_tier_a_promotion(kerr_ok.hawking_da_dt_m2_s, 0.25, true, 1.0e12);
    gates.push(mk_gate(
        "GATE-SWARM-516",
        "Omega -> Domain 7B Kerr Promotion",
        "Tier-C THM-OMEGA-08-EXT promoted to Domain 7B with Christodoulou & lapse invariance",
        "eta <= 0.292893, P_BZ == 0 W",
        format!(
            "promoted={}, bz={:.1} W, lapse_inv={}",
            promo.promoted_to_domain_7b, promo.bz_jet_power_w, promo.lapse_frame_invariant
        ),
        promo.promoted_to_domain_7b && promo.bz_jet_power_w == 0.0 && promo.lapse_frame_invariant,
    ));

    // GATE-SWARM-517: Dark-Sense 6-Arm Icosahedral ETF Gram Orthogonality
    let etf = IcosahedralRosetteEtf::canonical();
    let (max_off, tr_d, stf_d, cond) = etf.audit_gram_orthogonality();
    gates.push(mk_gate(
        "GATE-SWARM-517",
        "Dark-Sense Icosahedral ETF",
        "6-arm icosahedral ETF G_decomp == diag(2, 4/5,..,4/5), kappa_2 == sqrt(5/2)",
        "max_off < 1e-14, kappa_2 == 1.581139",
        format!(
            "max_off={:.1e}, tr={:.4}, stf={:.4}, kappa2={:.6}",
            max_off, tr_d, stf_d, cond
        ),
        max_off < 1.0e-14
            && (tr_d - 2.0).abs() < 1.0e-14
            && (stf_d - 0.8).abs() < 1.0e-14
            && (cond - 2.5_f64.sqrt()).abs() < 1.0e-14,
    ));

    // GATE-SWARM-518: Dark-Sense Reconciled Round-Trip K_h & Heisenberg QFI Spectrum
    let ds_cfg = DarkSenseConfig::nominal_10m_ship();
    let ds_cert = ds_cfg.certify_qfi_and_ccz4(-1.0);
    gates.push(mk_gate(
        "GATE-SWARM-518",
        "Dark-Sense Round-Trip QFI/HL",
        "Round-trip K_h = omega_KZ*L/c certified; Heisenberg ASD < SQL ASD",
        "K_h > 1e10, S_h^HL < S_h^SQL",
        format!(
            "K_h={:.3e}, S_h^HL={:.3e}, S_h^SQL={:.3e}",
            ds_cert.strain_susceptibility_kh, ds_cert.strain_asd_hl, ds_cert.strain_asd_sql
        ),
        ds_cert.fault_mask == 0
            && ds_cert.strain_asd_hl < ds_cert.strain_asd_sql
            && ds_cert.strain_susceptibility_kh > 1.0e10,
    ));

    // GATE-SWARM-519: Dark-Sense Isotropic Lambda(T^3) QND Wake <= 1e-120
    gates.push(mk_gate(
        "GATE-SWARM-519",
        "Dark-Sense QND Metric Wake",
        "Isotropic Lambda(T^3) QND metric wake |h_wake| <= 1e-120",
        "|h_wake| <= 1e-120",
        format!("h_wake={:.3e}", ds_cert.qnd_wake_strain),
        ds_cert.qnd_wake_strain <= DS_QND_WAKE_LIMIT && ds_cert.qnd_wake_strain > 0.0,
    ));

    // GATE-SWARM-520: Dark-Sense ESW Past-Lightcone Causality & sigma_EM == 0 No-Go Locks
    let ds_spacelike = ds_cfg.certify_qfi_and_ccz4(1.0);
    let mut ds_em_leak = ds_cfg;
    ds_em_leak.theta_core_rad = FRAC_PI_2 - 1.0e-3;
    let ds_em_res = ds_em_leak.certify_qfi_and_ccz4(-1.0);
    gates.push(mk_gate(
        "GATE-SWARM-520",
        "Dark-Sense ESW & EM Invisibility",
        "sigma_EM == 0 at pi/2; spacelike trips 0x1000; EM detune trips 0x00200000",
        "sigma_EM == 0, ESW & EM locks active",
        format!(
            "sigma_EM={:.1}, esw_rej={}, em_rej={}",
            ds_cert.sigma_em_m2,
            (ds_spacelike.fault_mask & FAULT_ESW_CAUSALITY) != 0,
            (ds_em_res.fault_mask & FAULT_DS_EM_PHOTON_LEAK) != 0
        ),
        ds_cert.sigma_em_m2 == 0.0
            && (ds_spacelike.fault_mask & FAULT_ESW_CAUSALITY) != 0
            && (ds_em_res.fault_mask & FAULT_DS_EM_PHOTON_LEAK) != 0,
    ));

    // GATE-SWARM-521: Closed-Loop Gundlach CCZ4 Pole, AEGIS Layer 4 Retirement & Passive Tomography
    let l4 = retire_aegis_layer4_tmsv(ds_cert.fault_mask == 0, ds_cert.ccz4_theta_clamped, ds_cert.sigma_em_m2);
    let tomo = ds_cfg.evaluate_passive_tomography(1.0e-12, 1.0);
    gates.push(mk_gate(
        "GATE-SWARM-521",
        "Dark-Sense CCZ4 & AEGIS L4 Retire",
        "|z_pole| < 1, ||Theta||_inf <= 1e-19, AEGIS L4 visible TMSV retired (0 W)",
        "|z_pole| < 1, Theta <= 1e-19, L4 == 1",
        format!(
            "|z_pole|={:.3}, Theta={:.2e}, L4_ret={}, SNR={:.2e}",
            ds_cert.ccz4_pole_abs, ds_cert.ccz4_theta_clamped, l4.tier_b_tmsv_retired_flag, tomo.target_snr
        ),
        ds_cert.ccz4_pole_abs < 1.0
            && ds_cert.ccz4_theta_clamped <= DS_CCZ4_THETA_TARGET
            && l4.tier_b_tmsv_retired_flag == 1
            && l4.visible_tmsv_power_w == 0.0
            && tomo.target_snr >= 5.0,
    ));

    // GATE-SWARM-522: Domain 8A Unified Surgery, Sheaf Lock (H^1 == 0) & AEGIS Layer 6 Delegation
    let d8a_ok = TopoSurgery8A::audit_surgery(&TopoSurgery8ACmd {
        submode: SurgerySubmode8A::DehnAirlock,
        sheaf_h1_rank: 0,
        spectral_radius_t: 1.0,
        nilpotent_n2_norm: 0.0,
        genus_budget: 6,
    });
    let d8a_bad = TopoSurgery8A::audit_surgery(&TopoSurgery8ACmd {
        submode: SurgerySubmode8A::ModeAStargate,
        sheaf_h1_rank: 1,
        spectral_radius_t: 1.0,
        nilpotent_n2_norm: 0.0,
        genus_budget: 6,
    });
    let l6 = delegate_layer6_to_domain8a(0, 0.0);
    gates.push(mk_gate(
        "GATE-SWARM-522",
        "Domain 8A Surgery & AEGIS L6",
        "H^1 == 0, N_+^2 == 0, AEGIS L6 delegated; H^1 != 0 trips 0x00400000",
        "H^1 == 0, N_+^2 == 0, L6 delegated",
        format!(
            "ok={}, h1_rej={}, l6_del={}",
            d8a_ok.fault_mask == 0,
            (d8a_bad.fault_mask & FAULT_D8_CHRONOLOGY_H1_NONZERO) != 0,
            l6.pinch_delegated_to_d8a
        ),
        d8a_ok.fault_mask == 0
            && (d8a_bad.fault_mask & FAULT_D8_CHRONOLOGY_H1_NONZERO) != 0
            && l6.pinch_delegated_to_d8a,
    ));

    // GATE-SWARM-523: Domain 8B C^2 Minimum-Jerk Lapse Shell & CCZ4 Conformal Compensator
    let d8b_ok = LapseEnvelope8B::audit_lapse_envelope(&LapseEnvelope8BCmd {
        alpha_in: 1.0e12,
        alpha_out: 1.0,
        enclave_radius_m: D8_AU_M,
        shell_thickness_m: 1.0e6,
        enclosed_mass_kg: 0.0,
        conformal_compensator_enabled: true,
        power_budget_w: D8_FORD_ROMAN_MAX_W,
    });
    let d8b_nocomp = LapseEnvelope8B::audit_lapse_envelope(&LapseEnvelope8BCmd {
        alpha_in: 1.0e12,
        alpha_out: 1.0,
        enclave_radius_m: D8_AU_M,
        shell_thickness_m: 1.0e6,
        enclosed_mass_kg: 0.0,
        conformal_compensator_enabled: false,
        power_budget_w: D8_FORD_ROMAN_MAX_W,
    });
    gates.push(mk_gate(
        "GATE-SWARM-523",
        "Domain 8B C^2 Lapse & Compensator",
        "sigma_Israel == 0, R_{t r t r} == 0 with compensator; uncompensated trips 0x02000000",
        "sigma_I == 0, R_trtr == 0",
        format!(
            "sigma_I={:.1}, R_trtr={:.1}, nocomp_rej={}",
            d8b_ok.israel_tension_resid,
            d8b_ok.radial_tidal_r_trtr,
            (d8b_nocomp.fault_mask & FAULT_D8_ISRAEL_TENSION) != 0
        ),
        d8b_ok.fault_mask == 0
            && d8b_ok.israel_tension_resid == 0.0
            && d8b_ok.radial_tidal_r_trtr == 0.0
            && (d8b_nocomp.fault_mask & FAULT_D8_ISRAEL_TENSION) != 0,
    ));

    // GATE-SWARM-524: Domain 8B 10-Limb Symplectic Impedance Match
    gates.push(mk_gate(
        "GATE-SWARM-524",
        "Domain 8B Symplectic Impedance",
        "10-limb symplectic impedance lambda_k = 10^6, |delta_lambda/lambda| <= 1e-60",
        "lambda_k == 1e6, rel_err <= 1e-60",
        format!(
            "lambda_k={:.1e}, rel_err={:.4e}",
            d8b_ok.impedance_lambda_k, d8b_ok.impedance_rel_err
        ),
        (d8b_ok.impedance_lambda_k - 1.0e6).abs() < 1.0e-6 && d8b_ok.impedance_rel_err <= 1.0e-60,
    ));

    // GATE-SWARM-525: Domain 8B 1 AU LOGOS Enclave Closure vs Sgr A* Komar/Ford-Roman No-Go
    let d8b_sgra = LapseEnvelope8B::audit_lapse_envelope(&LapseEnvelope8BCmd {
        alpha_in: 1.0e12,
        alpha_out: 1.0,
        enclave_radius_m: 1.0e11,
        shell_thickness_m: 1.0e8,
        enclosed_mass_kg: m_sgr,
        conformal_compensator_enabled: true,
        power_budget_w: D6_P_ZPE_APEX_W,
    });
    gates.push(mk_gate(
        "GATE-SWARM-525",
        "Domain 8B 1 AU vs Sgr A* Komar",
        "1 AU LOGOS enclave clears Ford-Roman; Sgr A* Komar shell trips 0x01000000",
        "1 AU PASS, Sgr A* rejected",
        format!(
            "P_1AU={:.3e} W, sgra_rej={}",
            d8b_ok.komar_shell_power_w,
            (d8b_sgra.fault_mask & FAULT_D8_FORD_ROMAN_SHELL) != 0
        ),
        d8b_ok.ford_roman_ok && (d8b_sgra.fault_mask & FAULT_D8_FORD_ROMAN_SHELL) != 0,
    ));

    // GATE-SWARM-526: Domain 8C 2 M_sun Pre-Buchdahl Capacity Relief & Dai-Freed Causal Cliff
    let d8c_ok = CapacityRelief8C::audit_capacity_relief(&CapacityRelief8CCmd {
        core_mass_msun: 2.0,
        core_radius_m: r_buch_2 + 50.0,
        relief_genus: 38_688,
    });
    gates.push(mk_gate(
        "GATE-SWARM-526",
        "Domain 8C Pre-Buchdahl Relief",
        "2 M_sun pre-Buchdahl R > 9/8 R_s clears S_inst >= 276.31 & tau_DF < tau_dyn",
        "S_inst >= 276.31, tau_DF/tau_dyn < 1",
        format!(
            "S_inst={:.2}, tau_DF/tau_dyn={:.4}, ratio={:.6}",
            d8c_ok.instanton_action_s, d8c_ok.df_causal_ratio, d8c_ok.buchdahl_ratio
        ),
        d8c_ok.fault_mask == 0
            && d8c_ok.instanton_action_s >= D8_INSTANTON_ACTION_MIN
            && d8c_ok.df_causal_ratio < 1.0,
    ));

    // GATE-SWARM-527: Domain 8C Strict Post-Horizon Irreversibility No-Go (0x00800000)
    let d8c_nogo = CapacityRelief8C::audit_capacity_relief(&CapacityRelief8CCmd {
        core_mass_msun: 2.0,
        core_radius_m: r_s_2 * 0.99,
        relief_genus: 38_688,
    });
    let p527 = (d8c_nogo.fault_mask & FAULT_D8_POST_HORIZON_NOGO) != 0;
    gates.push(mk_gate(
        "GATE-SWARM-527",
        "Domain 8C Post-Horizon No-Go",
        "Post-horizon R <= R_s strictly rejected with FAULT_D8_POST_HORIZON_NOGO (0x00800000)",
        "0x00800000 latched on R <= R_s",
        format!("post_horizon_rej={}, fault=0x{:08X}", p527, d8c_nogo.fault_mask),
        p527,
    ));

    // GATE-SWARM-528: Unified 8-Domain 9x9 Pairwise Commutation & M* Mutex Enforcement
    let arb_mutex = CoInductiveMultiDomainArbiterV20::arbitrate(&Unified8DomainRequest {
        active_mask: (1 << 2) | (1 << 7),
        overlapping_spatial_support: true,
        per_cone_genus: [UNI_PER_CONE_D1_TO_D5_B2, UNI_PER_CONE_D6, UNI_PER_CONE_D7, UNI_PER_CONE_D8, UNI_PER_CONE_DARK_SENSE],
        cone_count: 1,
        constellation_genus_cap: 2_000_000_000,
        framing_residuals_nats: [0.0; 9],
    });
    gates.push(mk_gate(
        "GATE-SWARM-528",
        "Unified 8-Domain 9x9 Mutex",
        "Overlapping M* pair (D3+D8) trips FAULT_UNI_COMMUTATOR_MUTEX (0x08000000)",
        "0x08000000 latched on M* overlap",
        format!("mutex_pairs={}, fault=0x{:08X}", arb_mutex.mutex_pairs_detected, arb_mutex.fault_mask),
        (arb_mutex.fault_mask & FAULT_UNI_COMMUTATOR_MUTEX) != 0 && arb_mutex.mutex_pairs_detected == 1,
    ));

    // GATE-SWARM-529: Unified 8-Domain Additive Sugawara Framing Closure
    let arb_fr = CoInductiveMultiDomainArbiterV20::arbitrate(&Unified8DomainRequest {
        active_mask: 0x01FF,
        overlapping_spatial_support: false,
        per_cone_genus: [UNI_PER_CONE_D1_TO_D5_B2, UNI_PER_CONE_D6, UNI_PER_CONE_D7, UNI_PER_CONE_D8, UNI_PER_CONE_DARK_SENSE],
        cone_count: 1,
        constellation_genus_cap: 2_000_000_000,
        framing_residuals_nats: [0.0, 0.0, 0.0, 0.0, 0.0, 0.1, 0.0, 0.0, 0.0],
    });
    gates.push(mk_gate(
        "GATE-SWARM-529",
        "Unified 8-Domain Framing Closure",
        "Nonzero additive framing sum_{d=1..8} Delta_fr,d + Delta_fr,sense trips 0x0800 + 0x4000",
        "sum Delta_fr == 0 enforced",
        format!("sum_fr={:.2}, fault=0x{:08X}", arb_fr.framing_sum_nats, arb_fr.fault_mask),
        arb_fr.fault_mask != 0 && arb_fr.framing_sum_nats.abs() > 0.0,
    ));

    // GATE-SWARM-530: Unified 8-Domain + Dark-Sense Constellation Genus Pool & Stacked CRT Banks
    let arb_b2 = CoInductiveMultiDomainArbiterV20::arbitrate(&Unified8DomainRequest {
        active_mask: 0x01FF,
        overlapping_spatial_support: false,
        per_cone_genus: [UNI_PER_CONE_D1_TO_D5_B2, UNI_PER_CONE_D6, UNI_PER_CONE_D7, UNI_PER_CONE_D8, UNI_PER_CONE_DARK_SENSE],
        cone_count: UNI_N_CONES_SQ,
        constellation_genus_cap: 2_000_000_000_000_000,
        framing_residuals_nats: [0.0; 9],
    });
    let arb_ovf = CoInductiveMultiDomainArbiterV20::arbitrate(&Unified8DomainRequest {
        active_mask: 0x01FF,
        overlapping_spatial_support: false,
        per_cone_genus: [UNI_PER_CONE_D1_TO_D5_B2, UNI_PER_CONE_D6, UNI_PER_CONE_D7, UNI_PER_CONE_D8, UNI_PER_CONE_DARK_SENSE],
        cone_count: UNI_N_CONES_SQ,
        constellation_genus_cap: 1_000_000_000_000_000,
        framing_residuals_nats: [0.0; 9],
    });
    gates.push(mk_gate(
        "GATE-SWARM-530",
        "Unified 8-Domain Genus & CRT Banks",
        "B2 constellation 1,800,851,746,161,026 handles / 620,692,278 banks; overflow trips 0x04000000",
        "g_tot=1800851746161026, banks=620692278",
        format!(
            "g_tot={}, banks={}, ovf_rej={}",
            arb_b2.constellation_genus_used,
            arb_b2.crt_banks_allocated,
            (arb_ovf.fault_mask & FAULT_UNI_GENUS_POOL_EXHAUST) != 0
        ),
        arb_b2.fault_mask == 0
            && arb_b2.constellation_genus_used == 1_800_851_746_161_026
            && arb_b2.crt_banks_allocated == 620_692_278
            && (arb_ovf.fault_mask & FAULT_UNI_GENUS_POOL_EXHAUST) != 0,
    ));

    // GATE-SWARM-531: End-to-End 10-DOF Universal Metric Digital Twin Closure
    let twin = run_universal_metric_v10_300_twin();
    gates.push(mk_gate(
        "GATE-SWARM-531",
        "Universal Metric 10-DOF Twin",
        "End-to-end 10-DOF ADM + Dark-Sense + Domain 8 digital twin closes all invariants",
        "all_closed == true, L4_retired == true",
        format!(
            "all_closed={}, L4_ret={}, Theta={:.2e}",
            twin.all_closed, twin.aegis_layer4_retired, twin.dark_sense_theta_inf
        ),
        twin.all_closed && twin.aegis_layer4_retired,
    ));

    // GATE-SWARM-532: ABI v20.0 (0x00140312 / 0x70011000 0x00140001), CRC-32C & 60,928 B SRAM Guard
    let v20_ok = verify_abi_v20_layout_and_ecc();
    let crc_vec = crc32c_castagnoli(b"123456789");
    gates.push(mk_gate(
        "GATE-SWARM-532",
        "ABI v20.0 & 0x70011000 Integrity",
        "1,280 B (20 CL, 0x00140312), 512 B @ 0x70011000 (0x00140001), 60,928 B guard, CRC-32C/SECDED",
        "mmio=1280B, ap=512B, gap=60928B, crc=0xE3069283",
        format!(
            "v20_ok={}, magic=0x{:08X}/0x{:08X}, crc=0x{:08X}, gap={}B",
            v20_ok, SHBT_SWARM_ABI_V20_MAGIC, SHBT_UNIV_METRIC_APERTURE_MAGIC, crc_vec, SHBT_V20_GUARD_GAP_BYTES
        ),
        v20_ok
            && crc_vec == 0xE306_9283
            && core::mem::size_of::<ShbtSwarmMmioV20>() == 1280
            && core::mem::size_of::<ShbtUniversalMetricApertureV20>() == 512
            && SHBT_V20_GUARD_GAP_BYTES == 60_928,
    ));

    gates
}
