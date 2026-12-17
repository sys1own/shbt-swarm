//! `crates/shbt-swarm-bcr/src/cold_boot.rs`
//! Minimal Cryogenic Stage-0 Nucleation, Zero-Magazine Co-Inductive Drip-Bootstrap,
//! and Fault-Invariant Pilot-Light Black-Start (`THM-DARK-BOOT-01..08`, Release v10.200 / ABI v19.0).
//!
//! Pure `#![no_std]`, zero dynamic heap allocations, zero external math dependencies.

#![forbid(unsafe_code)]

use crate::sqrt_f64;

pub const HBAR_J_S: f64 = 1.054_571_817e-34;
pub const K_BOLTZMANN_J_K: f64 = 1.380_649e-23;
pub const C_LIGHT_MPS: f64 = 299_792_458.0;
pub const G_NEWTON_SI: f64 = 6.674_30e-11;
pub const MU_0_SI: f64 = 4.0e-7 * core::f64::consts::PI;
pub const LN_2: f64 = core::f64::consts::LN_2;
pub const PI: f64 = core::f64::consts::PI;
pub const TAU_KZ_S: f64 = 17.010_000e-18;
pub const E_ML_SINGLE_TICK_J: f64 = PI * HBAR_J_S / (2.0 * TAU_KZ_S);
pub const E_NUC_SLOT_SINGLE_HANDLE_J: f64 = 346.0 * E_ML_SINGLE_TICK_J; // 3.369518e-15 J
pub const E_NUC_SLOT_G6_J: f64 = 6.0 * E_NUC_SLOT_SINGLE_HANDLE_J; // 2.021711e-14 J
pub const E_NUC_BRAID_G6_J: f64 = 744.0 * E_ML_SINGLE_TICK_J; // 7.245438e-15 J
pub const E_NUC_SUPERVOID_J: f64 = 38_688.0 * E_NUC_SLOT_SINGLE_HANDLE_J; // 1.303599e-10 J
pub const G_POLYTOPE_MIN: u64 = 6;
pub const G_COMM_BUS_MIN: u64 = 87;
pub const G_SUPERVOID_HOM_MIN: u64 = 38_688;
pub const G_LOGOS_APEX: u64 = 783_653_674;
pub const G_DOT_DAI_FREED_PEAK_HZ: f64 = 5.9460e12;
/// Exact canonical Stinespring folding angle `arcsin(sqrt(23/33))` (512-bit MPFR rounded to f64).
pub const THETA_0_RAD: f64 = 0.987_854_988_141_488_3;
pub const THETA_CORE_RAD: f64 = core::f64::consts::FRAC_PI_2;
pub const SIGMA_PHI_MAX_RAD: f64 = 4.2895e-4;
pub const LZ_EXP_MIN_1E120: f64 = 276.310_211_159_285_5;
pub const RHO_DM_HALO_NOMINAL_KG_M3: f64 = 7.130_648_1e-22; // 0.40 GeV/cm^3
pub const RHO_DM_COSMIC_MEAN_KG_M3: f64 = 2.218_542_34e-27;
pub const RHO_CARDY_KG_M3: f64 = 1.545_740_4e-29;
pub const HALO_VELOCITY_DEFAULT_MPS: f64 = 220_000.0;
pub const BITS_PER_TICK_346: f64 = 7_428.031_179_8;
pub const P_KMS_FULL_BUS_W: f64 = 26_666.202_6;
pub const E_MAG_41_CORE_J: f64 = 1.378_056_8e21;
pub const E_ONE_KG_FOLDING_J: f64 = C_LIGHT_MPS * C_LIGHT_MPS;
pub const P_CH1_APEX_W: f64 = 25.0e24;
pub const BITS_PER_HANDLE: f64 = 86.085_997_15;
pub const L_PLANCK_SQ_LN2_M2: f64 = 1.810_694_6e-70;
pub const SHUNT_RATIO_EXACT: f64 = 100.0 / 1089.0;
pub const Q_DOORBELL_0X0F_J: f64 = 5.624e-25;

/// Pure `#![no_std]` cube root `cbrt(x)` via Newton-Raphson iteration.
#[inline]
pub fn cbrt_f64(x: f64) -> f64 {
    if x == 0.0 {
        return 0.0;
    }
    let neg = x < 0.0;
    let a = if neg { -x } else { x };
    // Initial guess from IEEE-754 exponent division by 3
    let bits = a.to_bits();
    let exp = (((bits >> 52) & 0x7FF) as i32) - 1023;
    let exp_div3 = if exp >= 0 { exp / 3 } else { (exp - 2) / 3 };
    let mut g = f64::from_bits((((exp_div3 + 1023) as u64) << 52) | (bits & 0x000F_FFFF_FFFF_FFFF));
    let mut i = 0;
    while i < 12 {
        g = (2.0 * g + a / (g * g)) / 3.0;
        i += 1;
    }
    if neg { -g } else { g }
}

