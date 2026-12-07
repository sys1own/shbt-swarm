//! `crates/shbt-swarm-foundry/src/supervoid_foundry.rs`
//! Phase 6.3 Focused Supervoid Matter Synthesis Physics Engine (`#![no_std]`, Release v10.000).
//! Implements first-principles Cardy homology lifting, higher-genus CRT scaling,
//! 6-material Reeb-Wolf thermodynamics at T_vis = 25.0 K with Debye phonon integrals,
//! L-layer Sp(2g,Z) fracton shunting, Cattaneo-Vernotte thermal stress, Buchdahl/Bousso/CCZ4
//! anti-collapse limits, single-cone Ford-Roman/Dyson limits, and Mode D2 constellations.

#![forbid(unsafe_code)]

pub use shbt_swarm_bcr::{
    bekenstein_hawking_bits, compute_n_cones_shell_hex_max, compute_n_cones_shell_max, ln_f64,
    log2_f64, mode_d2_wall_delta_m, sqrt_f64, FocusingMode, SupervoidFault, SupervoidFoundryEngine,
    SupervoidStepCommand, SupervoidStepReceipt, TargetPhaseClass, ALPHA_SEED_KG_PER_BIT,
    C_BRAID_NATS, C_LIGHT_M_S, G_HOM_MIN, G_MODE_D1, G_MODE_D2, G_NEWTON_SI, KAPPA_1_CCZ4,
    N_CONES_SHELL_MAX, R_EARTH_MEAN_M, S_KDV_EXACT,
};

use crate::void_baryon_unfolder::W_MODE1B_J_PER_KG;

/// Molar gas constant R (J mol^-1 K^-1).
pub const R_GAS_J_MOL_K: f64 = 8.314_462_618;
/// Unified atomic mass unit m_u (kg).
pub const SUPERVOID_AMU_KG: f64 = 1.660_539_066_60e-27;
/// Boltzmann constant k_B (J K^-1).
pub const K_B_SI: f64 = 1.380_649e-23;
/// Reduced Planck constant hbar (J s).
pub const HBAR_SI: f64 = 1.054_571_817e-34;
/// Canonical visible projection interface temperature T_vis = 25.0 K.
pub const T_VIS_CANONICAL_K: f64 = 25.0;
/// Single-layer symplectic fracton transmission factor S = (10/33)^2 = 100/1089.
pub const SYMPLECTIC_SCATTER_SINGLE_LAYER: f64 = 100.0 / 1089.0;
/// Nominal Mode D2 power (W).
pub const P_MODE_D2_W: f64 = 34.726e24;
/// Nominal Mode D2 Ford-Roman utilization fraction (61.6%).
pub const FR_UTIL_MODE_D2: f64 = 0.616;
/// Single-cone Ford-Roman QI luminosity ceiling P_FR^max = 34.726 YW / 0.616 = 56.3734 YW.
pub const P_FR_MAX_W: f64 = P_MODE_D2_W / FR_UTIL_MODE_D2;
/// Relativistic Dyson apparent-horizon luminosity ceiling c^5 / (2 * G_N).
pub const P_DYSON_MAX_W: f64 =
    (C_LIGHT_M_S * C_LIGHT_M_S * C_LIGHT_M_S * C_LIGHT_M_S * C_LIGHT_M_S) / (2.0 * G_NEWTON_SI);
/// Nominal CCZ4 constraint damping residual ||Theta||_inf = 1e-19.
pub const CCZ4_THETA_INF_BOUND: f64 = 1.0e-19;
/// Buchdahl compactness upper limit 8/9.
pub const BUCHDAHL_COMPACTNESS_LIMIT: f64 = 8.0 / 9.0;
/// Supervoid genus coefficient alpha_synth = 9.726739e-5 handles/(kg/s)^(3/2).
pub const ALPHA_GENUS_SYNTH: f64 = 9.726_739e-5;

