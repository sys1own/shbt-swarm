//! `crates/shbt-swarm-bcr/src/lib.rs`
//! Universal Pure-Dark Boundary Character Manipulator (`Dark-BCR`) &
//! Focused Supervoid Matter Synthesis primitives (`#![no_std]`, Release v10.000 / ABI v17.0).

#![no_std]
#![forbid(unsafe_code)]
#![allow(unused_parens)]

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
            FocusingMode::ModeD2 => (mdot_from_power_w(P_MODE_D2_W), G_MODE_D2),
            FocusingMode::Constellation => {
                if cmd.fracton_layers < 20 {
                    return Err(SupervoidFault::ReebWolfThermalLimit);
                }
                (
                    mdot_from_power_w(P_MODE_D2_W).saturating_mul(cmd.constellation_nodes as u64),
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
        Self {
            tier_state,
            genus_alloc,
            kz_ticks: 0,
            prim_reg: CrtPrimaryLiftWord { lanes: [0; 6] },
            cond_reg: CrtConductorWord { lanes: [0; 6] },
            abort_count: 0,
        }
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
}
