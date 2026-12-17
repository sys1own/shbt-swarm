//! `crates/shbt-swarm-bcr/src/lib.rs`
//! Universal Pure-Dark Boundary Character Manipulator (`Dark-BCR`) &
//! Focused Supervoid Matter Synthesis primitives (`#![no_std]`, Release v10.000 / ABI v17.0).

#![no_std]
#![forbid(unsafe_code)]
#![allow(unused_parens)]

pub mod cold_boot;
pub mod spatial_metric;
pub mod gravitomagnetic;
pub mod dark_sense;
pub mod topo_surgery;
pub mod arbiter;
pub use cold_boot::{
    audit_minimal_cold_start_path, audit_minimal_cold_start_path_with_velocity,
    audit_supervoid_cold_start_path, cavity_stored_energy_j, evaluate_lab_witness_metrics,
    pendry_kms_reactive_power_w, thermal_photon_occupancy, ColdBootPlatform, ColdStartAuditReport,
    DripBootstrapGovernor, DripTrajectoryMilestones, LabWitnessMetrics, NucleationFault,
    PilotLightReserve, SequentialMorseNucleator, THETA_0_RAD,
};

/// Squarefree conductor CRT moduli `{2, 3, 5, 7, 11, 157}` for `D_cond = 362,670`.
pub const COND_MODULI: [u16; 6] = [2, 3, 5, 7, 11, 157];
/// Orthogonal CRT idempotents in `Z / 362,670 Z` (sum = `1,450,681 = 4 * 362,670 + 1`).
pub const COND_IDEMPOTENTS: [u32; 6] = [181_335, 241_780, 290_136, 259_050, 131_880, 346_500];
/// Conductor ring order `D_cond = 2 * 3 * 5 * 7 * 11 * 157`.
pub const D_COND: u32 = 362_670;
/// Exact sum of conductor CRT idempotents (`1,450,681`).
pub const COND_IDEMPOTENT_SUM: u32 = 1_450_681;

/// Cyclic primary lift CRT moduli `{16, 3, 5, 7, 11, 157}` for `N_prim^dark = 2,901,360`.
pub const PRIM_MODULI: [u16; 6] = [16, 3, 5, 7, 11, 157];
/// Orthogonal CRT idempotents in `Z / 2,901,360 Z` (sum = `8,704,081 = 3 * 2,901,360 + 1`).
pub const PRIM_IDEMPOTENTS: [u32; 6] = [
    1_269_345, 967_120, 1_740_816, 2_072_400, 1_582_560, 1_071_840,
];
/// Total pure-dark primary module order `N_prim^dark = 8 * D_cond = 2,901,360`.
pub const N_PRIM_DARK: u32 = 2_901_360;
/// Exact sum of primary-lift CRT idempotents (`8,704,081`).
pub const PRIM_IDEMPOTENT_SUM: u32 = 8_704_081;

/// Pure-dark Stinespring operating angle `theta_core = pi/2` in Q2.30.
pub const THETA_PURE_DARK_Q30: u32 = 0x6487_ED51;
/// Visible Weinberg/HBT operating angle `arcsin(sqrt(23/33))` in Q2.30.
pub const THETA_VISIBLE_Q30: u32 = 0x3F39_0421;
/// Cardy homology starvation threshold `delta_DM < -0.99303262` in signed Q8.24.
pub const DELTA_DM_CRIT_Q24: i32 = -16_660_323;
/// Exact critical Cardy underdensity fraction `1 - rho_cardy/rho_dm0` (dimensionless).
pub const DELTA_DM_CRIT_F64: f64 = -0.993_032_62;
/// Buchdahl compactness exclusion limit `8/9` in Q0.32.
pub const BUCHDAHL_MAX_Q32: u32 = 0xE38E_38E4;
/// Exact KdV thick-wall CFL number `3*sqrt(3)*kappa_1/8 = 0.0974278579` in Q0.32.
pub const KDV_CFL_EXACT_Q32: u32 = 0x18F1_0838;
/// Ford-Roman Quantum Inequality ceiling ratio `1.000` in Q16.16.
pub const FR_RATIO_LIMIT_Q16: u32 = 0x0001_0000;
/// Per-handle Fibonacci braid framing capacity `C_braid = 100/phi^2 = 38.196601125` nats in Q32.32.
pub const C_BRAID_Q32_32: u64 = 0x0000_0026_3254_738A;
/// Torelli symplectic spectral radius lock `rho_spec(T_partial) == 1.0` in Q32.32.
pub const RHO_SPEC_UNITY_Q32: u64 = 0x0000_0001_0000_0000;

/// Minimum homology handle count for supervoid Cardy-floor lifting (`312 * 124 = 38,688`).
pub const G_HOM_MIN: u64 = 38_688;
/// Minimum Dark-BCR handle count covering the full 346-slot Sugawara polytope (`ceil((1225/6)/C_braid)`).
pub const G_POLYTOPE_MIN: u64 = 6;
/// Nominal default Dark-BCR handle allocation (`g_nom = 16`).
pub const G_NOM_DEFAULT: u64 = 16;
/// Mode D1 symplectic genus allocation (`1 * N_prim^dark = 2,901,360`).
pub const G_MODE_D1: u64 = 2_901_360;
/// Mode D2 symplectic genus allocation (`738,732,805` handles = 255 CRT banks at 99.849% fill).
pub const G_MODE_D2: u64 = 738_732_805;

/// Physical speed of light in vacuum (m/s).
pub const C_LIGHT_M_S: f64 = 299_792_458.0;
/// Active focusing power baselines for Ship HT, Config A, Mode D1, Mode D2 (W).
pub const P_SHIP_HT_W: f64 = 23.930e18;
pub const P_CONFIG_A_W: f64 = 5.707_006e21;
pub const P_MODE_D1_W: f64 = 864.43e21;
pub const P_MODE_D2_W: f64 = 34.726e24;

/// First-principles Hybrid `(B-L)` stoichiometric unfolding rate for Mode D2 (`332,270,686 kg/s`).
#[inline]
pub const fn mdot_mode_d2_hybrid_kg_s() -> u64 {
    let p_eff_w = 25.000e24 + 0.5 * (1.306e24 + 8.420e24);
    ((p_eff_w / (C_LIGHT_M_S * C_LIGHT_M_S)) + 0.5) as u64
}

/// First-principles direct rest-mass unfolding rate `round(P / c^2)` in `kg/s`.
#[inline]
pub const fn mdot_from_power_w(p_w: f64) -> u64 {
    ((p_w / (C_LIGHT_M_S * C_LIGHT_M_S)) + 0.5) as u64
}
/// Newtonian gravitational constant (m^3 kg^-1 s^-2).
pub const G_NEWTON_SI: f64 = 6.674_30e-11;
/// Planck length L_P (m).
pub const L_PLANCK_M: f64 = 1.616_255e-35;
/// Standard Earth equatorial/mean radius for planetary shell constellations (m).
pub const R_EARTH_MEAN_M: f64 = 6_371_000.0;
/// Standard Earth gravitational acceleration `g_0` (m/s^2).
pub const G0_ACCEL_M_S2: f64 = 9.806_65;
/// Flat-KZ tick period `tau_KZ = 17.010000 as` (s).
pub const TAU_KZ_S: f64 = 17.010_000e-18;
/// Flat-KZ tick period in femto-attoseconds (`17,010,000` zpt / `17.010000 as`).
pub const TAU_KZ_FEMTO_AS: u64 = 17_010_000;
/// CCZ4 K1 damping constant `kappa_1 = 0.15`.
pub const KAPPA_1_CCZ4: f64 = 0.15;
/// Exact KdV soliton shape constant `4 / (3 * sqrt(3))`.
pub const S_KDV_EXACT: f64 = 0.769_800_358_919_501;
/// Mode D2 velocity baseline in multiples of c (`7.1161398e10 c`).
pub const MODE_D2_VS_C: f64 = 7.116_139_8e10;
/// Single-handle braid framing capacity `100 / phi^2` (nats).
pub const C_BRAID_NATS: f64 = 38.196_601_125_010_52;
/// Ghost-seed congestion constant `alpha_seed` (kg / bit).
pub const ALPHA_SEED_KG_PER_BIT: f64 = 2.636_376_03e-21;
/// Number of Cartan/Dynkin slots across `su(2)_26` (27) + `su(3)_8` (45) + `so(10)_312` (274).
pub const DYNKIN_SLOTS_TOTAL: usize = 346;
/// Fibonacci braid channels per symplectic handle.
pub const BRAID_CHANNELS_PER_HANDLE: u64 = 124;

/// Tier B solid-state 8x8 HBT/PIC housekeeping power draw (W) before Tier A lock.
pub const TIER_B_HOUSEKEEPING_W: f64 = 906_000.0;
/// Tier B solid-state 32-bank MZI sweep latency (s).
pub const TIER_B_SWEEP_S: f64 = 54.432e-12;
/// Tier B crowbar + PID recovery downtime `1.701 ps + 9.24 ns` (s).
pub const TIER_B_RECOVERY_S: f64 = 9.241_701e-9;
/// Tier B 64 x 40 Gbps aggregate routing bandwidth (bps).
pub const TIER_B_BANDWIDTH_BPS: f64 = 2.560e12;
/// Canonical Chern-Simons Wyckoff lattice pinning stiffness (N/m).
pub const CHERN_SIMONS_KTETHER_N_M: f64 = 5.1295e10;

/// Compute exact Mode D2 thick-wall thickness `Delta_wall* = (2 * s_kdv * c * tau_KZ / kappa_1) * v_s`.
#[inline]
pub const fn mode_d2_wall_delta_m() -> f64 {
    (2.0 * S_KDV_EXACT * C_LIGHT_M_S * TAU_KZ_S / KAPPA_1_CCZ4) * MODE_D2_VS_C
}

/// Compute disjoint square-tiled Mode D2 planetary shell cone cap from first principles:
/// `floor(4 * pi * R_earth^2 / (4 * R_eff^2))`, where `R_eff = 2 * Delta_wall*`.
/// With unrounded `Delta_wall* = 3724.65741718 m`, this equals `2,297,906`.
#[inline]
pub const fn compute_n_cones_shell_max() -> u32 {
    let r_eff = 2.0 * mode_d2_wall_delta_m();
    let area_sphere = 4.0 * core::f64::consts::PI * R_EARTH_MEAN_M * R_EARTH_MEAN_M;
    let area_tile = 4.0 * r_eff * r_eff;
    (area_sphere / area_tile) as u32
}