#[inline]
pub(crate) fn exp_f64(x: f64) -> f64 {
    if x < -700.0 {
        return 0.0;
    }
    if x > 700.0 {
        return f64::INFINITY;
    }
    // Range reduction: x = k * ln(2) + r, |r| <= ln(2)/2
    let k = (x / core::f64::consts::LN_2 + if x >= 0.0 { 0.5 } else { -0.5 }) as i32;
    let r = x - (k as f64) * core::f64::consts::LN_2;
    let mut term = 1.0;
    let mut sum = 1.0;
    let mut i = 1;
    while i <= 24 {
        term *= r / (i as f64);
        sum += term;
        i += 1;
    }
    // Scale by 2^k safely via IEEE-754 exponent adjustment
    let bits = ((k + 1023) as u64) << 52;
    sum * f64::from_bits(bits)
}

#[inline]
pub(crate) fn pow_u32(base: f64, exp: u32) -> f64 {
    let mut res = 1.0;
    let mut b = base;
    let mut e = exp;
    while e > 0 {
        if (e & 1) == 1 {
            res *= b;
        }
        b *= b;
        e >>= 1;
    }
    res
}

/// Evaluates molar Debye heat capacity C_V(T, T_D) and molar vibrational entropy S_Debye(T, T_D)
/// via direct 128-panel Simpson integration over x in (0, T_D / T].
pub fn debye_molar_cv_and_entropy(t_k: f64, t_debye_k: f64) -> (f64, f64) {
    if t_k <= 0.0 || t_debye_k <= 0.0 {
        return (0.0, 0.0);
    }
    let x_max = t_debye_k / t_k;
    // Truncate integrand at x_cut = min(x_max, 40.0) because e^-40 ~ 4e-18 is below machine eps.
    let x_cut = if x_max > 40.0 { 40.0 } else { x_max };
    let n = 128usize;
    let h = x_cut / (n as f64);

    let cv_integrand = |x: f64| -> f64 {
        if x < 1.0e-7 {
            x * x
        } else {
            let ex = exp_f64(x);
            let dm = ex - 1.0;
            let x2 = x * x;
            (x2 * x2 * ex) / (dm * dm)
        }
    };

    let u_integrand = |x: f64| -> f64 {
        if x < 1.0e-8 {
            x * x
        } else {
            let ex = exp_f64(x);
            (x * x * x) / (ex - 1.0)
        }
    };

    let mut sum_cv = cv_integrand(0.0) + cv_integrand(x_cut);
    let mut sum_u = u_integrand(0.0) + u_integrand(x_cut);
    let mut i = 1usize;
    while i < n {
        let w = if (i & 1) == 1 { 4.0 } else { 2.0 };
        let x = (i as f64) * h;
        sum_cv += w * cv_integrand(x);
        sum_u += w * u_integrand(x);
        i += 1;
    }
    let scale = 9.0 * R_GAS_J_MOL_K / (x_max * x_max * x_max);
    let cv = scale * (h / 3.0) * sum_cv;
    let int_u = (h / 3.0) * sum_u;
    let helmholtz_log = if x_max > 40.0 {
        0.0
    } else {
        ln_f64(1.0 - exp_f64(-x_max))
    };
    let s_debye = 3.0 * R_GAS_J_MOL_K * ((4.0 * int_u) / (x_max * x_max * x_max) - helmholtz_log);
    (cv, s_debye)
}

/// Six benchmark synthesis materials from Part A.1.3 of the Release v10.000 specification.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SupervoidMaterial {
    DiamondSg227 = 0,
    Iron56Sg229 = 1,
    Ti6Al4V = 2,
    ForsteriteSg62 = 3,
    AmorphousSo3BfSiO2 = 4,
    BiogenicRedfieldPathwayC = 5,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MaterialThermoSpec {
    pub material: SupervoidMaterial,
    pub phase_class: TargetPhaseClass,
    pub mean_atomic_mass_g_mol: f64,
    pub atoms_per_formula_unit: f64,
    pub debye_temp_k: f64,
    pub s_conf_retained_j_mol_atom_k: f64,
    pub delta_h_nuc_tj_kg: f64,
    pub delta_h_chem_mj_kg: f64,
    pub youngs_modulus_gpa: f64,
    pub thermal_expansion_inv_k: f64,
    pub poisson_ratio: f64,
    pub frenkel_limit_mpa: f64,
}