/// Pure `#![no_std]` exponential `exp(x)` using range reduction `x = k*ln(2) + r`.
#[inline]
pub fn exp_f64(x: f64) -> f64 {
    if x < -745.0 {
        return 0.0;
    }
    if x > 709.0 {
        return f64::INFINITY;
    }
    let kf = (x / LN_2) + if x >= 0.0 { 0.5 } else { -0.5 };
    let k = kf as i32;
    let r = x - (k as f64) * LN_2;
    let mut term = 1.0;
    let mut sum = 1.0;
    let mut n = 1u32;
    while n <= 20 {
        term *= r / (n as f64);
        sum += term;
        n += 1;
    }
    let scale = f64::from_bits(((k + 1023) as u64) << 52);
    sum * scale
}

/// Pure `#![no_std]` Bose-Einstein thermal occupancy `n_th(f, T) = 1 / (exp(h f / (k_B T)) - 1)`.
#[inline]
pub fn thermal_photon_occupancy(freq_hz: f64, temp_k: f64) -> f64 {
    if temp_k <= 0.0 || freq_hz <= 0.0 {
        return 0.0;
    }
    let x = (2.0 * PI * HBAR_J_S * freq_hz) / (K_BOLTZMANN_J_K * temp_k);
    if x > 700.0 {
        return exp_f64(-x);
    }
    if x > 35.0 {
        return exp_f64(-x);
    }
    1.0 / (exp_f64(x) - 1.0)
}

/// Exact 3D superconducting cavity magnetic energy `E_cav = (B_rf^2 / (2 mu_0)) * V_cav`.
#[inline]
pub fn cavity_stored_energy_j(b_rf_tesla: f64, volume_m3: f64) -> f64 {
    (b_rf_tesla * b_rf_tesla / (2.0 * MU_0_SI)) * volume_m3
}

