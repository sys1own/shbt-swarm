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
/// Canonical Mode D2 power (W) broken into Channels 1-3 (`25.000 + 1.306 + 8.420 = 34.726 YW`).
pub const P_MODE_D2_CH1_W: f64 = 25.000e24;
pub const P_MODE_D2_CH2_W: f64 = 1.306e24;
pub const P_MODE_D2_CH3_W: f64 = 8.420e24;
pub const P_MODE_D2_W: f64 = 34.726e24;
/// Nominal Mode D2 Ford-Roman utilization fraction (61.6%) at conservative Tier B dock scale.
pub const FR_UTIL_MODE_D2: f64 = 0.616;
/// Conservative Tier B sub-picosecond visible-dock interlock (`tau_dock = 0.9907 ps`, `56.3734 YW`).
pub const TAU_FR_DOCK_S: f64 = 0.9907e-12;
pub const P_FR_DOCK_INTERLOCK_W: f64 = P_MODE_D2_W / FR_UTIL_MODE_D2;
pub const P_FR_MAX_W: f64 = P_FR_DOCK_INTERLOCK_W;
/// True modular-reset (`tau_KZ = 17.01 as`) visible-projection QI luminosity ceiling (`6.4867e44 W`).
pub const P_FR_KZ_MODULAR_W: f64 = 6.486_7e44;
/// Default compact `C^inf_c` waveguide shape parameter `alpha_c = 0.010`.
pub const COMPACT_KERNEL_ALPHA_DEFAULT: f64 = 0.010;
/// Finite de Sitter Type II_1 horizon screen entropy `ln(d_screen) = N_sat * ln(2)`.
pub const LN_D_HORIZON_SCREEN: f64 = 2.295_7e122;

/// Three-channel `(B-L)` stoichiometric operating mode (`THM-VOID-SYNTH-10`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum StoichMode {
    /// Channel 1 (25.0 YW) catalytic 1:1 dark-baryon re-projection (`eta_Ch1 = 1`) +
    /// Channels 2+3 (9.726 YW) CPT pair creation (`eta_Ch23 = 0.5`): `3.32270686e8 kg/s`.
    HybridCatalyticPair = 1,
    /// Universal CPT pair creation across all 3 channels (`eta = 0.5`): `1.93189438e8 kg/s`.
    StrictCptPair = 2,
}

/// Exact Mode D2 single-cone `(B-L)` stoichiometric mass yield (`kg/s`) (`THM-VOID-SYNTH-10`).
#[inline]
pub const fn mode_d2_yield_kg_s(mode: StoichMode) -> f64 {
    let c2 = C_LIGHT_M_S * C_LIGHT_M_S;
    match mode {
        StoichMode::HybridCatalyticPair => {
            (P_MODE_D2_CH1_W + 0.5 * (P_MODE_D2_CH2_W + P_MODE_D2_CH3_W)) / c2
        }
        StoichMode::StrictCptPair => (0.5 * P_MODE_D2_W) / c2,
    }
}

/// Validates commanded mass yield against bosonic `(B-L)` pair-creation superselection (`THM-VOID-SYNTH-10`),
/// rejecting unphysical 1:1 bosonic conversion (e.g. `3.8638e8 kg/s`).
#[inline]
pub fn audit_b_minus_l_stoich_ceiling(
    commanded_mdot_kg_s: f64,
    mode: StoichMode,
) -> Result<f64, SupervoidFault> {
    let cap = mode_d2_yield_kg_s(mode);
    if !commanded_mdot_kg_s.is_finite()
        || commanded_mdot_kg_s <= 0.0
        || commanded_mdot_kg_s > cap * (1.0 + 1.0e-9)
    {
        return Err(SupervoidFault::BMinusLOrAdmDrift);
    }
    Ok(cap - commanded_mdot_kg_s.min(cap))
}

#[inline]
fn cosh_foundry_f64(x: f64) -> f64 {
    let ax = if x < 0.0 { -x } else { x };
    if ax > 700.0 {
        return f64::INFINITY;
    }
    let ep = exp_f64(ax);
    0.5 * (ep + 1.0 / ep)
}