impl SupervoidMaterial {
    pub const fn spec(self) -> MaterialThermoSpec {
        match self {
            Self::DiamondSg227 => MaterialThermoSpec {
                material: self,
                phase_class: TargetPhaseClass::CrystallineSpaceGroup,
                mean_atomic_mass_g_mol: 12.000,
                atoms_per_formula_unit: 1.0,
                debye_temp_k: 2230.0,
                s_conf_retained_j_mol_atom_k: 0.0,
                delta_h_nuc_tj_kg: 741.021,
                delta_h_chem_mj_kg: 59.258,
                youngs_modulus_gpa: 1050.0,
                thermal_expansion_inv_k: 1.0e-6,
                poisson_ratio: 0.20,
                frenkel_limit_mpa: 4800.0,
            },
            Self::Iron56Sg229 => MaterialThermoSpec {
                material: self,
                phase_class: TargetPhaseClass::CrystallineSpaceGroup,
                mean_atomic_mass_g_mol: 55.9349,
                atoms_per_formula_unit: 1.0,
                debye_temp_k: 470.0,
                s_conf_retained_j_mol_atom_k: 0.0,
                delta_h_nuc_tj_kg: 848.140,
                delta_h_chem_mj_kg: 7.383,
                youngs_modulus_gpa: 211.0,
                thermal_expansion_inv_k: 11.8e-6,
                poisson_ratio: 0.29,
                frenkel_limit_mpa: 1200.0,
            },
            Self::Ti6Al4V => MaterialThermoSpec {
                material: self,
                phase_class: TargetPhaseClass::CrystallineSpaceGroup,
                mean_atomic_mass_g_mol: 45.92,
                atoms_per_formula_unit: 1.0,
                debye_temp_k: 420.0,
                s_conf_retained_j_mol_atom_k: 2.58, // solid-solution configurational entropy R_mix
                delta_h_nuc_tj_kg: 839.905,
                delta_h_chem_mj_kg: 10.195,
                youngs_modulus_gpa: 114.0,
                thermal_expansion_inv_k: 8.6e-6,
                poisson_ratio: 0.34,
                frenkel_limit_mpa: 1100.0,
            },
            Self::ForsteriteSg62 => MaterialThermoSpec {
                material: self,
                phase_class: TargetPhaseClass::CrystallineSpaceGroup,
                mean_atomic_mass_g_mol: 140.691 / 7.0,
                atoms_per_formula_unit: 7.0,
                debye_temp_k: 760.0,
                s_conf_retained_j_mol_atom_k: 0.0,
                delta_h_nuc_tj_kg: 790.022,
                delta_h_chem_mj_kg: 26.163,
                youngs_modulus_gpa: 200.0,
                thermal_expansion_inv_k: 9.0e-6,
                poisson_ratio: 0.24,
                frenkel_limit_mpa: 1800.0,
            },
            Self::AmorphousSo3BfSiO2 => MaterialThermoSpec {
                material: self,
                phase_class: TargetPhaseClass::AmorphousSo3Bf,
                mean_atomic_mass_g_mol: 60.084 / 3.0,
                atoms_per_formula_unit: 3.0,
                debye_temp_k: 495.0,
                s_conf_retained_j_mol_atom_k: 1.48, // SO(3) BF disclination glass entropy
                delta_h_nuc_tj_kg: 790.794,
                delta_h_chem_mj_kg: 30.928,
                youngs_modulus_gpa: 73.0,
                thermal_expansion_inv_k: 0.55e-6,
                poisson_ratio: 0.17,
                frenkel_limit_mpa: 1100.0,
            },
            Self::BiogenicRedfieldPathwayC => MaterialThermoSpec {
                material: self,
                phase_class: TargetPhaseClass::BiogenicPathwayC,
                mean_atomic_mass_g_mol: 7.150,
                atoms_per_formula_unit: 1.0,
                debye_temp_k: 310.0,
                s_conf_retained_j_mol_atom_k: 0.0,
                delta_h_nuc_tj_kg: 648.381,
                delta_h_chem_mj_kg: 55.265,
                youngs_modulus_gpa: 12.0,
                thermal_expansion_inv_k: 3.0e-5,
                poisson_ratio: 0.35,
                frenkel_limit_mpa: 150.0,
            },
        }
    }
}