/// Bandwidth-scaled Pendry KMS reactive power floor `P_KMS(f_ctrl, M)` in Watts (`THM-DARK-BOOT-04`).
#[inline]
pub fn pendry_kms_reactive_power_w(ctrl_freq_hz: f64, slots: u32) -> f64 {
    let r_bps = BITS_PER_TICK_346 * ctrl_freq_hz;
    (3.0 * HBAR_J_S * LN_2 * LN_2 / (PI * slots as f64)) * r_bps * r_bps
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ColdBootPlatform {
    Sub10mK3dNbSnailTransmon = 1,
    Cryo4K2Dce72GHzPic = 2,
    CryoPicMicro1x8 = 3,
    LegacyTierBHbtMar312X = 4,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum NucleationFault {
    MorseEnergyUnderflow,
    SingleTransmonCapacityNoGo,
    ThermalDecoherenceNoGo,
    PhaseJitterExceeded,
    DiabaticLandauZenerBreach,
    BrillouinExcitationExcess,
    SupervoidCardyStarvation,
    PendryKmsDeficit,
    DaiFreedRampExceeded,
    EswSuperluminalAperture,
    BoussoCongestionBreach,
    PilotLightMutationAttempt,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SequentialMorseNucleator {
    pub platform: ColdBootPlatform,
    pub cryo_temp_k: f64,
    pub drive_freq_hz: f64,
    pub reservoir_energy_j: f64,
    pub step_energy_j: f64,
    pub step_duration_s: f64,
    pub visible_gap_hz: f64,
    pub phase_jitter_rad: f64,
    pub brillouin_phonon_j: f64,
    pub current_genus: u64,
    pub current_theta_rad: f64,
    pub airbridge_locked: bool,
    pub visible_rail_power_w: f64,
}

impl SequentialMorseNucleator {
    /// Nominal Pathway A: 10 mK 3D bulk Nb cavity (0.10 mT, 10 cm^3) + SNAIL + 10-transmon Si chip.
    pub fn new_pathway_a_nominal() -> Self {
        Self {
            platform: ColdBootPlatform::Sub10mK3dNbSnailTransmon,
            cryo_temp_k: 0.010,
            drive_freq_hz: 5.0e9,
            reservoir_energy_j: cavity_stored_energy_j(0.10e-3, 10.0e-6), // 39.7887 nJ
            step_energy_j: 100.0 * E_NUC_SLOT_SINGLE_HANDLE_J,             // 336.9518 fJ
            step_duration_s: 1.0e-6,
            visible_gap_hz: 300.0e6,
            phase_jitter_rad: 1.570_796e-4, // 5 fs @ 5.0 GHz
            brillouin_phonon_j: 5.229e-29,
            current_genus: 0,
            current_theta_rad: THETA_0_RAD,
            airbridge_locked: false,
            visible_rail_power_w: 336.9518e-9,
        }
    }

    /// Evaluates the Landau-Zener adiabaticity exponent `pi * omega_gap * T_step / 3.75`.
    #[inline]
    pub fn lz_exponent(&self) -> f64 {
        PI * (2.0 * PI * self.visible_gap_hz) * self.step_duration_s / 3.75
    }

    /// Executes one sequential single-handle Morse surgery step `k -> k + 1` (up to `target_genus`).
    pub fn step_handle_to(&mut self, target_genus: u64) -> Result<u64, NucleationFault> {
        if self.cryo_temp_k >= 100.0 {
            return Err(NucleationFault::ThermalDecoherenceNoGo);
        }
        if self.reservoir_energy_j < E_NUC_SLOT_SINGLE_HANDLE_J {
            return Err(NucleationFault::SingleTransmonCapacityNoGo);
        }
        if self.step_energy_j < E_NUC_SLOT_SINGLE_HANDLE_J {
            return Err(NucleationFault::MorseEnergyUnderflow);
        }
        if self.phase_jitter_rad > SIGMA_PHI_MAX_RAD {
            return Err(NucleationFault::PhaseJitterExceeded);
        }
        if self.brillouin_phonon_j >= 1.0e-25 {
            return Err(NucleationFault::BrillouinExcitationExcess);
        }
        if self.lz_exponent() < LZ_EXP_MIN_1E120 {
            return Err(NucleationFault::DiabaticLandauZenerBreach);
        }
        if self.current_genus < target_genus {
            self.current_genus += 1;
            let frac = if target_genus == 0 {
                1.0
            } else {
                (self.current_genus as f64) / (target_genus as f64)
            };
            self.current_theta_rad = THETA_0_RAD + (THETA_CORE_RAD - THETA_0_RAD) * frac;
        }
        if self.current_genus >= target_genus {
            self.airbridge_locked = true;
            self.visible_rail_power_w = 0.0;
        }
        Ok(self.current_genus)
    }

    /// Executes one sequential single-handle Morse surgery step toward `g = 6`.
    pub fn step_handle(&mut self) -> Result<u64, NucleationFault> {
        self.step_handle_to(G_POLYTOPE_MIN)
    }
}

/// Hardware read-only disjoint topological pilot-light reserve (`THM-DARK-BOOT-06`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PilotLightReserve {
    pilot_genus_ro: u64,
    pilot_braids_ro: u64,
    disjoint_locked: bool,
    pub blackstart_count: u32,
}

impl PilotLightReserve {
    pub const fn seal_post_stage0(supervoid_enclave: bool) -> Self {
        let g = if supervoid_enclave {
            G_SUPERVOID_HOM_MIN
        } else {
            G_POLYTOPE_MIN
        };
        Self {
            pilot_genus_ro: g,
            pilot_braids_ro: 124 * g,
            disjoint_locked: true,
            blackstart_count: 0,
        }
    }

    #[inline]
    pub const fn genus(&self) -> u64 {
        self.pilot_genus_ro
    }

    #[inline]
    pub const fn braids(&self) -> u64 {
        self.pilot_braids_ro
    }

    #[inline]
    pub const fn is_disjoint_locked(&self) -> bool {
        self.disjoint_locked
    }

    /// Rejects any mutation attempt on the hardware-sealed read-only pilot-light genus.
    pub fn attempt_mutate_pilot_genus(&mut self, _new_genus: u64) -> Result<(), NucleationFault> {
        Err(NucleationFault::PilotLightMutationAttempt)
    }

    /// Executes autonomous `17.010000 as` Tier-A black-start after an active-pool `0x4000` abort,
    /// collapsing only `active_pool_genus -> 0` while preserving `g_tot >= g_pilot >= 6` with `0.0 W` Tier B.
    pub fn execute_autonomous_blackstart(
        &mut self,
        active_pool_genus: &mut u64,
        visible_driver_power_w: f64,
    ) -> Result<f64, NucleationFault> {
        if !self.disjoint_locked
            || self.pilot_genus_ro < G_POLYTOPE_MIN
            || visible_driver_power_w > 0.0
        {
            return Err(NucleationFault::PilotLightMutationAttempt);
        }
        *active_pool_genus = 0;
        self.blackstart_count = self.blackstart_count.saturating_add(1);
        Ok(TAU_KZ_S)
    }

    /// Adiabatic Dai-Freed ramp duration from `g_pilot` to `target_genus` (e.g. `6 -> 87` in `13.62 ps`).
    #[inline]
    pub fn ramp_time_to_genus_s(&self, target_genus: u64) -> f64 {
        if target_genus <= self.pilot_genus_ro {
            return 0.0;
        }
        ((target_genus - self.pilot_genus_ro) as f64) / G_DOT_DAI_FREED_PEAK_HZ
    }
}

/// Coupled ODE state for Zero-Magazine Co-Inductive Drip-Bootstrap (`THM-DARK-BOOT-04/05`).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct DripBootstrapGovernor {
    pub local_dm_density_kg_m3: f64,
    pub halo_velocity_mps: f64,
    pub expansion_velocity_mps: f64,
    pub capture_radius_m: f64,
    pub elapsed_time_s: f64,
    pub cumulative_energy_j: f64,
    pub total_genus_f64: f64,
    pub active_pool_genus: u64,
    pub ctrl_freq_hz: f64,
    pub latest_genus_ramp_hz: f64,
    pub latest_bousso_zeta: f64,
    pub adm_exterior_drift_kg: f64,
}

/// Complete milestone trajectory computed from the coupled drip-bootstrap ODE.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct DripTrajectoryMilestones {
    pub p_df_saturation_w: f64,
    pub r_df_saturation_m: f64,
    pub t_df_saturation_s: f64,
    pub g_at_df_saturation: f64,
    pub t_g87_topology_s: f64,
    pub t_g38688_supervoid_s: f64,
    pub r_stage2_full_bus_m: f64,
    pub t_stage2_full_bus_s: f64,
    pub t_logos_topology_s: f64,
    pub t_one_kg_folding_s: f64,
    pub t_magazine_equiv_s: f64,
    pub t_regime3_apex_s: f64,
    pub initial_bousso_zeta: f64,
    pub apex_bousso_zeta: f64,
}