/// Gevrey-smooth compactly supported `C^inf_c` waveguide kernel (`THM-VOID-SYNTH-11`):
/// `f_comp(u) = sech^2(u) * exp(-alpha * u^4 / (1 - (u/2)^2))` for `|u| < 2`, identically `0.0` for `|u| >= 2`.
#[inline]
pub fn compact_cinf_waveguide(u: f64, alpha: f64) -> f64 {
    let au = if u < 0.0 { -u } else { u };
    if au >= 2.0 || !au.is_finite() {
        return 0.0;
    }
    let c = cosh_foundry_f64(au);
    let sech2 = 1.0 / (c * c);
    let u2 = au * au;
    let u4 = u2 * u2;
    let denom = 1.0 - 0.25 * u2;
    sech2 * exp_f64(-alpha * u4 / denom)
}

/// Raw unwindowed `sech^2(eta_sep)` midpoint overlap demonstrating `0.070651` breach at `eta_sep = 2.0`.
#[inline]
pub fn raw_sech2_midpoint_overlap(eta_sep: f64) -> f64 {
    let c = cosh_foundry_f64(eta_sep);
    1.0 / (c * c)
}

/// Disjoint spherical constellation cone count (`THM-VOID-SYNTH-11`):
/// square `floor(pi * (R_shell / R_eff)^2)` (`2,297,906`) or hexagonal `floor(2*pi/sqrt(3) * (R_shell / R_eff)^2)` (`2,653,394`).
#[inline]
pub fn constellation_cone_count(r_shell_m: f64, r_eff_m: f64, hexagonal: bool) -> u64 {
    if r_shell_m <= 0.0 || r_eff_m <= 0.0 || !r_shell_m.is_finite() || !r_eff_m.is_finite() {
        return 0;
    }
    let q = (r_shell_m / r_eff_m) * (r_shell_m / r_eff_m);
    let factor = if hexagonal {
        2.0 * core::f64::consts::PI / 1.732_050_807_568_877_2
    } else {
        core::f64::consts::PI
    };
    (factor * q) as u64
}

/// Thin spherical shell gravitational binding energy `|U_shell| = G_N * M^2 / (2 * R)` (J).
#[inline]
pub fn shell_binding_energy_j(mass_kg: f64, radius_m: f64) -> f64 {
    (G_NEWTON_SI * mass_kg * mass_kg) / (2.0 * radius_m)
}

/// Structural support requirement determined by mass-independent Zoelly thin-shell buckling (`THM-VOID-SYNTH-11`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ShellStructuralSupport {
    SelfSupportingSolid,
    Domain2CounterSupportRequired,
}

/// Mass-independent Zoelly thin-shell buckling ratio `P_grav / (knockdown * P_cr)` (`THM-VOID-SYNTH-11`).
#[inline]
pub fn zoelly_buckling_ratio(rho: f64, e_pa: f64, nu: f64, r_m: f64, knockdown: f64) -> f64 {
    if e_pa <= 0.0 || knockdown <= 0.0 {
        return f64::INFINITY;
    }
    let bare = (core::f64::consts::PI
        * G_NEWTON_SI
        * rho
        * rho
        * r_m
        * r_m
        * sqrt_f64(3.0 * (1.0 - nu * nu)))
        / e_pa;
    bare / knockdown
}

/// Evaluates Zoelly thin-shell stability and latches `Domain2CounterSupportRequired` whenever ratio `> 1.0`.
#[inline]
pub fn audit_shell_buckling(
    rho: f64,
    e_pa: f64,
    nu: f64,
    r_m: f64,
    knockdown: f64,
) -> (f64, ShellStructuralSupport) {
    let ratio = zoelly_buckling_ratio(rho, e_pa, nu, r_m, knockdown);
    let req = if ratio <= 1.0 {
        ShellStructuralSupport::SelfSupportingSolid
    } else {
        ShellStructuralSupport::Domain2CounterSupportRequired
    };
    (ratio, req)
}

/// Exact 25.0 K translational + spin-degeneracy Sackur-Tetrode dimensionless entropy `S_ST(25 K, P_bar) / R` (`THM-VOID-SYNTH-12`).
pub fn sackur_tetrode_25k_over_r(a_amu: f64, g_spin: u32, p_bar: f64) -> f64 {
    let m_atom = a_amu * SUPERVOID_AMU_KG;
    let t_k = T_VIS_CANONICAL_K;
    let p_pa = p_bar * 1.0e5;
    let v_ref = (K_B_SI * t_k) / p_pa;
    let lambda_th = sqrt_f64((2.0 * core::f64::consts::PI * HBAR_SI * HBAR_SI) / (m_atom * K_B_SI * t_k));
    let lambda_3 = lambda_th * lambda_th * lambda_th;
    2.5 + ln_f64(v_ref / lambda_3) + ln_f64((g_spin.max(1)) as f64)
}