/// First-principles Reeb-Wolf & Cattaneo-Vernotte thermal report at `T_vis = 25.0 K`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ReebWolfMaterialReport {
    pub material: SupervoidMaterial,
    pub delta_s_rw_kj_kg_k: f64,
    pub q_rw_min_mj_kg: f64,
    pub q_vis_total_mj_kg: f64,
    pub c_v_25k_j_kg_k: f64,
    pub f_sensible_shunt: f64,
    pub visible_power_w: f64,
    pub delta_t_cattaneo_k: f64,
    pub thermo_elastic_stress_mpa: f64,
    pub t_peak_k: f64,
    pub margin_quench_k: f64,
}

/// Evaluates first-principles Reeb-Wolf interface entropy, Debye heat capacity,
/// L-layer symplectic fracton shunting, and Cattaneo-Vernotte temperature rise.
pub fn evaluate_reeb_wolf_thermodynamics(
    material: SupervoidMaterial,
    mdot_kg_s: f64,
    fracton_layers: u8,
    free_nucleon_mode: bool,
) -> ReebWolfMaterialReport {
    let spec = material.spec();
    let (cv_mol, s_debye_mol) = debye_molar_cv_and_entropy(T_VIS_CANONICAL_K, spec.debye_temp_k);
    // 18*R + R*ln(346) pre-projection dark boundary entropy per mol-atom
    let s_proj_mol_atom = R_GAS_J_MOL_K * (18.0 + ln_f64(346.0));
    let s_final_mol_atom = s_debye_mol + spec.s_conf_retained_j_mol_atom_k;
    let delta_s_mol_atom = s_proj_mol_atom - s_final_mol_atom;
    // Convert J/(mol-atom * K) -> kJ/(kg * K): divide by (mean_atomic_mass in g/mol = kg/kmol)
    let delta_s_rw_kj_kg_k = delta_s_mol_atom / spec.mean_atomic_mass_g_mol;
    let q_rw_min_mj_kg = (T_VIS_CANONICAL_K * delta_s_rw_kj_kg_k) / 1000.0;
    let q_vis_total_mj_kg = spec.delta_h_chem_mj_kg + q_rw_min_mj_kg;

    let c_v_25k_j_kg_k = (cv_mol / spec.mean_atomic_mass_g_mol) * 1000.0;
    let f_sensible = pow_u32(SYMPLECTIC_SCATTER_SINGLE_LAYER, fracton_layers as u32);
    let q_source_j_kg = if free_nucleon_mode {
        spec.delta_h_nuc_tj_kg * 1.0e12 + q_vis_total_mj_kg * 1.0e6
    } else {
        q_vis_total_mj_kg * 1.0e6
    };
    let visible_power_w = mdot_kg_s * q_source_j_kg * f_sensible;
    let delta_t_cattaneo_k = (q_source_j_kg * f_sensible) / c_v_25k_j_kg_k;
    // Thermo-elastic stress sigma = alpha * E * Delta_T / (1 - nu) in MPa (E in GPa -> *1000 MPa)
    let thermo_elastic_stress_mpa = (spec.thermal_expansion_inv_k
        * (spec.youngs_modulus_gpa * 1000.0)
        * delta_t_cattaneo_k)
        / (1.0 - spec.poisson_ratio);
    let t_peak_k = T_VIS_CANONICAL_K + delta_t_cattaneo_k;
    ReebWolfMaterialReport {
        material,
        delta_s_rw_kj_kg_k,
        q_rw_min_mj_kg,
        q_vis_total_mj_kg,
        c_v_25k_j_kg_k,
        f_sensible_shunt: f_sensible,
        visible_power_w,
        delta_t_cattaneo_k,
        thermo_elastic_stress_mpa,
        t_peak_k,
        margin_quench_k: 32.92 - t_peak_k,
    }
}

/// First-principles gravitational / ADM / Bousso / CCZ4 synthesis closure audit.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct AdmCollapseAndEntropyAudit {
    pub mass_kg: f64,
    pub radius_m: f64,
    pub schwarzschild_radius_m: f64,
    pub chi_bh: f64,
    pub buchdahl_admissible: bool,
    pub n_bits_mat: f64,
    pub s_bh_bits: f64,
    pub zeta_bousso: f64,
    pub zeta_seed_congestion: f64,
    pub e_rr_clamped_s_inv2: f64,
    pub adaptive_mera_depth: u32,
}