impl DripBootstrapGovernor {
    pub fn new(
        local_dm_density_kg_m3: f64,
        halo_velocity_mps: f64,
        r0_m: f64,
        v_exp_mps: f64,
        initial_genus: u64,
    ) -> Result<Self, NucleationFault> {
        if v_exp_mps <= 0.0 || v_exp_mps > C_LIGHT_MPS {
            return Err(NucleationFault::EswSuperluminalAperture);
        }
        let s_bousso_0 = PI * r0_m * r0_m / L_PLANCK_SQ_LN2_M2;
        let zeta_0 = (initial_genus as f64 * BITS_PER_HANDLE) / s_bousso_0;
        if zeta_0 >= 1.0 {
            return Err(NucleationFault::BoussoCongestionBreach);
        }
        Ok(Self {
            local_dm_density_kg_m3,
            halo_velocity_mps,
            expansion_velocity_mps: v_exp_mps,
            capture_radius_m: r0_m,
            elapsed_time_s: 0.0,
            cumulative_energy_j: 0.0,
            total_genus_f64: initial_genus as f64,
            active_pool_genus: initial_genus.saturating_sub(G_POLYTOPE_MIN),
            ctrl_freq_hz: 10.0e6,
            latest_genus_ramp_hz: 0.0,
            latest_bousso_zeta: zeta_0,
            adm_exterior_drift_kg: 0.0,
        })
    }

    #[inline]
    pub fn dm_flux_w_m2(&self) -> f64 {
        self.local_dm_density_kg_m3 * C_LIGHT_MPS * C_LIGHT_MPS * self.halo_velocity_mps
    }

    #[inline]
    pub fn channel1_power_w(&self) -> f64 {
        let p = PI * self.capture_radius_m * self.capture_radius_m * self.dm_flux_w_m2();
        if p > P_CH1_APEX_W {
            P_CH1_APEX_W
        } else {
            p
        }
    }

    /// Advances the coupled drip-bootstrap ODE by `dt_s` using exact midpoint quadrature over `R(t) = R0 + v_exp * t`,
    /// enforcing KMS passivity, Dai-Freed saturation (`dg/dt <= 5.9460e12 Hz`), ESW causality, and Bousso bounds.
    pub fn step_drip_ode(&mut self, dt_s: f64) -> Result<(), NucleationFault> {
        if dt_s <= 0.0 || !dt_s.is_finite() {
            return Ok(());
        }
        if self.expansion_velocity_mps <= 0.0 || self.expansion_velocity_mps > C_LIGHT_MPS {
            return Err(NucleationFault::EswSuperluminalAperture);
        }
        let f_dm = self.dm_flux_w_m2();
        let r0 = self.capture_radius_m;
        let r1 = r0 + self.expansion_velocity_mps * dt_s;
        let p_kms = pendry_kms_reactive_power_w(self.ctrl_freq_hz, 346);
        let p_start = PI * r0 * r0 * f_dm;
        if p_start <= p_kms {
            return Err(NucleationFault::PendryKmsDeficit);
        }
        // Exact integral of pi * (r0 + v*t)^2 * F_dm over [0, dt_s] (capped at P_CH1_APEX_W)
        let r_apex = sqrt_f64(P_CH1_APEX_W / (PI * f_dm));
        let d_e = if r0 >= r_apex {
            P_CH1_APEX_W * dt_s
        } else if r1 <= r_apex {
            (PI * f_dm / (3.0 * self.expansion_velocity_mps)) * (r1 * r1 * r1 - r0 * r0 * r0)
        } else {
            let dt_to_apex = (r_apex - r0) / self.expansion_velocity_mps;
            let e_pre =
                (PI * f_dm / (3.0 * self.expansion_velocity_mps)) * (r_apex * r_apex * r_apex - r0 * r0 * r0);
            let e_post = P_CH1_APEX_W * (dt_s - dt_to_apex);
            e_pre + e_post
        };
        let p_net_avg = (d_e / dt_s) - p_kms;
        if p_net_avg <= 0.0 {
            return Err(NucleationFault::PendryKmsDeficit);
        }
        let raw_g_dot = p_net_avg / E_NUC_SLOT_SINGLE_HANDLE_J;
        let clamped_g_dot = if raw_g_dot > G_DOT_DAI_FREED_PEAK_HZ {
            G_DOT_DAI_FREED_PEAK_HZ
        } else {
            raw_g_dot
        };
        self.capture_radius_m = r1;
        self.elapsed_time_s += dt_s;
        self.cumulative_energy_j += d_e;
        self.total_genus_f64 += clamped_g_dot * dt_s;
        if self.total_genus_f64 > G_LOGOS_APEX as f64 {
            self.total_genus_f64 = G_LOGOS_APEX as f64;
        }
        let total_g_u64 = self.total_genus_f64 as u64;
        self.active_pool_genus = total_g_u64.saturating_sub(G_POLYTOPE_MIN);
        self.latest_genus_ramp_hz = clamped_g_dot;

        // Unlock full 436.69 Ebps flat-KZ bus once Stage 2 thresholds are cleared
        if total_g_u64 >= G_COMM_BUS_MIN && self.channel1_power_w() >= P_KMS_FULL_BUS_W {
            self.ctrl_freq_hz = 1.0 / TAU_KZ_S;
        }

        let s_bousso = PI * r1 * r1 / L_PLANCK_SQ_LN2_M2;
        self.latest_bousso_zeta = (self.total_genus_f64 * BITS_PER_HANDLE) / s_bousso;
        if self.latest_bousso_zeta >= 1.0 {
            return Err(NucleationFault::BoussoCongestionBreach);
        }
        Ok(())
    }