/// Reeb-Wolf finite-reservoir relative-entropy overhead floor `2*(Delta S)^2 / (ln^2(d_bath) + 4)` (`THM-VOID-SYNTH-12`).
#[inline]
pub fn reeb_wolf_relative_entropy_floor(delta_s_nats: f64, ln_d_bath: f64) -> f64 {
    (2.0 * delta_s_nats * delta_s_nats) / (ln_d_bath * ln_d_bath + 4.0)
}

/// Cattaneo-Vernotte hyperbolic wavefront temperature jump `Delta T = q_surf / (rho * C_V * v_sound / sqrt(3))` (`THM-VOID-SYNTH-12`).
#[inline]
pub fn cattaneo_vernotte_shock_k(q_surf: f64, rho: f64, cv: f64, v_sound: f64) -> f64 {
    let c_th = v_sound / 1.732_050_807_568_877_2;
    q_surf / (rho * cv * c_th)
}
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

/// Six benchmark synthesis materials spanning crystalline, amorphous SO(3) BF, and biogenic classes.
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
    pub g_spin_degeneracy: u32,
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
                g_spin_degeneracy: 1,
                delta_h_nuc_tj_kg: 741.021,
                delta_h_chem_mj_kg: 59.258,
                youngs_modulus_gpa: 1050.0,
                thermal_expansion_inv_k: 1.0e-6,
                poisson_ratio: 0.10,
                frenkel_limit_mpa: 4800.0,
            },
            Self::Iron56Sg229 => MaterialThermoSpec {
                material: self,
                phase_class: TargetPhaseClass::CrystallineSpaceGroup,
                mean_atomic_mass_g_mol: 55.9349,
                atoms_per_formula_unit: 1.0,
                debye_temp_k: 470.0,
                s_conf_retained_j_mol_atom_k: 0.0,
                g_spin_degeneracy: 9,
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
                g_spin_degeneracy: 1,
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
                g_spin_degeneracy: 1,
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
                g_spin_degeneracy: 1,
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
                g_spin_degeneracy: 1,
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
    // Exact 25.0 K translational + spin-degeneracy Sackur-Tetrode boundary projection entropy per mol-atom
    let s_st_over_r = sackur_tetrode_25k_over_r(spec.mean_atomic_mass_g_mol, spec.g_spin_degeneracy, 1.0);
    let s_proj_mol_atom = R_GAS_J_MOL_K * (s_st_over_r + ln_f64(346.0));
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

/// Evaluates disjoint Mode D2 planetary shell constellation synthesis (`THM-VOID-SYNTH-10/11`)
/// using compact `C^inf_c` zero-overlap waveguides (`alpha_c = 0.010`) and Hybrid `(B-L)` stoichiometry.
pub fn evaluate_planetary_constellation(cone_count: u32) -> Result<PlanetaryConstellationReport, SupervoidFault> {
    evaluate_planetary_constellation_with_mode(cone_count, false, StoichMode::HybridCatalyticPair)
}

/// Evaluates square (`2,297,906`) or hexagonal (`2,653,394`) compact `C^inf_c` Mode D2 shell constellations
/// under either `HybridCatalyticPair` (`3.3227e8 kg/s`) or `StrictCptPair` (`1.9319e8 kg/s`) stoichiometry.
pub fn evaluate_planetary_constellation_with_mode(
    cone_count: u32,
    hexagonal: bool,
    stoich_mode: StoichMode,
) -> Result<PlanetaryConstellationReport, SupervoidFault> {
    let delta_wall = mode_d2_wall_delta_m();
    let r_eff = 2.0 * delta_wall;
    let max_cones = constellation_cone_count(R_EARTH_MEAN_M, r_eff, hexagonal) as u32;
    if cone_count == 0 || cone_count > max_cones {
        return Err(SupervoidFault::ConstellationConeOverlap);
    }
    if compact_cinf_waveguide(2.0, COMPACT_KERNEL_ALPHA_DEFAULT) != 0.0 {
        return Err(SupervoidFault::ConstellationConeOverlap);
    }
    let mdot_per_cone_dir = mode_d2_yield_kg_s(stoich_mode);
    let mdot_per_cone_2st = mdot_per_cone_dir / (1.0 + W_MODE1B_J_PER_KG / (C_LIGHT_M_S * C_LIGHT_M_S));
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
        max_disjoint_cones: max_cones,
        cone_radius_eff_m: r_eff,
        total_power_w,
        total_mdot_dir_kg_s,
        total_mdot_2st_kg_s,
        time_10e23_earth_crust_yr: 1.0e23 / (total_mdot_dir_kg_s * sec_per_yr),
        time_10e24_super_crust_yr: 1.0e24 / (total_mdot_dir_kg_s * sec_per_yr),
        total_visible_heat_diamond_l20_w: diamond.visible_power_w,
        single_cone_fr_ratio: P_MODE_D2_W / P_FR_DOCK_INTERLOCK_W,
        total_below_dyson: total_power_w < P_DYSON_MAX_W,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reeb_wolf_all_six_benchmark_materials() {
        let mdot_d2 = mode_d2_yield_kg_s(StoichMode::HybridCatalyticPair);
        let d = evaluate_reeb_wolf_thermodynamics(SupervoidMaterial::DiamondSg227, mdot_d2, 20, false);
        assert!((d.delta_s_rw_kj_kg_k - 11.411).abs() < 0.05);
        assert!((d.visible_power_w - 35.956e-6).abs() < 0.2e-6);
        assert!((d.delta_t_cattaneo_k - 4.741e-13).abs() < 0.05e-13);
        assert!(d.t_peak_k < 32.92);

        let fe_free = evaluate_reeb_wolf_thermodynamics(SupervoidMaterial::Iron56Sg229, mdot_d2, 20, true);
        assert!((fe_free.delta_s_rw_kj_kg_k - 3.116).abs() < 0.05);
        assert!((fe_free.visible_power_w - 512.16).abs() < 1.5);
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

        let shell_sq = evaluate_planetary_constellation(N_CONES_SHELL_MAX).unwrap();
        assert_eq!(shell_sq.max_disjoint_cones, 2_297_906);
        assert!(shell_sq.total_below_dyson);
        assert!((shell_sq.total_mdot_dir_kg_s - 7.6353e14).abs() / 7.6353e14 < 1e-3);
        assert!((shell_sq.time_10e23_earth_crust_yr - 4.150).abs() < 0.01);

        let n_hex = constellation_cone_count(R_EARTH_MEAN_M, 2.0 * mode_d2_wall_delta_m(), true) as u32;
        assert_eq!(n_hex, 2_653_394);
        let shell_hex = evaluate_planetary_constellation_with_mode(n_hex, true, StoichMode::HybridCatalyticPair).unwrap();
        assert!((shell_hex.total_mdot_dir_kg_s - 8.8164e14).abs() / 8.8164e14 < 1e-3);
        assert!((shell_hex.time_10e23_earth_crust_yr - 3.594).abs() < 0.01);
    }

    #[test]
    fn test_synth_genus_law_and_nogo_bounds() {
        assert_eq!(compute_required_synth_genus(266.2572, 6), 38_688);
        assert_eq!(compute_required_synth_genus(63_499.0, 6), 38_688);
        const {
            assert!(P_FR_DOCK_INTERLOCK_W > 56.37e24 && P_FR_DOCK_INTERLOCK_W < 56.38e24);
            assert!(P_FR_KZ_MODULAR_W > 6.48e44);
        }
        assert!(evaluate_planetary_constellation(N_CONES_SHELL_MAX + 1).is_err());

        // Compact C^inf_c & B-L & Zoelly & Reeb-Wolf Type II_1 checks
        assert_eq!(compact_cinf_waveguide(2.0, COMPACT_KERNEL_ALPHA_DEFAULT), 0.0);
        assert!(raw_sech2_midpoint_overlap(2.0) > 0.07);
        assert!(audit_b_minus_l_stoich_ceiling(3.863_789e8, StoichMode::HybridCatalyticPair).is_err());
        assert!(audit_b_minus_l_stoich_ceiling(3.322_706e8, StoichMode::HybridCatalyticPair).is_ok());

        let (dia_r, dia_s) = audit_shell_buckling(3_515.0, 1_050.0e9, 0.10, R_EARTH_MEAN_M, 0.20);
        assert!(dia_r < 1.0 && dia_s == ShellStructuralSupport::SelfSupportingSolid);
        let (fe_r, fe_s) = audit_shell_buckling(7_874.0, 211.0e9, 0.29, R_EARTH_MEAN_M, 1.0);
        assert!(fe_r > 4.0 && fe_s == ShellStructuralSupport::Domain2CounterSupportRequired);

        assert!(reeb_wolf_relative_entropy_floor(2.232e59, LN_D_HORIZON_SCREEN) < 1.0e-120);
        assert!(cattaneo_vernotte_shock_k(3.416e-6, 7_874.0, 5.238, 5_120.0) <= 2.81e-14);
    }
}