/// Evaluates anti-collapse and entropy bounds for synthesis target mass `mass_kg` over `radius_m`.
pub fn evaluate_adm_anti_collapse(mass_kg: f64, radius_m: f64) -> AdmCollapseAndEntropyAudit {
    let rs = 2.0 * G_NEWTON_SI * mass_kg / (C_LIGHT_M_S * C_LIGHT_M_S);
    let chi_bh = rs / radius_m;
    let n_nucleons = mass_kg / SUPERVOID_AMU_KG;
    let adaptive_mera_depth = if n_nucleons > 1.0 {
        let l2 = log2_f64(n_nucleons);
        let c = l2 as u32;
        if (c as f64) < l2 { c + 1 } else { c }
    } else {
        0
    };
    let n_bits_mat = n_nucleons * log2_f64((346 * 16) as f64);
    let s_bh_bits = bekenstein_hawking_bits(radius_m);
    let zeta_bousso = n_bits_mat / s_bh_bits;
    let zeta_seed_congestion = (mass_kg / ALPHA_SEED_KG_PER_BIT) / s_bh_bits;
    let e_rr_raw = 2.0 * G_NEWTON_SI * mass_kg / (radius_m * radius_m * radius_m);
    let e_rr_clamped_s_inv2 = e_rr_raw * CCZ4_THETA_INF_BOUND;
    AdmCollapseAndEntropyAudit {
        mass_kg,
        radius_m,
        schwarzschild_radius_m: rs,
        chi_bh,
        buchdahl_admissible: chi_bh < BUCHDAHL_COMPACTNESS_LIMIT,
        n_bits_mat,
        s_bh_bits,
        zeta_bousso,
        zeta_seed_congestion,
        e_rr_clamped_s_inv2,
        adaptive_mera_depth,
    }
}

/// Computes `g_synth = max(ceil(9.726739e-5 * mdot^(3/2)) + g_fold, 38_688)`.
pub fn compute_required_synth_genus(mdot_kg_s: f64, g_fold: u64) -> u64 {
    let raw = ALPHA_GENUS_SYNTH * mdot_kg_s * sqrt_f64(mdot_kg_s);
    let c = raw as u64 + if raw > (raw as u64) as f64 { 1 } else { 0 };
    let total = c + g_fold;
    if total < G_HOM_MIN { G_HOM_MIN } else { total }
}

/// First-principles Mode D2 Planetary Shell Constellation benchmark.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct PlanetaryConstellationReport {
    pub cone_count: u32,
    pub max_disjoint_cones: u32,
    pub cone_radius_eff_m: f64,
    pub total_power_w: f64,
    pub total_mdot_dir_kg_s: f64,
    pub total_mdot_2st_kg_s: f64,
    pub time_10e23_earth_crust_yr: f64,
    pub time_10e24_super_crust_yr: f64,
    pub total_visible_heat_diamond_l20_w: f64,
    pub single_cone_fr_ratio: f64,
    pub total_below_dyson: bool,
}