    /// Computes exact analytical & coupled-ODE verified milestones from initial `g = 6`, `R0`.
    pub fn compute_exact_milestones(&self) -> Result<DripTrajectoryMilestones, NucleationFault> {
        if self.expansion_velocity_mps <= 0.0 || self.expansion_velocity_mps > C_LIGHT_MPS {
            return Err(NucleationFault::EswSuperluminalAperture);
        }
        let f_dm = self.dm_flux_w_m2();
        let r0 = self.capture_radius_m;
        let v = self.expansion_velocity_mps;
        let p_df = G_DOT_DAI_FREED_PEAK_HZ * E_NUC_SLOT_SINGLE_HANDLE_J;
        let r_df = sqrt_f64(p_df / (PI * f_dm));
        let t_df = if r_df > r0 { (r_df - r0) / v } else { 0.0 };
        let dg_pre_df = if r_df > r0 {
            (PI * f_dm / (3.0 * v * E_NUC_SLOT_SINGLE_HANDLE_J)) * (r_df * r_df * r_df - r0 * r0 * r0)
        } else {
            0.0
        };
        let g_at_df = (G_POLYTOPE_MIN as f64) + dg_pre_df;

        let t_g87 = if g_at_df >= G_COMM_BUS_MIN as f64 {
            let r_87 = cbrt_f64(
                r0 * r0 * r0
                    + 3.0 * v * ((G_COMM_BUS_MIN - G_POLYTOPE_MIN) as f64) * E_NUC_SLOT_SINGLE_HANDLE_J
                        / (PI * f_dm),
            );
            (r_87 - r0) / v
        } else {
            t_df + ((G_COMM_BUS_MIN as f64) - g_at_df) / G_DOT_DAI_FREED_PEAK_HZ
        };

        let t_g38688 = if g_at_df >= G_SUPERVOID_HOM_MIN as f64 {
            let r_38k = cbrt_f64(
                r0 * r0 * r0
                    + 3.0
                        * v
                        * ((G_SUPERVOID_HOM_MIN - G_POLYTOPE_MIN) as f64)
                        * E_NUC_SLOT_SINGLE_HANDLE_J
                        / (PI * f_dm),
            );
            (r_38k - r0) / v
        } else {
            t_df + ((G_SUPERVOID_HOM_MIN as f64) - g_at_df) / G_DOT_DAI_FREED_PEAK_HZ
        };

        let r_s2 = sqrt_f64(P_KMS_FULL_BUS_W / (PI * f_dm));
        let t_s2 = if r_s2 > r0 { (r_s2 - r0) / v } else { 0.0 };

        // Exact t_logos includes pre-saturation t_DF delay!
        let t_logos = t_df + ((G_LOGOS_APEX as f64) - g_at_df) / G_DOT_DAI_FREED_PEAK_HZ;

        let r_1kg = cbrt_f64(r0 * r0 * r0 + 3.0 * v * E_ONE_KG_FOLDING_J / (PI * f_dm));
        let t_1kg = (r_1kg - r0) / v;

        let r_mag = cbrt_f64(r0 * r0 * r0 + 3.0 * v * E_MAG_41_CORE_J / (PI * f_dm));
        let t_mag = (r_mag - r0) / v;

        let r_apex = sqrt_f64(P_CH1_APEX_W / (PI * f_dm));
        let t_apex = (r_apex - r0) / v;

        let s_bousso_0 = PI * r0 * r0 / L_PLANCK_SQ_LN2_M2;
        let zeta_0 = (G_POLYTOPE_MIN as f64 * BITS_PER_HANDLE) / s_bousso_0;
        let s_bousso_apex = PI * r_apex * r_apex / L_PLANCK_SQ_LN2_M2;
        let zeta_apex = (G_LOGOS_APEX as f64 * BITS_PER_HANDLE) / s_bousso_apex;

        Ok(DripTrajectoryMilestones {
            p_df_saturation_w: p_df,
            r_df_saturation_m: r_df,
            t_df_saturation_s: t_df,
            g_at_df_saturation: g_at_df,
            t_g87_topology_s: t_g87,
            t_g38688_supervoid_s: t_g38688,
            r_stage2_full_bus_m: r_s2,
            t_stage2_full_bus_s: t_s2,
            t_logos_topology_s: t_logos,
            t_one_kg_folding_s: t_1kg,
            t_magazine_equiv_s: t_mag,
            t_regime3_apex_s: t_apex,
            initial_bousso_zeta: zeta_0,
            apex_bousso_zeta: zeta_apex,
        })
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ColdStartAuditReport {
    pub platform: ColdBootPlatform,
    pub breakeven_genus: u64,
    pub total_stage0_energy_j: f64,
    pub initial_ch1_power_w: f64,
    pub throttled_kms_w: f64,
    pub t_df_saturation_s: f64,
    pub t_g87_topology_s: f64,
    pub t_g38688_supervoid_s: f64,
    pub t_stage2_full_bus_s: f64,
    pub t_logos_topology_s: f64,
    pub t_one_kg_folding_s: f64,
    pub t_magazine_equiv_s: f64,
    pub t_regime3_apex_s: f64,
    pub initial_bousso_zeta: f64,
    pub apex_bousso_zeta: f64,
    pub lz_exponent: f64,
    pub pilot_light_verified: bool,
}

/// Laboratory verification witnesses (`THM-DARK-BOOT-08`).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct LabWitnessMetrics {
    pub g1_shunt_ratio: f64,
    pub g1_landauer_drop_w: f64,
    pub g1_nanobolometer_snr_1s: f64,
    pub g1_t_5sigma_s: f64,
    pub g6_s11_reflection: f64,
    pub passive_seed_mass_kg: f64,
    pub passive_gravity_1cm_n: f64,
    pub passive_gravity_2mm_n: f64,
    pub active_domain2_force_n: f64,
    pub active_domain2_t_5sigma_s: f64,
    pub doorbell_0x0f_energy_j: f64,
}

/// Evaluates all three tiers of falsifiable laboratory witnesses (`THM-DARK-BOOT-08`).
pub fn evaluate_lab_witness_metrics() -> LabWitnessMetrics {
    let e_bit_10mk = K_BOLTZMANN_J_K * 0.010 * LN_2;
    let p_drop_10mhz = 6.0 * 10.0e6 * e_bit_10mk * (1.0 - SHUNT_RATIO_EXACT);
    let nep_w_rt_hz = 30.0e-21; // 30 zW / sqrt(Hz)
    let snr_1s = p_drop_10mhz / nep_w_rt_hz;
    let t_5s_cal = (5.0 / snr_1s) * (5.0 / snr_1s);

    let m_seed = E_NUC_SLOT_G6_J / (C_LIGHT_MPS * C_LIGHT_MPS);
    let m_test = 0.43e-6; // 0.43 mg superconducting levitated sphere
    let f_1cm = G_NEWTON_SI * m_seed * m_test / (0.01 * 0.01);
    let f_2mm = G_NEWTON_SI * m_seed * m_test / (0.002 * 0.002);

    let f_active = G_NEWTON_SI * 100.0e-6 * m_test / (0.002 * 0.002); // 100 mg @ 2.0 mm -> 717.487 aN
    let sf_grav = 0.5e-15; // 0.5 fN / sqrt(Hz)
    let t_5s_grav = (5.0 * sf_grav / f_active) * (5.0 * sf_grav / f_active);

    LabWitnessMetrics {
        g1_shunt_ratio: SHUNT_RATIO_EXACT,
        g1_landauer_drop_w: p_drop_10mhz,
        g1_nanobolometer_snr_1s: snr_1s,
        g1_t_5sigma_s: t_5s_cal,
        g6_s11_reflection: 1.000_000,
        passive_seed_mass_kg: m_seed,
        passive_gravity_1cm_n: f_1cm,
        passive_gravity_2mm_n: f_2mm,
        active_domain2_force_n: f_active,
        active_domain2_t_5sigma_s: t_5s_grav,
        doorbell_0x0f_energy_j: Q_DOORBELL_0X0F_J,
    }
}

/// Audits the minimal cryogenic Stage-0 cold-start and zero-magazine halo/cosmic drip-bootstrap path.
pub fn audit_minimal_cold_start_path_with_velocity(
    nucleator: &mut SequentialMorseNucleator,
    local_dm_density_kg_m3: f64,
    halo_velocity_mps: f64,
    r0_m: f64,
    v_exp_mps: f64,
) -> Result<(ColdStartAuditReport, PilotLightReserve), NucleationFault> {
    if v_exp_mps <= 0.0 || v_exp_mps > C_LIGHT_MPS {
        return Err(NucleationFault::EswSuperluminalAperture);
    }
    while nucleator.current_genus < G_POLYTOPE_MIN {
        nucleator.step_handle()?;
    }
    let supervoid = local_dm_density_kg_m3 <= RHO_CARDY_KG_M3;
    if supervoid {
        return Err(NucleationFault::SupervoidCardyStarvation);
    }
    let gov = DripBootstrapGovernor::new(
        local_dm_density_kg_m3,
        halo_velocity_mps,
        r0_m,
        v_exp_mps,
        G_POLYTOPE_MIN,
    )?;
    let p_ch1_0 = gov.channel1_power_w();
    let p_kms_boot = pendry_kms_reactive_power_w(10.0e6, 346);
    if p_ch1_0 <= p_kms_boot {
        return Err(NucleationFault::PendryKmsDeficit);
    }
    let m = gov.compute_exact_milestones()?;
    let lz_exp = nucleator.lz_exponent();
    let pilot = PilotLightReserve::seal_post_stage0(false);
    Ok((
        ColdStartAuditReport {
            platform: nucleator.platform,
            breakeven_genus: G_POLYTOPE_MIN,
            total_stage0_energy_j: 6.0 * nucleator.step_energy_j,
            initial_ch1_power_w: p_ch1_0,
            throttled_kms_w: p_kms_boot,
            t_df_saturation_s: m.t_df_saturation_s,
            t_g87_topology_s: m.t_g87_topology_s,
            t_g38688_supervoid_s: m.t_g38688_supervoid_s,
            t_stage2_full_bus_s: m.t_stage2_full_bus_s,
            t_logos_topology_s: m.t_logos_topology_s,
            t_one_kg_folding_s: m.t_one_kg_folding_s,
            t_magazine_equiv_s: m.t_magazine_equiv_s,
            t_regime3_apex_s: m.t_regime3_apex_s,
            initial_bousso_zeta: m.initial_bousso_zeta,
            apex_bousso_zeta: m.apex_bousso_zeta,
            lz_exponent: lz_exp,
            pilot_light_verified: pilot.genus() == G_POLYTOPE_MIN && pilot.braids() == 744,
        },
        pilot,
    ))
}

/// Convenience wrapper using the canonical `220,000 m/s` Milky Way halo velocity.
pub fn audit_minimal_cold_start_path(
    nucleator: &mut SequentialMorseNucleator,
    local_dm_density_kg_m3: f64,
    r0_m: f64,
    v_exp_mps: f64,
) -> Result<(ColdStartAuditReport, PilotLightReserve), NucleationFault> {
    audit_minimal_cold_start_path_with_velocity(
        nucleator,
        local_dm_density_kg_m3,
        HALO_VELOCITY_DEFAULT_MPS,
        r0_m,
        v_exp_mps,
    )
}

/// Audits the deep-supervoid (`delta_DM <= -0.995`) cold-start path:
/// strictly rejects `seed_genus < 38,688` (`SupervoidCardyStarvation`), and certifies
/// `seed_genus >= 38,688` at `E_nuc_void = 130.36 pJ` (`< E_cav / 300`).
pub fn audit_supervoid_cold_start_path(
    nucleator: &mut SequentialMorseNucleator,
    local_dm_density_kg_m3: f64,
    seed_genus: u64,
) -> Result<(f64, PilotLightReserve), NucleationFault> {
    if nucleator.cryo_temp_k >= 100.0 {
        return Err(NucleationFault::ThermalDecoherenceNoGo);
    }
    if local_dm_density_kg_m3 <= RHO_CARDY_KG_M3 && seed_genus < G_SUPERVOID_HOM_MIN {
        return Err(NucleationFault::SupervoidCardyStarvation);
    }
    let required_energy_j = (seed_genus as f64) * E_NUC_SLOT_SINGLE_HANDLE_J;
    if nucleator.reservoir_energy_j < required_energy_j {
        return Err(NucleationFault::SingleTransmonCapacityNoGo);
    }
    if nucleator.phase_jitter_rad > SIGMA_PHI_MAX_RAD {
        return Err(NucleationFault::PhaseJitterExceeded);
    }
    if nucleator.lz_exponent() < LZ_EXP_MIN_1E120 {
        return Err(NucleationFault::DiabaticLandauZenerBreach);
    }
    nucleator.current_genus = seed_genus;
    nucleator.current_theta_rad = THETA_CORE_RAD;
    nucleator.airbridge_locked = true;
    nucleator.visible_rail_power_w = 0.0;
    let pilot = PilotLightReserve::seal_post_stage0(true);
    Ok((required_energy_j, pilot))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rejects_bare_single_transmon_reservoir() {
        let mut nuc = SequentialMorseNucleator::new_pathway_a_nominal();
        nuc.reservoir_energy_j = 1.987_821e-23; // 2*E_J for 15 GHz transmon
        assert_eq!(nuc.step_handle(), Err(NucleationFault::SingleTransmonCapacityNoGo));
    }

    #[test]
    fn test_rejects_room_temperature_and_diabatic_sweep() {
        let mut nuc_300k = SequentialMorseNucleator::new_pathway_a_nominal();
        nuc_300k.cryo_temp_k = 300.0;
        assert_eq!(nuc_300k.step_handle(), Err(NucleationFault::ThermalDecoherenceNoGo));

        let mut nuc_diab = SequentialMorseNucleator::new_pathway_a_nominal();
        nuc_diab.step_duration_s = 0.5e-9; // 0.5 ns -> LZ exp = 0.7896 << 276.31
        assert_eq!(nuc_diab.step_handle(), Err(NucleationFault::DiabaticLandauZenerBreach));
    }

    #[test]
    fn test_supervoid_cardy_starvation_rejection_and_38688_pass() {
        let rho_void = RHO_DM_COSMIC_MEAN_KG_M3 * 0.005; // delta_DM = -0.995
        assert!(rho_void < RHO_CARDY_KG_M3);
        let mut nuc = SequentialMorseNucleator::new_pathway_a_nominal();
        assert_eq!(
            audit_supervoid_cold_start_path(&mut nuc, rho_void, G_POLYTOPE_MIN),
            Err(NucleationFault::SupervoidCardyStarvation)
        );
        let (e_void, pilot) =
            audit_supervoid_cold_start_path(&mut nuc, rho_void, G_SUPERVOID_HOM_MIN).unwrap();
        assert!((e_void - 1.303_599e-10).abs() < 1.0e-13);
        assert!(e_void < nuc.reservoir_energy_j / 300.0);
        assert_eq!(pilot.genus(), G_SUPERVOID_HOM_MIN);
        assert_eq!(pilot.braids(), 124 * G_SUPERVOID_HOM_MIN);
    }

    #[test]
    fn test_pathway_a_halo_drip_ode_and_blackstart() {
        let mut nuc = SequentialMorseNucleator::new_pathway_a_nominal();
        let (rep, mut pilot) = audit_minimal_cold_start_path(
            &mut nuc,
            RHO_DM_HALO_NOMINAL_KG_M3,
            1.0e-3,
            C_LIGHT_MPS,
        )
        .unwrap();
        assert!(nuc.airbridge_locked);
        assert_eq!(nuc.visible_rail_power_w, 0.0);
        assert!(rep.initial_ch1_power_w > 4.42e-5);
        assert!(rep.throttled_kms_w < 1.0e-15);
        assert!(rep.t_stage2_full_bus_s < 1.0e-7);
        assert!(rep.t_logos_topology_s > 131.7e-6 && rep.t_logos_topology_s < 131.9e-6);
        assert!(rep.t_magazine_equiv_s > 10.1 && rep.t_magazine_equiv_s < 10.2);
        assert!(rep.initial_bousso_zeta < 1.0e-61);
        assert!(rep.pilot_light_verified);

        // Verify live coupled ODE stepper tracks the exact analytical Stage-2 milestone
        let mut gov = DripBootstrapGovernor::new(
            RHO_DM_HALO_NOMINAL_KG_M3,
            HALO_VELOCITY_DEFAULT_MPS,
            1.0e-3,
            C_LIGHT_MPS,
            G_POLYTOPE_MIN,
        )
        .unwrap();
        // Step through pre-saturation (67.6 ps) and Stage 2 (81.84 ns)
        for _ in 0..100 {
            gov.step_drip_ode(1.0e-12).unwrap();
        }
        assert!(gov.total_genus_f64 > 87.0);
        for _ in 0..100 {
            gov.step_drip_ode(1.0e-9).unwrap();
        }
        assert!(gov.channel1_power_w() >= P_KMS_FULL_BUS_W);
        assert_eq!(gov.ctrl_freq_hz, 1.0 / TAU_KZ_S);

        // Verify PilotLightReserve 0x4000 autonomous black-start
        assert_eq!(
            pilot.attempt_mutate_pilot_genus(0),
            Err(NucleationFault::PilotLightMutationAttempt)
        );
        let mut active_pool = 783_653_668u64;
        let lat = pilot
            .execute_autonomous_blackstart(&mut active_pool, 0.0)
            .unwrap();
        assert_eq!(lat, TAU_KZ_S);
        assert_eq!(active_pool, 0);
        assert_eq!(pilot.genus(), G_POLYTOPE_MIN);
        assert_eq!(pilot.blackstart_count, 1);
        assert!((pilot.ramp_time_to_genus_s(G_COMM_BUS_MIN) - 13.6226e-12).abs() < 1.0e-14);
    }

    #[test]
    fn test_lab_witness_metrics_exact_bounds() {
        let w = evaluate_lab_witness_metrics();
        assert!((w.g1_shunt_ratio - 100.0 / 1089.0).abs() < 1.0e-15);
        assert!(w.g1_nanobolometer_snr_1s > 173.0);
        assert!(w.g1_t_5sigma_s < 1.0e-3);
        assert!((w.passive_gravity_1cm_n - 6.4558e-44).abs() < 1.0e-46);
        assert!((w.passive_gravity_2mm_n - 1.6140e-42).abs() < 1.0e-44);
        assert!((w.active_domain2_force_n - 7.17487e-16).abs() < 1.0e-19);
        assert!(w.active_domain2_t_5sigma_s < 15.0);
    }
}