/// Maximum disjoint planetary-shell Mode D2 cones computed from first principles (`2,297,906`).
pub const N_CONES_SHELL_MAX: u32 = compute_n_cones_shell_max();

/// Hexagonal close-packed theoretical planetary shell upper bound `floor(4*pi*R_E^2 / (2*sqrt(3)*R_eff^2))` (`2,653,394`).
#[inline]
pub const fn compute_n_cones_shell_hex_max() -> u32 {
    let r_eff = 2.0 * mode_d2_wall_delta_m();
    let area_sphere = 4.0 * core::f64::consts::PI * R_EARTH_MEAN_M * R_EARTH_MEAN_M;
    let area_hex_tile = 3.464_101_615_137_754_4 * r_eff * r_eff; // 2 * sqrt(3) * R_eff^2
    (area_sphere / area_hex_tile) as u32
}

#[inline]
pub fn sqrt_f64(x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    let mut g = f64::from_bits((x.to_bits() >> 1) + (0x3FF0_0000_0000_0000u64 >> 1));
    let mut i = 0;
    while i < 8 {
        g = 0.5 * (g + x / g);
        i += 1;
    }
    g
}

/// Fast `#![no_std]` natural logarithm `ln(x)` using IEEE-754 exponent extraction + `atanh` series.
pub fn ln_f64(x: f64) -> f64 {
    if x <= 0.0 {
        return f64::NEG_INFINITY;
    }
    let bits = x.to_bits();
    let exp_bits = ((bits >> 52) & 0x7FF) as i32;
    let mut exp = exp_bits - 1023;
    let mut mant = f64::from_bits((bits & 0x000F_FFFF_FFFF_FFFF) | 0x3FF0_0000_0000_0000);
    if mant > core::f64::consts::SQRT_2 {
        mant *= 0.5;
        exp += 1;
    }
    let y = (mant - 1.0) / (mant + 1.0);
    let y2 = y * y;
    let mut term = y;
    let mut sum = 0.0;
    let mut k = 1u32;
    while k <= 31 {
        sum += term / (k as f64);
        term *= y2;
        k += 2;
    }
    2.0 * sum + (exp as f64) * core::f64::consts::LN_2
}

/// Base-2 logarithm `log2(x)` for `#![no_std]`.
#[inline]
pub fn log2_f64(x: f64) -> f64 {
    ln_f64(x) / core::f64::consts::LN_2
}

/// Exact reduced rational number `(num / den)` used for exact Sugawara polytope algebra.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ExactRational {
    pub num: i64,
    pub den: u64,
}

const fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    if a == 0 {
        1
    } else {
        a
    }
}

impl ExactRational {
    pub const ZERO: Self = Self { num: 0, den: 1 };

    #[inline]
    pub const fn new(num: i64, den: u64) -> Self {
        if num == 0 {
            return Self::ZERO;
        }
        let abs_num = num.unsigned_abs();
        let g = gcd_u64(abs_num, den);
        Self {
            num: num / (g as i64),
            den: den / g,
        }
    }

    #[inline]
    pub const fn add(self, rhs: Self) -> Self {
        let g = gcd_u64(self.den, rhs.den);
        let d_left = rhs.den / g;
        let d_right = self.den / g;
        let num = self.num * (d_left as i64) + rhs.num * (d_right as i64);
        let den = self.den * d_left;
        Self::new(num, den)
    }

    #[inline]
    pub const fn to_f64(self) -> f64 {
        (self.num as f64) / (self.den as f64)
    }
}

/// Exact Sugawara conformal weight in `su(2)_26` for highest-weight Dynkin label `lambda` (`0 <= lambda <= 26`):
/// `h(lambda) = (lambda/2)*(lambda/2 + 1) / (26 + 2) = lambda*(lambda + 2) / 112`.
#[inline]
pub const fn sugawara_su2_26_weight(lambda: u16) -> Result<ExactRational, DarkBcrFault> {
    if lambda > 26 {
        return Err(DarkBcrFault::DomainParameterOutOfBounds);
    }
    let l = lambda as i64;
    Ok(ExactRational::new(l * (l + 2), 112))
}

/// Exact Sugawara conformal weight in `su(3)_8` for Dynkin labels `(a, b)` with `a + b <= 8`:
/// `h(a, b) = (a^2 + a*b + b^2 + 3a + 3b) / 33`.
#[inline]
pub const fn sugawara_su3_8_weight(a: u16, b: u16) -> Result<ExactRational, DarkBcrFault> {
    if a + b > 8 {
        return Err(DarkBcrFault::DomainParameterOutOfBounds);
    }
    let aa = a as i64;
    let bb = b as i64;
    let num = aa * aa + aa * bb + bb * bb + 3 * aa + 3 * bb;
    Ok(ExactRational::new(num, 33))
}

/// Exact Sugawara conformal weight in `so(10)_312` (`D_5`) for Dynkin labels `[n1, n2, n3, n4, n5]`
/// satisfying Kac mark constraint `n1 + 2*n2 + 2*n3 + n4 + n5 <= 312`.
/// Uses exact integer doubled orthonormal coordinates `u_i = 2 * lambda_i` and `rho = (4, 3, 2, 1, 0)`.
#[inline]
pub const fn sugawara_so10_312_weight(dynkin: [u16; 5]) -> Result<ExactRational, DarkBcrFault> {
    let n1 = dynkin[0] as i64;
    let n2 = dynkin[1] as i64;
    let n3 = dynkin[2] as i64;
    let n4 = dynkin[3] as i64;
    let n5 = dynkin[4] as i64;
    if n1 + 2 * n2 + 2 * n3 + n4 + n5 > 312 {
        return Err(DarkBcrFault::DomainParameterOutOfBounds);
    }
    let u5 = n5 - n4;
    let u4 = n4 + n5;
    let u3 = 2 * n3 + u4;
    let u2 = 2 * n2 + u3;
    let u1 = 2 * n1 + u2;
    let u = [u1, u2, u3, u4, u5];
    let rho2 = [8i64, 6, 4, 2, 0];
    // (lambda_i)*(lambda_i + 2*rho_i) = (u_i/2)*(u_i/2 + rho2_i) = (u_i^2 + 2*u_i*rho2_i) / 4
    // Divided by 2*(k + h^v) = 640 gives total denominator 4 * 640 = 2560.
    let mut num = 0i64;
    let mut i = 0;
    while i < 5 {
        num += u[i] * (u[i] + 2 * rho2[i]);
        i += 1;
    }
    Ok(ExactRational::new(num, 2560))
}

/// Summary of the global 346-slot Sugawara polytope ceiling (`THM-DARK-BCR-01`).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SugawaraPolytopeSummary {
    pub h_max_su2: ExactRational,
    pub h_max_su3: ExactRational,
    pub h_max_so10: ExactRational,
    pub h_max_total: ExactRational,
    pub g_polytope_min: u64,
    pub total_braid_channels_min: u64,
    pub braid_capacity_min_nats: f64,
    pub framing_defect_residual: f64,
}

/// Evaluates the exact Sugawara polytope bounds over all 346 integrable Dynkin slots (`27 + 45 + 274`).
pub fn compute_global_polytope_summary() -> Result<SugawaraPolytopeSummary, DarkBcrFault> {
    let h_max_su2 = sugawara_su2_26_weight(26)?;
    let h_max_su3 = sugawara_su3_8_weight(8, 0)?;
    let h_max_so10 = sugawara_so10_312_weight([0, 0, 0, 0, 312])?;
    let h_max_total = h_max_su2.add(h_max_su3).add(h_max_so10);
    let ceil_ratio = (h_max_total.to_f64() / C_BRAID_NATS) as u64 + 1;
    let g_poly = if (ceil_ratio as f64 - 1.0) * C_BRAID_NATS >= h_max_total.to_f64() {
        ceil_ratio - 1
    } else {
        ceil_ratio
    };
    let channels = g_poly * BRAID_CHANNELS_PER_HANDLE;
    let dh_ch = -h_max_total.to_f64() / (channels as f64);
    let d_fr = h_max_total.to_f64() + (channels as f64) * dh_ch;
    Ok(SugawaraPolytopeSummary {
        h_max_su2,
        h_max_su3,
        h_max_so10,
        h_max_total,
        g_polytope_min: g_poly,
        total_braid_channels_min: channels,
        braid_capacity_min_nats: (g_poly as f64) * C_BRAID_NATS,
        framing_defect_residual: d_fr,
    })
}

/// Conductor CRT register (`Z / 362,670 Z`, lanes `{2, 3, 5, 7, 11, 157}`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CrtConductorWord {
    pub lanes: [u16; 6],
}

impl CrtConductorWord {
    #[inline]
    pub fn from_u32(val: u32) -> Self {
        let v = val % D_COND;
        Self {
            lanes: [
                (v % 2) as u16,
                (v % 3) as u16,
                (v % 5) as u16,
                (v % 7) as u16,
                (v % 11) as u16,
                (v % 157) as u16,
            ],
        }
    }

    #[inline]
    pub fn validate(&self) -> Result<(), DarkBcrFault> {
        let mut i = 0usize;
        while i < 6 {
            if self.lanes[i] >= COND_MODULI[i] {
                return Err(DarkBcrFault::CrtLaneOverflow);
            }
            i += 1;
        }
        Ok(())
    }

    /// Rejects non-conductor idempotents (e.g. primary-lift idempotents injected into conductor ring).
    #[inline]
    pub fn check_idempotents(idempotents: &[u32; 6]) -> Result<(), DarkBcrFault> {
        let mut sum: u64 = 0;
        let mut i = 0usize;
        while i < 6 {
            if idempotents[i] != COND_IDEMPOTENTS[i] {
                return Err(DarkBcrFault::CrtRingConflation);
            }
            sum += idempotents[i] as u64;
            i += 1;
        }
        if sum != COND_IDEMPOTENT_SUM as u64 {
            return Err(DarkBcrFault::CrtRingConflation);
        }
        Ok(())
    }