/// Evaluates disjoint Mode D2 planetary shell constellation synthesis from first principles.
pub fn evaluate_planetary_constellation(cone_count: u32) -> Result<PlanetaryConstellationReport, SupervoidFault> {
    if cone_count == 0 || cone_count > N_CONES_SHELL_MAX {
        return Err(SupervoidFault::ConstellationConeOverlap);
    }
    let delta_wall = mode_d2_wall_delta_m();
    let r_eff = 2.0 * delta_wall;
    let mdot_per_cone_dir = P_MODE_D2_W / (C_LIGHT_M_S * C_LIGHT_M_S);
    let mdot_per_cone_2st = P_MODE_D2_W / (C_LIGHT_M_S * C_LIGHT_M_S + W_MODE1B_J_PER_KG);
    let nf = cone_count as f64;
    let total_mdot_dir_kg_s = nf * mdot_per_cone_dir;
    let total_mdot_2st_kg_s = nf * mdot_per_cone_2st;
    let total_power_w = nf * P_MODE_D2_W;
    let sec_per_yr = 3.155_76e7;
    let diamond = evaluate_reeb_wolf_thermodynamics(
        SupervoidMaterial::DiamondSg227,
        total_mdot_dir_kg_s,
        20,
        false,
    );
    Ok(PlanetaryConstellationReport {
        cone_count,
        max_disjoint_cones: N_CONES_SHELL_MAX,
        cone_radius_eff_m: r_eff,
        total_power_w,
        total_mdot_dir_kg_s,
        total_mdot_2st_kg_s,
        time_10e23_earth_crust_yr: 1.0e23 / (total_mdot_dir_kg_s * sec_per_yr),
        time_10e24_super_crust_yr: 1.0e24 / (total_mdot_dir_kg_s * sec_per_yr),
        total_visible_heat_diamond_l20_w: diamond.visible_power_w,
        single_cone_fr_ratio: P_MODE_D2_W / P_FR_MAX_W,
        total_below_dyson: total_power_w < P_DYSON_MAX_W,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reeb_wolf_all_six_benchmark_materials() {
        let mdot_d2 = P_MODE_D2_W / (C_LIGHT_M_S * C_LIGHT_M_S);
        let d = evaluate_reeb_wolf_thermodynamics(SupervoidMaterial::DiamondSg227, mdot_d2, 20, false);
        assert!((d.delta_s_rw_kj_kg_k - 16.522).abs() < 0.05);
        assert!((d.visible_power_w - 41.9e-6).abs() < 0.2e-6);
        assert!((d.delta_t_cattaneo_k - 4.752e-13).abs() < 0.05e-13);
        assert!(d.t_peak_k < 32.92);

        let fe_free = evaluate_reeb_wolf_thermodynamics(SupervoidMaterial::Iron56Sg229, mdot_d2, 20, true);
        assert!((fe_free.delta_s_rw_kj_kg_k - 3.543).abs() < 0.05);
        assert!((fe_free.visible_power_w - 595.6).abs() < 2.0);
        assert!((fe_free.delta_t_cattaneo_k - 2.947e-7).abs() < 0.02e-7);

        for mat in [
            SupervoidMaterial::Ti6Al4V,
            SupervoidMaterial::ForsteriteSg62,
            SupervoidMaterial::AmorphousSo3BfSiO2,
            SupervoidMaterial::BiogenicRedfieldPathwayC,
        ] {
            let r = evaluate_reeb_wolf_thermodynamics(mat, mdot_d2, 20, false);
            assert!(r.delta_s_rw_kj_kg_k > 3.0);
            assert!(r.thermo_elastic_stress_mpa < mat.spec().frenkel_limit_mpa);
        }
    }

    #[test]
    fn test_adm_anti_collapse_and_constellation() {
        let crust = evaluate_adm_anti_collapse(1.0e24, R_EARTH_MEAN_M);
        assert!(crust.buchdahl_admissible);
        assert!(crust.chi_bh < 1.0e-9);
        assert!(crust.zeta_bousso < 2.0e-32);
        assert!(crust.e_rr_clamped_s_inv2 <= 5.162e-26);
        assert_eq!(crust.adaptive_mera_depth, 169);

        let shell = evaluate_planetary_constellation(N_CONES_SHELL_MAX).unwrap();
        assert_eq!(shell.max_disjoint_cones, 2_297_906);
        assert!(shell.total_below_dyson);
        assert!((shell.total_mdot_dir_kg_s - 8.8786e14).abs() / 8.8786e14 < 1e-3);
        assert!((shell.time_10e23_earth_crust_yr - 3.569).abs() < 0.01);
        assert!((shell.total_visible_heat_diamond_l20_w - 96.28).abs() < 0.5);
    }

    #[test]
    fn test_synth_genus_law_and_nogo_bounds() {
        assert_eq!(compute_required_synth_genus(266.2572, 6), 38_688);
        assert_eq!(compute_required_synth_genus(63_499.0, 6), 38_688);
        const {
            assert!(P_FR_MAX_W > 56.37e24 && P_FR_MAX_W < 56.38e24);
        }
        assert!(evaluate_planetary_constellation(N_CONES_SHELL_MAX + 1).is_err());
    }
}