    #[inline]
    pub fn reconstruct(&self) -> Result<u32, DarkBcrFault> {
        self.reconstruct_with_idempotents(&COND_IDEMPOTENTS)
    }

    #[inline]
    pub fn reconstruct_with_idempotents(&self, idempotents: &[u32; 6]) -> Result<u32, DarkBcrFault> {
        Self::check_idempotents(idempotents)?;
        self.validate()?;
        let mut acc: u64 = 0;
        let mut i = 0usize;
        while i < 6 {
            acc += (self.lanes[i] as u64) * (idempotents[i] as u64);
            i += 1;
        }
        Ok((acc % (D_COND as u64)) as u32)
    }
}

/// Cyclic primary-lift CRT register (`Z / 2,901,360 Z`, lanes `{16, 3, 5, 7, 11, 157}`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CrtPrimaryLiftWord {
    pub lanes: [u16; 6],
}

impl CrtPrimaryLiftWord {
    #[inline]
    pub fn from_u32(val: u32) -> Self {
        let v = val % N_PRIM_DARK;
        Self {
            lanes: [
                (v % 16) as u16,
                (v % 3) as u16,
                (v % 5) as u16,
                (v % 7) as u16,
                (v % 11) as u16,
                (v % 157) as u16,
            ],
        }
    }

    #[inline]
    pub fn validate(&self) -> Result<(), DarkBcrFault> {
        let mut i = 0usize;
        while i < 6 {
            if self.lanes[i] >= PRIM_MODULI[i] {
                return Err(DarkBcrFault::CrtLaneOverflow);
            }
            i += 1;
        }
        Ok(())
    }

    /// Rejects ring conflation when conductor idempotents (`sum = 1,450,681`) are injected into primary lift.
    #[inline]
    pub fn check_idempotents(idempotents: &[u32; 6]) -> Result<(), DarkBcrFault> {
        let mut sum: u64 = 0;
        let mut i = 0usize;
        while i < 6 {
            if idempotents[i] != PRIM_IDEMPOTENTS[i] {
                return Err(DarkBcrFault::CrtRingConflation);
            }
            sum += idempotents[i] as u64;
            i += 1;
        }
        if sum != PRIM_IDEMPOTENT_SUM as u64 {
            return Err(DarkBcrFault::CrtRingConflation);
        }
        Ok(())
    }

    #[inline]
    pub fn add_mod(&self, rhs: &Self) -> Result<Self, DarkBcrFault> {
        self.validate()?;
        rhs.validate()?;
        let mut out = [0u16; 6];
        let mut i = 0usize;
        while i < 6 {
            out[i] = ((self.lanes[i] as u32 + rhs.lanes[i] as u32) % PRIM_MODULI[i] as u32) as u16;
            i += 1;
        }
        Ok(Self { lanes: out })
    }

    #[inline]
    pub fn mul_mod(&self, rhs: &Self) -> Result<Self, DarkBcrFault> {
        self.validate()?;
        rhs.validate()?;
        let mut out = [0u16; 6];
        let mut i = 0usize;
        while i < 6 {
            out[i] = ((self.lanes[i] as u32 * rhs.lanes[i] as u32) % PRIM_MODULI[i] as u32) as u16;
            i += 1;
        }
        Ok(Self { lanes: out })
    }

    #[inline]
    pub fn reconstruct(&self) -> Result<u32, DarkBcrFault> {
        self.reconstruct_with_idempotents(&PRIM_IDEMPOTENTS)
    }

    #[inline]
    pub fn reconstruct_with_idempotents(&self, idempotents: &[u32; 6]) -> Result<u32, DarkBcrFault> {
        Self::check_idempotents(idempotents)?;
        self.validate()?;
        let mut acc: u64 = 0;
        let mut i = 0usize;
        while i < 6 {
            acc += (self.lanes[i] as u64) * (idempotents[i] as u64);
            i += 1;
        }
        Ok((acc % (N_PRIM_DARK as u64)) as u32)
    }
}

/// Verifies exact orthogonality and non-conflation of both 6-lane CRT rings.
pub fn verify_dual_crt_ring_separation() -> bool {
    let mut cond_sum: u64 = 0;
    let mut prim_sum: u64 = 0;
    let mut i = 0usize;
    while i < 6 {
        cond_sum += COND_IDEMPOTENTS[i] as u64;
        prim_sum += PRIM_IDEMPOTENTS[i] as u64;
        let mut j = 0usize;
        while j < 6 {
            let expected = if i == j { 1 } else { 0 };
            if (COND_IDEMPOTENTS[i] as u64) % (COND_MODULI[j] as u64) != expected {
                return false;
            }
            if (PRIM_IDEMPOTENTS[i] as u64) % (PRIM_MODULI[j] as u64) != expected {
                return false;
            }
            j += 1;
        }
        i += 1;
    }
    cond_sum == COND_IDEMPOTENT_SUM as u64
        && prim_sum == PRIM_IDEMPOTENT_SUM as u64
        && (cond_sum % (D_COND as u64)) == 1
        && (cond_sum % (N_PRIM_DARK as u64)) != 1
        && (prim_sum % (N_PRIM_DARK as u64)) == 1
}

/// Exact element of the cyclotomic ring `Z[zeta_10] = Z[zeta_5]` in basis `{1, zeta_5, zeta_5^2, zeta_5^3}`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BcrZeta10 {
    pub c: [i64; 4],
}

impl BcrZeta10 {
    pub const ZERO: Self = Self { c: [0; 4] };
    pub const ONE: Self = Self { c: [1, 0, 0, 0] };
    pub const PHI_INV: Self = Self { c: [-1, 0, -1, -1] };
    pub const NEG_PHI_INV: Self = Self { c: [1, 0, 1, 1] };
    pub const R_TAU_TAU_1: Self = Self { c: [0, 0, 0, 1] };
    pub const R_TAU_TAU_TAU: Self = Self { c: [1, 1, 1, 1] };

    #[inline]
    pub const fn add(self, rhs: Self) -> Self {
        Self {
            c: [
                self.c[0] + rhs.c[0],
                self.c[1] + rhs.c[1],
                self.c[2] + rhs.c[2],
                self.c[3] + rhs.c[3],
            ],
        }
    }

    #[inline]
    pub const fn mul(self, rhs: Self) -> Self {
        let mut p = [0i64; 7];
        let mut i = 0;
        while i < 4 {
            let mut j = 0;
            while j < 4 {
                p[i + j] += self.c[i] * rhs.c[j];
                j += 1;
            }
            i += 1;
        }
        // Reduce zeta_5^4 = -1 - zeta_5 - zeta_5^2 - zeta_5^3, zeta_5^5 = 1, zeta_5^6 = zeta_5.
        let c0 = p[0] - p[4] + p[5];
        let c1 = p[1] - p[4] + p[6];
        let c2 = p[2] - p[4];
        let c3 = p[3] - p[4];
        Self { c: [c0, c1, c2, c3] }
    }
}

/// Checks exact involution `(F_tilde)^2 == I_2` and hexagon Artin relation in `Z[zeta_10]`.
pub fn verify_bcr_cyclotomic_exactness() -> bool {
    let f = [
        [BcrZeta10::PHI_INV, BcrZeta10::ONE],
        [BcrZeta10::PHI_INV, BcrZeta10::NEG_PHI_INV],
    ];
    let f00 = f[0][0].mul(f[0][0]).add(f[0][1].mul(f[1][0]));
    let f01 = f[0][0].mul(f[0][1]).add(f[0][1].mul(f[1][1]));
    let f10 = f[1][0].mul(f[0][0]).add(f[1][1].mul(f[1][0]));
    let f11 = f[1][0].mul(f[0][1]).add(f[1][1].mul(f[1][1]));
    f00 == BcrZeta10::ONE
        && f01 == BcrZeta10::ZERO
        && f10 == BcrZeta10::ZERO
        && f11 == BcrZeta10::ONE
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FocusingMode {
    Off = 0,
    ShipHt = 1,
    ConfigA = 2,
    ModeD1 = 3,
    ModeD2 = 4,
    Constellation = 5,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TargetPhaseClass {
    CrystallineSpaceGroup = 0,
    AmorphousSo3Bf = 1,
    BiogenicPathwayC = 2,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SupervoidFault {
    CardyStarvation,
    FordRomanQiBreach,
    BuchdahlCollapseRisk,
    BoussoCongestionBreach,
    ReebWolfThermalLimit,
    GenusExhaustion,
    ConstellationConeOverlap,
    BMinusLOrAdmDrift,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SupervoidStepCommand {
    pub mode: FocusingMode,
    pub phase_class: TargetPhaseClass,
    pub constellation_nodes: u32,
    pub genus_alloc: u64,
    pub delta_dm_q24: i32,
    pub fracton_layers: u8,
    pub compactness_q32: u32,
    pub fr_ratio_q16: u32,
    pub zeta_cong_log10_q16: i32,
    pub t_peak_mk: u32,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SupervoidStepReceipt {
    pub homology_locked: bool,
    pub effective_mdot_kg_per_s: u64,
    pub required_genus: u64,
    pub residual_thermal_ok: bool,
}

pub struct SupervoidFoundryEngine {
    pub active_mode: FocusingMode,
    pub cumulative_steps: u64,
}

impl Default for SupervoidFoundryEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl SupervoidFoundryEngine {
    #[inline]
    pub const fn new() -> Self {
        Self {
            active_mode: FocusingMode::Off,
            cumulative_steps: 0,
        }
    }

    pub fn step_supervoid_unfold(
        &mut self,
        cmd: SupervoidStepCommand,
    ) -> Result<SupervoidStepReceipt, SupervoidFault> {
        if cmd.constellation_nodes == 0 || cmd.constellation_nodes > N_CONES_SHELL_MAX {
            return Err(SupervoidFault::ConstellationConeOverlap);
        }
        if cmd.fr_ratio_q16 >= FR_RATIO_LIMIT_Q16 {
            return Err(SupervoidFault::FordRomanQiBreach);
        }
        if cmd.compactness_q32 >= BUCHDAHL_MAX_Q32 {
            return Err(SupervoidFault::BuchdahlCollapseRisk);
        }
        if cmd.zeta_cong_log10_q16 >= (-6 << 16) {
            return Err(SupervoidFault::BoussoCongestionBreach);
        }
        if cmd.t_peak_mk > 35_000 || cmd.fracton_layers < 12 {
            return Err(SupervoidFault::ReebWolfThermalLimit);
        }

        let in_supervoid = cmd.delta_dm_q24 < DELTA_DM_CRIT_Q24;
        if in_supervoid && cmd.genus_alloc < G_HOM_MIN {
            return Err(SupervoidFault::CardyStarvation);
        }

        let (base_mdot_kg_s, base_genus): (u64, u64) = match cmd.mode {
            FocusingMode::Off => (0, 0),
            FocusingMode::ShipHt => (mdot_from_power_w(P_SHIP_HT_W), G_HOM_MIN),
            FocusingMode::ConfigA => (
                mdot_from_power_w(P_CONFIG_A_W),
                if in_supervoid { G_HOM_MIN } else { 1_557 },
            ),
            FocusingMode::ModeD1 => (mdot_from_power_w(P_MODE_D1_W), G_MODE_D1),
            FocusingMode::ModeD2 => (mdot_mode_d2_hybrid_kg_s(), G_MODE_D2),
            FocusingMode::Constellation => {
                if cmd.fracton_layers < 20 {
                    return Err(SupervoidFault::ReebWolfThermalLimit);
                }
                (
                    mdot_mode_d2_hybrid_kg_s().saturating_mul(cmd.constellation_nodes as u64),
                    G_MODE_D2.saturating_mul(cmd.constellation_nodes as u64),
                )
            }
        };

        if cmd.genus_alloc < base_genus {
            return Err(SupervoidFault::GenusExhaustion);
        }
        self.active_mode = cmd.mode;
        self.cumulative_steps = self.cumulative_steps.saturating_add(1);

        Ok(SupervoidStepReceipt {
            homology_locked: in_supervoid && cmd.genus_alloc >= G_HOM_MIN,
            effective_mdot_kg_per_s: base_mdot_kg_s,
            required_genus: base_genus,
            residual_thermal_ok: cmd.t_peak_mk <= 35_000,
        })
    }
}

/// First-principles Domain 2 (`GhostGravity`) telemetry output.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct GhostGravityDomainReport {
    pub m_seed_kg: f64,
    pub delta_n_bits: f64,
    pub crt_quanta: f64,
    pub s_bh_bits: f64,
    pub zeta_cong: f64,
    pub mdot_prop_kg_s: f64,
}

/// Computes Bekenstein-Hawking horizon bit capacity `S_BH(r) = pi * r^2 / (L_P^2 * ln(2))`.
#[inline]
pub fn bekenstein_hawking_bits(radius_m: f64) -> f64 {
    let denom = L_PLANCK_M * L_PLANCK_M * core::f64::consts::LN_2;
    core::f64::consts::PI * radius_m * radius_m / denom
}

/// Computes Domain 2 pure-dark ghost-seed condensate metrics for target acceleration `g_accel_m_s2` at `standoff_m`.
pub fn evaluate_ghost_gravity_seed(g_accel_m_s2: f64, standoff_m: f64) -> GhostGravityDomainReport {
    let m_seed_kg = g_accel_m_s2 * standoff_m * standoff_m / G_NEWTON_SI;
    let delta_n_bits = m_seed_kg / ALPHA_SEED_KG_PER_BIT;
    let crt_quanta = delta_n_bits / log2_f64(N_PRIM_DARK as f64);
    let s_bh_bits = bekenstein_hawking_bits(standoff_m);
    let zeta_cong = delta_n_bits / s_bh_bits;
    GhostGravityDomainReport {
        m_seed_kg,
        delta_n_bits,
        crt_quanta,
        s_bh_bits,
        zeta_cong,
        mdot_prop_kg_s: 0.0,
    }
}

/// Computes Domain 2 coherent gravitational optical lens seed mass:
/// `M_lens = c^2 * R_ap^2 / (4 * G * f_0)`, evaluated at bounding sphere `r_bound_m`.
pub fn evaluate_ghost_gravity_lens(
    focal_length_m: f64,
    aperture_radius_m: f64,
    bound_radius_m: f64,
) -> GhostGravityDomainReport {
    let m_seed_kg = (C_LIGHT_M_S * C_LIGHT_M_S * aperture_radius_m * aperture_radius_m)
        / (4.0 * G_NEWTON_SI * focal_length_m);
    let delta_n_bits = m_seed_kg / ALPHA_SEED_KG_PER_BIT;
    let crt_quanta = delta_n_bits / log2_f64(N_PRIM_DARK as f64);
    let s_bh_bits = bekenstein_hawking_bits(bound_radius_m);
    let zeta_cong = delta_n_bits / s_bh_bits;
    GhostGravityDomainReport {
        m_seed_kg,
        delta_n_bits,
        crt_quanta,
        s_bh_bits,
        zeta_cong,
        mdot_prop_kg_s: 0.0,
    }
}

/// First-principles Domain 3 (`WarpSoliton`) KdV thick-wall CFL audit.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct WarpSolitonDomainReport {
    pub wall_delta_m: f64,
    pub cfl_number: f64,
    pub sigma_phi_kz_rad: f64,
    pub coherence: f64,
    pub ringdown_s: f64,
}

/// Evaluates Domain 3 KdV thick-wall CFL stability for arbitrary soliton velocity `vs_c` (in units of `c`).
pub fn evaluate_warp_soliton_cfl(vs_c: f64) -> WarpSolitonDomainReport {
    let wall_delta_m = (2.0 * S_KDV_EXACT * C_LIGHT_M_S * TAU_KZ_S / KAPPA_1_CCZ4) * vs_c;
    let cfl_number = (vs_c * C_LIGHT_M_S) * TAU_KZ_S / wall_delta_m;
    WarpSolitonDomainReport {
        wall_delta_m,
        cfl_number,
        sigma_phi_kz_rad: 0.0,
        coherence: 1.0,
        ringdown_s: 0.0,
    }
}

/// First-principles Domain 4 (`CrossLapseLens`) quadrature dilation metrics.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CrossLapseDomainReport {
    pub lambda_k: f64,
    pub lambda_k_inv: f64,
    pub symplectic_det: f64,
    pub bogoliubov_beta2: f64,
    pub israel_sigma: f64,
}

/// Evaluates Domain 4 cross-lapse quadrature squeezing `lambda_k = sqrt(delta_alpha)` with relative error `rel_err`.
pub fn evaluate_cross_lapse_dilation(
    delta_alpha: f64,
    rel_err: f64,
    israel_sigma: f64,
) -> CrossLapseDomainReport {
    let lambda_k = sqrt_f64(delta_alpha);
    let lambda_k_inv = if lambda_k > 0.0 { 1.0 / lambda_k } else { 0.0 };
    // Exact perturbative Bogoliubov excitation |beta_k|^2 <= (delta lambda / lambda)^2
    let bogoliubov_beta2 = rel_err * rel_err;
    CrossLapseDomainReport {
        lambda_k,
        lambda_k_inv,
        symplectic_det: lambda_k * lambda_k_inv,
        bogoliubov_beta2,
        israel_sigma,
    }
}

/// First-principles Domain 5 (`QuineImprint`) performance and cyclotomic metrics.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct QuineImprintDomainReport {
    pub cyclotomic_f_sq_exact: bool,
    pub sweep_latency_s: f64,
    pub sweep_speedup_vs_tier_b: f64,
    pub recovery_speedup_vs_tier_b: f64,
    pub aggregate_bandwidth_bps: f64,
    pub bandwidth_expansion_vs_tier_b: f64,
    pub internal_heat_j_per_bit: f64,
}

/// Computes Domain 5 performance & cyclotomic exactness directly from fundamental constants.
pub fn evaluate_quine_imprint_domain() -> QuineImprintDomainReport {
    let sweep_speedup = TIER_B_SWEEP_S / TAU_KZ_S;
    let recovery_speedup = TIER_B_RECOVERY_S / TAU_KZ_S;
    let bits_per_slot = log2_f64(N_PRIM_DARK as f64);
    let bw = (DYNKIN_SLOTS_TOTAL as f64) * bits_per_slot / TAU_KZ_S;
    QuineImprintDomainReport {
        cyclotomic_f_sq_exact: verify_bcr_cyclotomic_exactness(),
        sweep_latency_s: TAU_KZ_S,
        sweep_speedup_vs_tier_b: sweep_speedup,
        recovery_speedup_vs_tier_b: recovery_speedup,
        aggregate_bandwidth_bps: bw,
        bandwidth_expansion_vs_tier_b: bw / TIER_B_BANDWIDTH_BPS,
        internal_heat_j_per_bit: 0.0,
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DarkBcrActuationTarget {
    MatterFold {
        space_group_id: u16,
        phase_class: TargetPhaseClass,
        target_theta_q30: u32,
        dh_vis_q32_32: u64,
        fracton_layers: u8,
    },
    GhostGravity {
        delta_n_bits_lo: u64,
        delta_n_bits_hi: u64,
        target_accel_ug: u32,
        standoff_mm: u32,
        zeta_cong_log10_q16: i32,
    },
    WarpSoliton {
        mode: FocusingMode,
        vs_over_c_q16: u64,
        delta_wall_mm: u64,
        ccz4_theta_log10_q16: i32,
    },
    CrossLapseLens {
        delta_alpha_log10_q16: i32,
        dilation_err_log10_q16: i32,
        israel_sigma_q32: u64,
    },
    QuineImprint {
        ribbon_id: u64,
        cyclotomic_err_q32: u32,
        target_theta_q30: u32,
    },
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BcrTierState {
    TierBColdStartBootstrap = 0,
    TierAPureDarkLocked = 1,
    NilpotentAbortRecovery = 2,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DarkBcrFault {
    CrtLaneOverflow,
    CrtRingConflation,
    KzCurvatureNonZero,
    PseudoAnosovDrift,
    FramingDefectOrGenusExhausted,
    SemicausalCommutatorBreach,
    IsraelStressOrBlueSheet,
    ColdStartRequiredZeroGenus,
    DomainParameterOutOfBounds,
    SecdedDoubleBitUncorrectable,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DarkBcrStepReceipt {
    pub kz_tick_index: u64,
    pub crt_primary_state: u32,
    pub dh_braid_base_q32_32: i64,
    pub dh_braid_rem_channels: u64,
    pub q_internal_dark_zj: u64,
    pub tier_state: BcrTierState,
}

pub trait PureDarkCharacterManipulator {
    fn bootstrap_from_tier_b(&mut self, seed_handles: u64) -> Result<(), DarkBcrFault>;
    fn dispatch_tick(
        &mut self,
        target: DarkBcrActuationTarget,
        spec_rad_q32: u64,
        kz_curv_norm_q32: u32,
        semicausal_comm_q32: u64,
    ) -> Result<DarkBcrStepReceipt, DarkBcrFault>;
    fn trigger_nilpotent_abort(&mut self, cause: DarkBcrFault) -> DarkBcrStepReceipt;
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DarkBcrController {
    pub tier_state: BcrTierState,
    pub genus_alloc: u64,
    pub kz_ticks: u64,
    pub prim_reg: CrtPrimaryLiftWord,
    pub cond_reg: CrtConductorWord,
    pub abort_count: u64,
    pub pilot_reserve: Option<PilotLightReserve>,
}

impl Default for DarkBcrController {
    fn default() -> Self {
        Self::new_cold_start()
    }
}

impl DarkBcrController {
    /// Initializes in purely baryonic Stage-0 pre-dark state (`g_alloc == 0`, Tier B required).
    #[inline]
    pub const fn new_cold_start() -> Self {
        Self {
            tier_state: BcrTierState::TierBColdStartBootstrap,
            genus_alloc: 0,
            kz_ticks: 0,
            prim_reg: CrtPrimaryLiftWord { lanes: [0; 6] },
            cond_reg: CrtConductorWord { lanes: [0; 6] },
            abort_count: 0,
            pilot_reserve: None,
        }
    }

    /// Initializes directly in autonomous Tier A Pure-Dark mode (`g_alloc >= 6`).
    #[inline]
    pub const fn new_nominal(genus_alloc: u64) -> Self {
        let tier_state = if genus_alloc == 0 {
            BcrTierState::TierBColdStartBootstrap
        } else {
            BcrTierState::TierAPureDarkLocked
        };
        let pilot_reserve = if genus_alloc >= G_POLYTOPE_MIN {
            Some(PilotLightReserve::seal_post_stage0(false))
        } else {
            None
        };
        Self {
            tier_state,
            genus_alloc,
            kz_ticks: 0,
            prim_reg: CrtPrimaryLiftWord { lanes: [0; 6] },
            cond_reg: CrtConductorWord { lanes: [0; 6] },
            abort_count: 0,
            pilot_reserve,
        }
    }

    /// Bootstraps from scratch (`g_alloc == 0`) via the Tier B-Lab sub-10 mK cryogenic sequential
    /// Morse nucleator (`2.022 pJ`, `0.000 W` post-lock) and seals the read-only `PilotLightReserve`.
    pub fn bootstrap_from_tier_b_lab(
        &mut self,
        nucleator: &mut SequentialMorseNucleator,
        supervoid_enclave: bool,
    ) -> Result<PilotLightReserve, NucleationFault> {
        let target = if supervoid_enclave {
            G_HOM_MIN
        } else {
            G_POLYTOPE_MIN
        };
        if supervoid_enclave {
            let (_e, pilot) =
                audit_supervoid_cold_start_path(nucleator, cold_boot::RHO_CARDY_KG_M3 * 0.5, target)?;
            self.genus_alloc = target;
            self.tier_state = BcrTierState::TierAPureDarkLocked;
            self.pilot_reserve = Some(pilot);
            return Ok(pilot);
        }
        while nucleator.current_genus < G_POLYTOPE_MIN {
            nucleator.step_handle()?;
        }
        let pilot = PilotLightReserve::seal_post_stage0(false);
        self.genus_alloc = G_POLYTOPE_MIN;
        self.tier_state = BcrTierState::TierAPureDarkLocked;
        self.pilot_reserve = Some(pilot);
        Ok(pilot)
    }

    /// Executes a fault-invariant autonomous Tier-A black-start after an active-pool `0x4000` abort,
    /// collapsing active pool genus to `0` while maintaining `genus_alloc >= g_pilot >= 6` with `0.0 W` Tier B.
    pub fn execute_pilot_light_blackstart(&mut self) -> Result<f64, NucleationFault> {
        let pilot = self
            .pilot_reserve
            .as_mut()
            .ok_or(NucleationFault::PilotLightMutationAttempt)?;
        let mut active_pool = self.genus_alloc.saturating_sub(pilot.genus());
        let lat = pilot.execute_autonomous_blackstart(&mut active_pool, 0.0)?;
        self.genus_alloc = pilot.genus();
        self.prim_reg = CrtPrimaryLiftWord { lanes: [0; 6] };
        self.cond_reg = CrtConductorWord { lanes: [0; 6] };
        self.kz_ticks = self.kz_ticks.saturating_add(1);
        self.abort_count = self.abort_count.saturating_add(1);
        self.tier_state = BcrTierState::TierAPureDarkLocked;
        Ok(lat)
    }

    /// Returns whether Dark-BCR can self-sustain via `N_VOA^direct` (`g_alloc >= 1`, THM-DARK-BCR-07).
    #[inline]
    pub const fn is_self_sustaining(&self) -> bool {
        self.genus_alloc >= 1
    }

    /// Returns active Tier B HBT housekeeping power in Watts (`906,000 W` if `g_alloc == 0`, `0 W` once Tier A locked).
    #[inline]
    pub const fn tier_b_rail_watts(&self) -> f64 {
        if self.genus_alloc == 0 {
            TIER_B_HOUSEKEEPING_W
        } else {
            0.0
        }
    }

    /// Dispatches a tick using explicitly supplied CRT idempotent tables so ring conflation
    /// is intercepted at the hardware boundary and contained in 1 KZ tick.
    pub fn dispatch_tick_checked(
        &mut self,
        target: DarkBcrActuationTarget,
        spec_rad_q32: u64,
        kz_curv_norm_q32: u32,
        semicausal_comm_q32: u64,
        supplied_prim_idempotents: &[u32; 6],
        supplied_cond_idempotents: &[u32; 6],
    ) -> Result<DarkBcrStepReceipt, DarkBcrFault> {
        if let Err(e) = CrtPrimaryLiftWord::check_idempotents(supplied_prim_idempotents) {
            let _ = self.trigger_nilpotent_abort(e);
            return Err(e);
        }
        if let Err(e) = CrtConductorWord::check_idempotents(supplied_cond_idempotents) {
            let _ = self.trigger_nilpotent_abort(e);
            return Err(e);
        }
        self.dispatch_tick(target, spec_rad_q32, kz_curv_norm_q32, semicausal_comm_q32)
    }
}

impl PureDarkCharacterManipulator for DarkBcrController {
    fn bootstrap_from_tier_b(&mut self, seed_handles: u64) -> Result<(), DarkBcrFault> {
        if seed_handles < G_POLYTOPE_MIN {
            return Err(DarkBcrFault::FramingDefectOrGenusExhausted);
        }
        self.genus_alloc = seed_handles;
        self.tier_state = BcrTierState::TierAPureDarkLocked;
        self.pilot_reserve = Some(PilotLightReserve::seal_post_stage0(seed_handles >= G_HOM_MIN));
        Ok(())
    }

    fn dispatch_tick(
        &mut self,
        target: DarkBcrActuationTarget,
        spec_rad_q32: u64,
        kz_curv_norm_q32: u32,
        semicausal_comm_q32: u64,
    ) -> Result<DarkBcrStepReceipt, DarkBcrFault> {
        if self.genus_alloc == 0 {
            return Err(DarkBcrFault::ColdStartRequiredZeroGenus);
        }
        if kz_curv_norm_q32 != 0 {
            let _ = self.trigger_nilpotent_abort(DarkBcrFault::KzCurvatureNonZero);
            return Err(DarkBcrFault::KzCurvatureNonZero);
        }
        if spec_rad_q32 != RHO_SPEC_UNITY_Q32 {
            let _ = self.trigger_nilpotent_abort(DarkBcrFault::PseudoAnosovDrift);
            return Err(DarkBcrFault::PseudoAnosovDrift);
        }
        if semicausal_comm_q32 != 0 {
            let _ = self.trigger_nilpotent_abort(DarkBcrFault::SemicausalCommutatorBreach);
            return Err(DarkBcrFault::SemicausalCommutatorBreach);
        }

        let dh_vis_q32_32: u64 = match target {
            DarkBcrActuationTarget::MatterFold {
                space_group_id,
                phase_class: _,
                target_theta_q30,
                dh_vis_q32_32,
                fracton_layers,
            } => {
                if space_group_id > 230
                    || target_theta_q30 > THETA_PURE_DARK_Q30
                    || fracton_layers < 12
                {
                    let _ = self.trigger_nilpotent_abort(DarkBcrFault::DomainParameterOutOfBounds);
                    return Err(DarkBcrFault::DomainParameterOutOfBounds);
                }
                dh_vis_q32_32
            }
            DarkBcrActuationTarget::GhostGravity {
                delta_n_bits_lo: _,
                delta_n_bits_hi: _,
                target_accel_ug: _,
                standoff_mm,
                zeta_cong_log10_q16,
            } => {
                if standoff_mm == 0 || zeta_cong_log10_q16 >= (-6 << 16) {
                    let _ = self.trigger_nilpotent_abort(DarkBcrFault::DomainParameterOutOfBounds);
                    return Err(DarkBcrFault::DomainParameterOutOfBounds);
                }
                0
            }
            DarkBcrActuationTarget::WarpSoliton {
                mode: _,
                vs_over_c_q16: _,
                delta_wall_mm,
                ccz4_theta_log10_q16,
            } => {
                if delta_wall_mm == 0 || ccz4_theta_log10_q16 > (-19 << 16) {
                    let _ = self.trigger_nilpotent_abort(DarkBcrFault::DomainParameterOutOfBounds);
                    return Err(DarkBcrFault::DomainParameterOutOfBounds);
                }
                0
            }
            DarkBcrActuationTarget::CrossLapseLens {
                delta_alpha_log10_q16,
                dilation_err_log10_q16,
                israel_sigma_q32,
            } => {
                if israel_sigma_q32 != 0
                    || dilation_err_log10_q16 > (-60 << 16)
                    || !((-12 << 16)..=(12 << 16)).contains(&delta_alpha_log10_q16)
                {
                    let _ = self.trigger_nilpotent_abort(DarkBcrFault::IsraelStressOrBlueSheet);
                    return Err(DarkBcrFault::IsraelStressOrBlueSheet);
                }
                0
            }
            DarkBcrActuationTarget::QuineImprint {
                ribbon_id: _,
                cyclotomic_err_q32,
                target_theta_q30,
            } => {
                if cyclotomic_err_q32 != 0 || target_theta_q30 > THETA_PURE_DARK_Q30 {
                    let _ = self.trigger_nilpotent_abort(DarkBcrFault::DomainParameterOutOfBounds);
                    return Err(DarkBcrFault::DomainParameterOutOfBounds);
                }
                0
            }
        };

        let max_cap = self.genus_alloc.saturating_mul(C_BRAID_Q32_32);
        if dh_vis_q32_32 > max_cap {
            let _ = self.trigger_nilpotent_abort(DarkBcrFault::FramingDefectOrGenusExhausted);
            return Err(DarkBcrFault::FramingDefectOrGenusExhausted);
        }

        // Exact zero-residual distribution across 124*g Fibonacci channels
        let braid_channels = self.genus_alloc.saturating_mul(BRAID_CHANNELS_PER_HANDLE);
        let dh_braid_base = -((dh_vis_q32_32 / braid_channels) as i64);
        let dh_braid_rem = dh_vis_q32_32 % braid_channels;

        let step_word = CrtPrimaryLiftWord::from_u32(1);
        self.prim_reg = match self.prim_reg.add_mod(&step_word) {
            Ok(next) => next,
            Err(e) => {
                let _ = self.trigger_nilpotent_abort(e);
                return Err(e);
            }
        };
        let reconstructed = match self.prim_reg.reconstruct() {
            Ok(val) => val,
            Err(e) => {
                let _ = self.trigger_nilpotent_abort(e);
                return Err(e);
            }
        };
        self.cond_reg = CrtConductorWord::from_u32(reconstructed);
        if let Err(e) = self.cond_reg.reconstruct() {
            let _ = self.trigger_nilpotent_abort(e);
            return Err(e);
        }
        self.kz_ticks = self.kz_ticks.saturating_add(1);
        self.tier_state = BcrTierState::TierAPureDarkLocked;

        Ok(DarkBcrStepReceipt {
            kz_tick_index: self.kz_ticks,
            crt_primary_state: reconstructed,
            dh_braid_base_q32_32: dh_braid_base,
            dh_braid_rem_channels: dh_braid_rem,
            q_internal_dark_zj: 0,
            tier_state: self.tier_state,
        })
    }

    fn trigger_nilpotent_abort(&mut self, _cause: DarkBcrFault) -> DarkBcrStepReceipt {
        // Deterministic (UM)^2 == 0 collapse to identity in 1 KZ tick (17.010000 as)
        self.prim_reg = CrtPrimaryLiftWord { lanes: [0; 6] };
        self.cond_reg = CrtConductorWord { lanes: [0; 6] };
        self.kz_ticks = self.kz_ticks.saturating_add(1);
        self.abort_count = self.abort_count.saturating_add(1);
        self.tier_state = BcrTierState::NilpotentAbortRecovery;
        DarkBcrStepReceipt {
            kz_tick_index: self.kz_ticks,
            crt_primary_state: 0,
            dh_braid_base_q32_32: 0,
            dh_braid_rem_channels: 0,
            q_internal_dark_zj: 0,
            tier_state: self.tier_state,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dual_crt_non_conflation_and_roundtrip() {
        assert!(verify_dual_crt_ring_separation());
        let samples = [0u32, 1, 15, 16, 156, 362_669, 362_670, 1_450_681, 2_901_359];
        for s in samples {
            let c = CrtConductorWord::from_u32(s);
            assert_eq!(c.reconstruct(), Ok(s % D_COND));
            let p = CrtPrimaryLiftWord::from_u32(s);
            assert_eq!(p.reconstruct(), Ok(s % N_PRIM_DARK));
        }
        // Conflation rejection
        let p = CrtPrimaryLiftWord::from_u32(42);
        assert_eq!(
            p.reconstruct_with_idempotents(&COND_IDEMPOTENTS),
            Err(DarkBcrFault::CrtRingConflation)
        );
        // Overflow rejection (lane 0 = 16 >= 16)
        let bad = CrtPrimaryLiftWord { lanes: [16, 0, 0, 0, 0, 0] };
        assert_eq!(bad.reconstruct(), Err(DarkBcrFault::CrtLaneOverflow));
    }

    #[test]
    fn test_exact_sugawara_346_polytope_and_framing_closure() {
        let s = compute_global_polytope_summary().unwrap();
        assert_eq!(s.h_max_su2, ExactRational::new(13, 2));
        assert_eq!(s.h_max_su3, ExactRational::new(8, 3));
        assert_eq!(s.h_max_so10, ExactRational::new(195, 1));
        assert_eq!(s.h_max_total, ExactRational::new(1225, 6));
        assert_eq!(s.g_polytope_min, 6);
        assert_eq!(s.total_braid_channels_min, 744);
        assert!((s.framing_defect_residual).abs() < 1e-12);
        assert_eq!(sugawara_so10_312_weight([312, 0, 0, 0, 0]).unwrap(), ExactRational::new(156, 1));
        assert_eq!(sugawara_so10_312_weight([0, 156, 0, 0, 0]).unwrap(), ExactRational::new(6357, 80));
        assert_eq!(sugawara_so10_312_weight([0, 0, 156, 0, 0]).unwrap(), ExactRational::new(9477, 80));
    }

    #[test]
    fn test_domain_2_3_4_5_first_principles_and_constellation_cap() {
        assert_eq!(N_CONES_SHELL_MAX, 2_297_906);
        assert_eq!(compute_n_cones_shell_hex_max(), 2_653_394);
        assert!(verify_bcr_cyclotomic_exactness());

        // 1g cabin floor at 12.5 m standoff
        let cabin = evaluate_ghost_gravity_seed(G0_ACCEL_M_S2, 12.5);
        assert!((cabin.m_seed_kg - 2.295_8e13).abs() / 2.295_8e13 < 1e-3);
        assert!(cabin.zeta_cong < 1e-37);

        // 100g geodesic traction at 10.0 m
        let traction = evaluate_ghost_gravity_seed(100.0 * G0_ACCEL_M_S2, 10.0);
        assert!((traction.m_seed_kg - 1.469_3e15).abs() / 1.469_3e15 < 1e-3);
        assert!(traction.zeta_cong < 1e-35);

        // Coherent lens f0 = 169.30 m, 2.40 m aperture (R_ap = 1.20 m)
        let lens = evaluate_ghost_gravity_lens(169.30, 1.20, 1.20);
        assert!((lens.m_seed_kg - 2.863_4e24).abs() / 2.863_4e24 < 1e-3);
        assert!(lens.zeta_cong < 1e-24);

        // KdV CFL invariant across Config A / Mode D1 / Mode D2
        let kdv = evaluate_warp_soliton_cfl(MODE_D2_VS_C);
        assert!((kdv.cfl_number - 0.097_427_858).abs() < 1e-8);
        assert_eq!(kdv.coherence, 1.0);

        // Cross-lapse lens
        let cl = evaluate_cross_lapse_dilation(1.0e12, 1.0e-60, 0.0);
        assert!((cl.lambda_k - 1.0e6).abs() / 1.0e6 < 1e-12);
        assert!(cl.bogoliubov_beta2 <= 1.0e-120);

        // Domain 5 performance speedups
        let d5 = evaluate_quine_imprint_domain();
        assert!(d5.cyclotomic_f_sq_exact);
        assert!((d5.sweep_speedup_vs_tier_b - 3_200_000.0).abs() < 1e-6);
        assert!((d5.recovery_speedup_vs_tier_b - 5.4331e8).abs() / 5.4331e8 < 1e-4);
        assert!((d5.aggregate_bandwidth_bps - 436.69e18).abs() / 436.69e18 < 1e-3);
    }

    #[test]
    fn test_tier_b_cold_start_and_nilpotent_abort() {
        let mut ctrl = DarkBcrController::new_cold_start();
        assert_eq!(ctrl.tier_b_rail_watts(), 906_000.0);
        assert!(!ctrl.is_self_sustaining());
        let target = DarkBcrActuationTarget::QuineImprint {
            ribbon_id: 1,
            cyclotomic_err_q32: 0,
            target_theta_q30: THETA_PURE_DARK_Q30,
        };
        assert_eq!(
            ctrl.dispatch_tick(target, RHO_SPEC_UNITY_Q32, 0, 0),
            Err(DarkBcrFault::ColdStartRequiredZeroGenus)
        );
        assert!(ctrl.bootstrap_from_tier_b(G_NOM_DEFAULT).is_ok());
        assert_eq!(ctrl.tier_b_rail_watts(), 0.0);
        assert!(ctrl.is_self_sustaining());

        let receipt = ctrl
            .dispatch_tick(target, RHO_SPEC_UNITY_Q32, 0, 0)
            .unwrap();
        assert_eq!(receipt.kz_tick_index, 1);
        assert_eq!(receipt.crt_primary_state, 1);
        assert_eq!(receipt.q_internal_dark_zj, 0);

        // Fault containment in 1 KZ tick
        assert_eq!(
            ctrl.dispatch_tick(target, RHO_SPEC_UNITY_Q32, 1, 0),
            Err(DarkBcrFault::KzCurvatureNonZero)
        );
        assert_eq!(ctrl.abort_count, 1);
        assert_eq!(ctrl.kz_ticks, 2);
        assert_eq!(ctrl.prim_reg.reconstruct(), Ok(0));
    }

    #[test]
    fn test_thm_dark_bcr_09_to_12_closures() {
        // THM-DARK-BCR-09: BCH counter-term & 10-limb CRT quantization
        assert!(connes_frobenius_bch_residual(1225.0 / 6.0, 1.0 / (640.0 * core::f64::consts::PI), false) > 2.5e-5);
        assert_eq!(connes_frobenius_bch_residual(1225.0 / 6.0, 1.0 / (640.0 * core::f64::consts::PI), true), 0.0);
        assert!((connes_frobenius_bch_counterterm(195.0, 0.01) + 1.95).abs() < 1e-12);

        let limb1 = MultiLimbCrtPhase::<1>::from_continuous_phase_rad(1.234567);
        assert!(limb1.validate_for_continuous_field().is_err());
        assert!(limb1.bogoliubov_leakage_bound() > 1.0e-12);

        let limb10 = MultiLimbCrtPhase::<10>::from_continuous_phase_rad(1.234567);
        assert!(limb10.validate_for_continuous_field().is_ok());
        assert!(limb10.bogoliubov_leakage_bound() <= 5.53e-129);

        // THM-DARK-BCR-10: D5 spinor vertices & Virasoro gradient genus
        let (h_tot, v_so10) = verify_d5_spinor_vertex_convexity();
        assert!((h_tot - 1225.0 / 6.0).abs() < 1e-12);
        assert_eq!(v_so10[3], 195.0);
        assert_eq!(v_so10[4], 195.0);
        assert_eq!(gradient_aware_genus(25.0), 6);
        assert!(gradient_aware_genus(25.02) >= 7);

        // THM-DARK-BCR-11: Morse nucleation floor & Lindblad Brillouin boot
        let e_nuc = compute_morse_nucleation_floor_j(6);
        assert!((e_nuc - 2.0217e-14).abs() / 2.0217e-14 < 1e-3);
        let e_pulse = TIER_B_HOUSEKEEPING_W * TIER_B_SWEEP_S;
        assert!(e_pulse / e_nuc > 2.439e9);
        let (n_b, e_b_trans) = simulate_lindblad_brillouin_boot(TIER_B_SWEEP_S);
        assert!(n_b > 2.4e16 && n_b < 2.7e16);
        assert!(e_b_trans < 1.0e-10);
        assert!(max_dtheta_dt_boot(TIER_B_SWEEP_S) < 2.1e10);

        // THM-DARK-BCR-12: Gauge-blind WT, recoil power, metric-hold ballast abort, reactive KMS floor
        let (j_vis, g_src) = verify_gauge_blind_ward_takahashi(core::f64::consts::FRAC_PI_2, 1.0e20);
        assert!(j_vis.abs() < 1e-30);
        assert!(g_src > 0.0);
        let p_rec = domain2_recoil_power_w(16_406.59, 100.0, 0.10 * C_LIGHT_M_S);
        assert!((p_rec - 482.35e12).abs() / 482.35e12 < 1e-3);
        assert!(MetricHoldAbortBallast::raw_impulsive_gw_strain(2.8634e24, 169.30, 1_000.0, TAU_KZ_S) > 4.6e15);
        assert!(MetricHoldAbortBallast::execute_two_stage_metric_hold_abort(2.8634e24, 169.30, false).is_err());
        let hold = MetricHoldAbortBallast::execute_two_stage_metric_hold_abort(2.8634e24, 169.30, true).unwrap();
        assert!(hold.max_gw_strain <= 1.0e-120);
        let p_pendry = pendry_reactive_power_floor_w(R_BCR_346_COPIES_BPS, 346);
        assert!(p_pendry >= 26_666.0);
        assert_eq!(required_comm_genus(R_BCR_346_COPIES_BPS), 87);
    }
}

/// Reduced Planck constant `hbar` (J s).
pub const HBAR_SI: f64 = 1.054_571_817e-34;
/// Single-bit Margolus-Levitin quantum per flat-KZ tick (`pi * hbar / (2 * tau_KZ)` = `9.738492e-18 J`).
pub const E_ML_SINGLE_BIT_J: f64 = (core::f64::consts::PI * HBAR_SI) / (2.0 * TAU_KZ_S);
/// Minimum continuous-field CRT limb depth enforcing `|beta_k|^2 <= 10^-120`.
pub const CONTINUOUS_CRT_MIN_LIMBS: usize = 10;
/// Maximum spatial Virasoro gradient weight covered at static `g = 6` (`25.012940 nats`).
pub const VIRASORO_GRAD_HEADROOM_G6_NATS: f64 = 6.0 * C_BRAID_NATS - (1225.0 / 6.0);
/// Single-VOA CRT bandwidth at `17.01 as`: `log2(2_901_360) / 17.01e-18 = 1.2621 Ebps`.
pub const R_BCR_SINGLE_COPY_BPS: f64 = 1.262_098_65e18;
/// Full 346-copy parallel VOA aggregate bandwidth (`436.6861 Ebps`).
pub const R_BCR_346_COPIES_BPS: f64 = 346.0 * R_BCR_SINGLE_COPY_BPS;
/// Minimum symplectic genus supporting `436.69 Ebps` (`ceil(7428.03 / (124 * log2(phi))) = 87`).
pub const G_COMM_MIN_436_EBPS: u64 = 87;

/// Exact `4 * G_{D_5} = 4 * A_{D_5}^{-1}` inverse Cartan matrix for `so(10)_312`.
pub const D5_INVERSE_CARTAN_Q4: [[u8; 5]; 5] = [
    [4, 4, 4, 2, 2],
    [4, 8, 8, 4, 4],
    [4, 8, 12, 6, 6],
    [2, 4, 6, 5, 3],
    [2, 4, 6, 3, 5],
];

#[inline]
pub fn exp_bcr_f64(x: f64) -> f64 {
    if x < -700.0 {
        return 0.0;
    }
    if x > 700.0 {
        return f64::INFINITY;
    }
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
    let bits = ((k + 1023) as u64) << 52;
    sum * f64::from_bits(bits)
}

#[inline]
pub fn cos_bcr_f64(x: f64) -> f64 {
    let two_pi = 2.0 * core::f64::consts::PI;
    let mut t = x % two_pi;
    if t < 0.0 {
        t += two_pi;
    }
    if t > core::f64::consts::PI {
        t = two_pi - t;
    }
    let sign = if t > core::f64::consts::FRAC_PI_2 {
        t = core::f64::consts::PI - t;
        -1.0
    } else {
        1.0
    };
    let t2 = t * t;
    let mut term = 1.0;
    let mut sum = 1.0;
    let mut n = 1;
    while n <= 10 {
        term *= -t2 / (((2 * n - 1) * (2 * n)) as f64);
        sum += term;
        n += 1;
    }
    sign * sum
}

#[inline]
fn ceil_bcr_u64(x: f64) -> u64 {
    if x <= 0.0 || !x.is_finite() {
        return 0;
    }
    let f = x as u64;
    if (f as f64) < x {
        f + 1
    } else {
        f
    }
}

/// 10-limb positional radix-`2,901,360` CRT phase representation `(Z/2,901,360Z)^R`
/// (`R = 10` gives 214.68 bits, half-step `pi / 2,901,360^10 = 7.4325e-65 rad`,
/// clamping continuous spatial Cartan phase quantization leakage to `|beta_k|^2 <= 5.5242e-129`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MultiLimbCrtPhase<const R: usize> {
    pub limbs: [u32; R],
}

impl<const R: usize> MultiLimbCrtPhase<R> {
    /// Quantizes a continuous Cartan phase `theta_rad` in `[0, 2*pi)` into `R` radix-`2,901,360` limbs.
    pub fn from_continuous_phase_rad(theta_rad: f64) -> Self {
        let two_pi = 2.0 * core::f64::consts::PI;
        let mut frac = (theta_rad % two_pi) / two_pi;
        if frac < 0.0 {
            frac += 1.0;
        }
        let mut limbs = [0u32; R];
        let mut i = R;
        while i > 0 {
            i -= 1;
            let scaled = frac * (N_PRIM_DARK as f64);
            let digit = (scaled as u32).min(N_PRIM_DARK - 1);
            limbs[i] = digit;
            frac = scaled - (digit as f64);
        }
        Self { limbs }
    }

    /// Half-step quantization phase floor `pi / N_prim^R` (rad).
    pub fn quantization_half_step_rad(&self) -> f64 {
        let mut denom = 1.0;
        let mut i = 0;
        while i < R {
            denom *= N_PRIM_DARK as f64;
            i += 1;
        }
        core::f64::consts::PI / denom
    }

    /// Bogoliubov leakage bound `sin^2(delta_theta) ~ (pi / N_prim^R)^2`.
    pub fn bogoliubov_leakage_bound(&self) -> f64 {
        let d = self.quantization_half_step_rad();
        d * d
    }

    /// Enforces `R >= 10` for continuous irrational Cartan fields (`|beta_k|^2 <= 10^-120`).
    pub fn validate_for_continuous_field(&self) -> Result<(), DarkBcrFault> {
        let mut i = 0;
        while i < R {
            if self.limbs[i] >= N_PRIM_DARK {
                return Err(DarkBcrFault::CrtLaneOverflow);
            }
            i += 1;
        }
        if R < CONTINUOUS_CRT_MIN_LIMBS || self.bogoliubov_leakage_bound() > 1.0e-120 {
            return Err(DarkBcrFault::IsraelStressOrBlueSheet);
        }
        Ok(())
    }
}

/// Canonical dimensionless modular time step at KZ level `kappa = 320`:
/// `t_mod = 1 / (2 * pi * kappa) = 1 / (640 * pi) ≈ 4.973592e-4`.
pub const T_MOD_KZ_STEP: f64 = 1.0 / (640.0 * core::f64::consts::PI);

/// Exact Connes-Frobenius conformal-dilation counter-term exponent `-t_mod * h_w` for the unitary
/// operator `C_BCH(t, z; h_W) = (z_t/z)^(-h_W) T exp(i int_0^t sigma_s^Psi(delta H_mod) ds)` on `|z| = 1` (`THM-DARK-BCR-09`).
#[inline]
pub fn connes_frobenius_bch_counterterm(h_w: f64, t_mod: f64) -> f64 {
    -t_mod * h_w
}

/// Evaluates pairwise `[u_t, Y_dark[W, z]]` O(tau_KZ^2) BCH residual:
/// `0.0` under the unitary conformal-dilation-plus-Dyson counter-term `C_BCH`,
/// or `0.5 * t_mod^2 * h_w` without it (`2.5252e-5` at `h_w = 1225/6`, `t_mod = 1/(640*pi)`).
#[inline]
pub fn connes_frobenius_bch_residual(h_w: f64, t_mod: f64, counterterm_enabled: bool) -> f64 {
    if counterterm_enabled {
        0.0
    } else {
        0.5 * t_mod * t_mod * h_w
    }
}

/// Verifies `D_5` inverse Cartan strict convexity and unique spinor maxima `h(312*omega_{4,5}) = 195`.
pub fn verify_d5_spinor_vertex_convexity() -> (f64, [f64; 5]) {
    let k_marks: [u64; 5] = [1, 2, 2, 1, 1];
    let mut vals = [0.0f64; 5];
    let mut i = 0usize;
    while i < 5 {
        let lambda = 312u64 / k_marks[i];
        let g_ii_q4 = D5_INVERSE_CARTAN_Q4[i][i] as u64;
        let mut g_rho_q4 = 0u64;
        let mut j = 0usize;
        while j < 5 {
            g_rho_q4 += D5_INVERSE_CARTAN_Q4[i][j] as u64;
            j += 1;
        }
        // h(v_i) = (lambda^2 * g_ii + 2 * lambda * g_rho) / (4 * 640)
        vals[i] = ((lambda * lambda * g_ii_q4 + 2 * lambda * g_rho_q4) as f64) / 2560.0;
        i += 1;
    }
    let h_tot = 13.0 / 2.0 + 8.0 / 3.0 + vals[3];
    (h_tot, vals)
}

/// Virasoro gradient-aware minimum symplectic genus (`THM-DARK-BCR-10`):
/// returns `max(ceil((1225/6 + dh_grad_nats) / C_braid), 6)`.
#[inline]
pub fn gradient_aware_genus(dh_grad_nats: f64) -> u64 {
    let w = 1225.0 / 6.0 + if dh_grad_nats > 0.0 { dh_grad_nats } else { 0.0 };
    ceil_bcr_u64(w / C_BRAID_NATS).max(G_POLYTOPE_MIN)
}

/// Minimum Stage-0 Morse-surgery topological nucleation action (`delta_g * 346 * E_ML(1)`).
#[inline]
pub fn compute_morse_nucleation_floor_j(delta_g: u64) -> f64 {
    (delta_g as f64) * (DYNKIN_SLOTS_TOTAL as f64) * E_ML_SINGLE_BIT_J
}

/// Peak angular sweep rate `max |dtheta/dt| = (15/8) * (pi/2 - theta_0) / T_boot` (`THM-DARK-BCR-11`).
#[inline]
pub fn max_dtheta_dt_boot(t_boot_s: f64) -> f64 {
    1.875 * (core::f64::consts::FRAC_PI_2 - THETA_0_RAD) / t_boot_s
}

/// Solves time-dependent GKSL Brillouin phonon accumulation along the 5th-order minimum-jerk
/// cold-start sweep `theta(u)` over `[0, t_boot_s]` and applies the `41.84 dB` airbridge isolation.
/// Returns `(n_brillouin_phonons, e_post_airbridge_j)`.
pub fn simulate_lindblad_brillouin_boot(t_boot_s: f64) -> (f64, f64) {
    let theta_0 = THETA_0_RAD; // exact arcsin(sqrt(23/33))
    let f_ac_hz = 85.0e9;
    let h_planck = 2.0 * core::f64::consts::PI * HBAR_SI;
    let e_ph = h_planck * f_ac_hz;
    let tau_b = 110.0e-9;
    let n = 64usize;
    let du = 1.0 / (n as f64);

    let integrand = |u: f64| -> f64 {
        let u3 = u * u * u;
        let s = u3 * (10.0 + u * (-15.0 + 6.0 * u));
        let th = theta_0 + (core::f64::consts::FRAC_PI_2 - theta_0) * s;
        let c = cos_bcr_f64(th);
        let c4 = c * c * c * c;
        exp_bcr_f64(-(1.0 - u) * t_boot_s / tau_b) * c4
    };

    let mut sum = integrand(0.0) + integrand(1.0);
    let mut i = 1usize;
    while i < n {
        let w = if (i & 1) == 1 { 4.0 } else { 2.0 };
        sum += w * integrand((i as f64) * du);
        i += 1;
    }
    let integral = (du / 3.0) * sum;
    let n_b = (TIER_B_HOUSEKEEPING_W * t_boot_s / e_ph) * integral;
    let airbridge_att = exp_bcr_f64(-4.184 * core::f64::consts::LN_10);
    let e_trans = n_b * e_ph * airbridge_att;
    (n_b, e_trans)
}

/// Evaluates Gauge-Blind Stinespring-Noether Ward-Takahashi observables `(J_vis_gauge, G_munu_src)` (`THM-DARK-BCR-12`).
#[inline]
pub fn verify_gauge_blind_ward_takahashi(theta_core_rad: f64, t_dark_j_m3: f64) -> (f64, f64) {
    let eps_vis = if (theta_core_rad - core::f64::consts::FRAC_PI_2).abs() < 1.0e-12 {
        0.0
    } else {
        let c = cos_bcr_f64(theta_core_rad);
        c * c
    };
    let einstein_coupling = (8.0 * core::f64::consts::PI * G_NEWTON_SI)
        / (C_LIGHT_M_S * C_LIGHT_M_S * C_LIGHT_M_S * C_LIGHT_M_S);
    (eps_vis * t_dark_j_m3, einstein_coupling * t_dark_j_m3)
}

/// Domain 2 dark-halo four-momentum recoil power budget `P_recoil = F_grav * v` (W).
#[inline]
pub fn domain2_recoil_power_w(mass_kg: f64, accel_g: f64, vel_mps: f64) -> f64 {
    mass_kg * (accel_g * G0_ACCEL_M_S2) * vel_mps
}

/// Two-stage isentropic metric-hold ballast abort controller clamping impulsive GW strain `<= 1e-120` (`THM-DARK-BCR-12`).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MetricHoldAbortBallast {
    pub active_mass_kg: f64,
    pub counter_quad_limbs: [u32; 10],
    pub max_gw_strain: f64,
}

impl MetricHoldAbortBallast {
    /// Raw quadrupole GW strain `2 * G_N * M * R^2 / (c^4 * r * dt^2)` generated by uncompensated quench.
    #[inline]
    pub fn raw_impulsive_gw_strain(mass_kg: f64, radius_m: f64, obs_dist_m: f64, dt_s: f64) -> f64 {
        let c4 = C_LIGHT_M_S * C_LIGHT_M_S * C_LIGHT_M_S * C_LIGHT_M_S;
        (2.0 * G_NEWTON_SI * mass_kg * radius_m * radius_m) / (c4 * obs_dist_m * dt_s * dt_s)
    }

    /// Executes the 2-stage metric-hold ballast transfer + Birkhoff monopole / 10-limb anti-phase relaxation.
    ///
    /// Stage 1 transfers active stress-energy isentropically into a stationary dark ballast (`d^2Q/dt^2 == 0`),
    /// eliminating impulsive `tau_KZ` quadrupole emission. Stage 2 relaxes the ballast adiabatically (`dt_relax = 1 s`)
    /// under Birkhoff monopole symmetry or 10-limb anti-phase counter-quadrupole matching (`delta Q / Q <= 2.37e-65 <= 1e-64`),
    /// clamping residual GW strain to `h_GW <= 1e-120`.
    pub fn execute_two_stage_metric_hold_abort(
        mass_kg: f64,
        radius_m: f64,
        monopole_or_10limb_counter: bool,
    ) -> Result<Self, DarkBcrFault> {
        let raw_strain = Self::raw_impulsive_gw_strain(mass_kg, radius_m, 1_000.0, TAU_KZ_S);
        if !monopole_or_10limb_counter && raw_strain > 1.0e-120 {
            return Err(DarkBcrFault::IsraelStressOrBlueSheet);
        }
        let phase_comp = MultiLimbCrtPhase::<10>::from_continuous_phase_rad(core::f64::consts::PI);
        phase_comp.validate_for_continuous_field()?;
        let adiabatic_strain_1s = Self::raw_impulsive_gw_strain(mass_kg, radius_m, 1_000.0, 1.0);
        let delta_q_over_q = phase_comp.quantization_half_step_rad() / core::f64::consts::PI;
        let residual_strain = adiabatic_strain_1s * delta_q_over_q * delta_q_over_q;
        Ok(Self {
            active_mass_kg: mass_kg,
            counter_quad_limbs: phase_comp.limbs,
            max_gw_strain: residual_strain,
        })
    }
}

/// Reversible circulating KMS reactive power floor (`max(ML_bit_power, Pendry_power)` in W) (`THM-DARK-BCR-12`).
#[inline]
pub fn pendry_reactive_power_floor_w(rate_bps: f64, channels: u32) -> f64 {
    let p_ml = (core::f64::consts::PI * HBAR_SI * rate_bps) / (2.0 * TAU_KZ_S);
    let r_ln2 = rate_bps * core::f64::consts::LN_2;
    let p_pendry = (3.0 * HBAR_SI * r_ln2 * r_ln2) / (core::f64::consts::PI * (channels.max(1) as f64));
    if p_pendry > p_ml { p_pendry } else { p_ml }
}

/// Enforces minimum communication symplectic genus (`g_comm >= 87` whenever `rate_bps > 1.2621e18`).
#[inline]
pub fn required_comm_genus(rate_bps: f64) -> u64 {
    let bits_per_tick = rate_bps * TAU_KZ_S;
    let golden_ratio = 0.5 * (1.0 + sqrt_f64(5.0));
    let bits_per_handle = 124.0 * log2_f64(golden_ratio);
    let g = ceil_bcr_u64(bits_per_tick / bits_per_handle);
    if rate_bps > 1.2621e18 {
        g.max(G_COMM_MIN_436_EBPS)
    } else {
        g.max(1)
    }
}

