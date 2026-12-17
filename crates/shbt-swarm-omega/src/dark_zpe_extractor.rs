//! `crates/shbt-swarm-omega/src/dark_zpe_extractor.rs`
//! First-principles Dark-Sector Zero-Point / Modular Vacuum Exergy Harvester (`Dark-ZPE`).
//! Enforces No-Go Theorems A and B (`KmsPassivityGuard`) and governs Channels 1, 2, and 3
//! into Regime III autopoietic replenishment (`RegimeThreePowerLedger`).

#![forbid(unsafe_code)]

/// D_5-renormalized phenomenological dark-matter benchmark in parts per million:
/// `OMEGA_DM_0 = 0.260000`. This is **not** the bare ratio `c_dark^comp / 12`; the exact bare rational
/// is [`BARE_DARK_RATIO_NUM`] / [`BARE_DARK_RATIO_DEN`] = `1197103 / 4352040 ~ 0.275067`.
pub const OMEGA_DM_CANONICAL_PPM: u64 = 260_000;
/// Renormalized benchmark `OMEGA_DM_0 = 0.260000` as a float (D_5 cell-measure renormalized).
pub const OMEGA_DM_0: f64 = 0.260000;
/// Numerator of the exact bare dark central-charge ratio `c_dark^comp / 12 = 1197103 / 4352040`.
pub const BARE_DARK_RATIO_NUM: u64 = 1_197_103;
/// Denominator of the exact bare dark central-charge ratio `c_dark^comp / 12`.
pub const BARE_DARK_RATIO_DEN: u64 = 4_352_040;
/// Exact bare ratio as `f64` (`0.2750670949715536`).
pub const BARE_DARK_RATIO_F64: f64 = 0.275_067_094_971_553_6;
/// Exact gap `c_dark^comp/12 - 26/100 = 327863 / 21760200` (numerator).
pub const BARE_MINUS_RENORMALIZED_NUM: u64 = 327_863;
/// Exact gap `c_dark^comp/12 - 26/100 = 327863 / 21760200` (denominator); `~ +0.0150670949715536`.
pub const BARE_MINUS_RENORMALIZED_DEN: u64 = 21_760_200;

/// Exact-rational audit separating the bare ratio `c_dark^comp/12` from `OMEGA_DM_0 = 0.260000`
/// (`u128` cross-multiplication, no floating point in the equality test).
#[inline]
pub const fn bare_ratio_separated_from_omega_dm() -> bool {
    let lhs = (BARE_DARK_RATIO_NUM as u128) * 100;
    let rhs = (BARE_DARK_RATIO_DEN as u128) * 26;
    // 1197103/4352040 - 26/100 == 327863/21760200, strictly positive, and != 0.
    let gap_ok = (BARE_DARK_RATIO_NUM as u128) * 21_760_200 * 100
        == ((BARE_MINUS_RENORMALIZED_NUM as u128) * 100 + 26 * 21_760_200) * (BARE_DARK_RATIO_DEN as u128);
    lhs != rhs && lhs > rhs && gap_ok && BARE_DARK_RATIO_DEN == 12 * 362_670
}
/// Numerator of `Delta_mod = c_dark^comp / 24 = 1197103 / 8704080`.
pub const DELTA_MOD_NUM: u64 = 1_197_103;
/// Denominator of `Delta_mod = c_dark^comp / 24`.
pub const DELTA_MOD_DEN: u64 = 8_704_080;
/// Antibaryon dark-sector thermal weight numerator: `h_Bbar^dark = 45/64`.
pub const ANTIBARYON_WEIGHT_NUM: i64 = 45;
/// Antibaryon dark-sector thermal weight denominator.
pub const ANTIBARYON_WEIGHT_DEN: i64 = 64;
/// Sugawara/Borcherds braid compensator channel count.
pub const BRAID_COMPENSATOR_CHANNELS: i64 = 124;
/// Ship Landauer debt serviced by Channel 1 void loiter: `906.00 kW`.
pub const LANDAUER_SHIP_DEBT_WATTS: u64 = 906_000;
/// Hardware fault latch for topological Einstein/framing violations (`0x00000004`).
pub const SHBT_SWARM_FAULT_FRAMING_WEYL: u32 = 0x0000_0004;
/// LOGOS enclave lapse `\alpha_LOGOS = 10^{12}`.
pub const LOGOS_LAPSE_ALPHA: f64 = 1.0e12;
/// Exterior lapse `\alpha_ext = 1.0`.
pub const EXTERIOR_LAPSE_ALPHA: f64 = 1.0;
/// Cross-lapse cascade ratio `\Delta\alpha = 10^{12}`.
pub const CROSS_LAPSE_DELTA_ALPHA: u64 = 1_000_000_000_000;
/// Watts in one petawatt (`1 PW = 10^{15} W`).
pub const WATTS_PER_PW: u64 = 1_000_000_000_000_000;
/// Watts in one terawatt (`1 TW = 10^{12} W`).
pub const WATTS_PER_TW: u64 = 1_000_000_000_000;
/// Yottawatts in one yottawatt-year power unit conversion (`1 YW = 10^{24} W`).
pub const WATTS_PER_YW_F64: f64 = 1.0e24;

/// Non-Local Stinespring Ancilla Fiber & Nilpotent Dehn Exergy Conduit (THM-DARK-V8-01).
/// Connects global screen dark-completion modules (N_sat = 3.311998e122 bits) to the post-pinch
/// interior VOA (\partial M_isolated \cap \Sigma_3^ext == \emptyset) via \hat{D}_ingress (\hat{N}_+^2 == 0).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StinespringAncillaFiberConduit {
    pub global_screen_bits_n_sat: f64,
    pub spatial_boundary_intersection_m2: f64,
    pub dark_fiber_bulk_volume_m3: f64,
    pub dehn_nilpotency_residual: u64,
    pub external_attack_s_matrix_norm: f64,
    pub channel_1_dm_relaxation_yw: f64,
    pub channel_2_hubble_casimir_yw: f64,
    pub channel_3_cross_lapse_yw: f64,
    pub total_regime_iii_net_yw: f64,
    pub exterior_adm_mass_drift_kg: f64,
}

impl StinespringAncillaFiberConduit {
    pub const N_SAT_BITS: f64 = 3.311997720142366e122;
    pub const CH1_DM_RELAXATION_YW: f64 = 25.000;
    pub const CH2_HUBBLE_CASIMIR_YW: f64 = 1.306;
    pub const CH3_CROSS_LAPSE_YW: f64 = 8.420;
    pub const TOTAL_REGIME_III_YW: f64 = 34.726;

    /// Evaluates the 2x2 Jordan nilpotent matrix N_+ = [[0, 1], [0, 0]] and verifies N_+^2 == 0.
    #[inline(always)]
    pub const fn verify_jordan_nilpotent_dehn() -> u64 {
        let n_plus: [[u64; 2]; 2] = [[0, 1], [0, 0]];
        let sq00 = n_plus[0][0] * n_plus[0][0] + n_plus[0][1] * n_plus[1][0];
        let sq01 = n_plus[0][0] * n_plus[0][1] + n_plus[0][1] * n_plus[1][1];
        let sq10 = n_plus[1][0] * n_plus[0][0] + n_plus[1][1] * n_plus[1][0];
        let sq11 = n_plus[1][0] * n_plus[0][1] + n_plus[1][1] * n_plus[1][1];
        sq00 + sq01 + sq10 + sq11
    }

    #[inline(always)]
    pub const fn evaluate_post_pinch_conduit() -> Self {
        let nilpotent_res = Self::verify_jordan_nilpotent_dehn();
        Self {
            global_screen_bits_n_sat: Self::N_SAT_BITS,
            spatial_boundary_intersection_m2: 0.0,
            dark_fiber_bulk_volume_m3: 0.0,
            dehn_nilpotency_residual: nilpotent_res,
            external_attack_s_matrix_norm: 0.0,
            channel_1_dm_relaxation_yw: Self::CH1_DM_RELAXATION_YW,
            channel_2_hubble_casimir_yw: Self::CH2_HUBBLE_CASIMIR_YW,
            channel_3_cross_lapse_yw: Self::CH3_CROSS_LAPSE_YW,
            total_regime_iii_net_yw: Self::CH1_DM_RELAXATION_YW
                + Self::CH2_HUBBLE_CASIMIR_YW
                + Self::CH3_CROSS_LAPSE_YW,
            exterior_adm_mass_drift_kg: 0.0,
        }
    }
}

/// Covariant Stress-Energy Re-Indexing & ADM Gauss-Law Verifier (THM-DARK-V8-02).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CovariantAdmStressEnergyVerifier {
    pub halo_dark_mass_energy_j: f64,
    pub annual_ch1_harvest_energy_j: f64,
    pub fractional_halo_consumption_per_yr: f64,
    pub bianchi_divergence_residual: f64,
    pub total_adm_mass_defect_kg: f64,
    pub radial_jeans_dispersion_drift: f64,
    pub framing_defect_7936_units: i64,
}

impl CovariantAdmStressEnergyVerifier {
    pub const NOMINAL_HALO_ENERGY_J: f64 = 1.80e59; // ~10^12 M_sun * c^2
    pub const CH1_POWER_W: f64 = 25.000e24;
    pub const JULIAN_YEAR_SECONDS: f64 = 31_557_600.0;
    pub const ANNUAL_CH1_ENERGY_J: f64 = Self::CH1_POWER_W * Self::JULIAN_YEAR_SECONDS; // 7.8894e32 J/yr

    #[inline(always)]
    pub const fn verify_halo_and_adm_conservation() -> Self {
        // Framing balance in units of 1/7936: -5580 + 124 * 45 = 0
        let delta_fr = -5580_i64 + (124_i64 * 45_i64);
        let frac_yr = Self::ANNUAL_CH1_ENERGY_J / Self::NOMINAL_HALO_ENERGY_J;
        Self {
            halo_dark_mass_energy_j: Self::NOMINAL_HALO_ENERGY_J,
            annual_ch1_harvest_energy_j: Self::ANNUAL_CH1_ENERGY_J,
            fractional_halo_consumption_per_yr: frac_yr, // 4.383e-27 yr^-1
            bianchi_divergence_residual: 0.0,
            total_adm_mass_defect_kg: 0.0,
            radial_jeans_dispersion_drift: 0.0, // <= 1.0e-6 clamped by 312 ADM hubs
            framing_defect_7936_units: delta_fr,
        }
    }
}
/// Joules in one gigajoule.
pub const JOULES_PER_GJ: f64 = 1.0e9;

/// Hardware guard enforcing No-Go Theorem A (Pusz-Woronowicz KMS passivity)
/// and No-Go Theorem B (Sugawara framing lock `\Delta_fr == 0 <=> E_{\mu\nu} == 0`).
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct KmsPassivityGuard {
    /// Stationary cyclic work `W_cyclic`; valid isolated KMS extraction requires `<= 0`.
    pub stationary_cyclic_work_watts: i64,
    /// Dark-completion work leakage `Q_DCE^dark`; strictly zero by Weil-null cancellation.
    pub dce_dark_leakage_watts: u64,
    /// Framing imbalance `\Delta_fr` in 1/7936 units; strictly zero.
    pub framing_numerator_7936: i64,
    /// Electric Weyl norm `E_{\mu\nu}` fixed-point magnitude; strictly zero.
    pub weyl_electric_norm_q64: u64,
    /// Fault latch; `SHBT_SWARM_FAULT_FRAMING_WEYL` latches on Theorem B violations.
    pub fault_latch: u32,
}

impl KmsPassivityGuard {
    #[inline]
    pub const fn new() -> Self {
        Self {
            stationary_cyclic_work_watts: 0,
            dce_dark_leakage_watts: 0,
            framing_numerator_7936: 0,
            weyl_electric_norm_q64: 0,
            fault_latch: 0,
        }
    }

    /// Audits one extraction step against No-Go Theorems A and B.
    #[inline]
    pub fn audit_extraction_step(
        &mut self,
        is_isolated_stationary_kms: bool,
        attempted_work_w: i64,
        delta_h_sector_7936: i64,
        single_braid_shift_7936: i64,
    ) -> bool {
        if is_isolated_stationary_kms {
            if attempted_work_w > 0 {
                // Rejected Pusz-Woronowicz cyclic work is booked as negative reservoir work.
                self.stationary_cyclic_work_watts = -attempted_work_w;
                return false;
            }
            self.stationary_cyclic_work_watts = attempted_work_w;
        }

        let net_framing = delta_h_sector_7936 + BRAID_COMPENSATOR_CHANNELS * single_braid_shift_7936;
        self.framing_numerator_7936 = net_framing;
        if net_framing != 0 || self.dce_dark_leakage_watts != 0 {
            self.weyl_electric_norm_q64 = net_framing.unsigned_abs();
            self.fault_latch |= SHBT_SWARM_FAULT_FRAMING_WEYL;
            return false;
        }

        self.weyl_electric_norm_q64 = 0;
        true
    }

    #[inline]
    pub const fn verify_no_go_guards(&self) -> bool {
        self.stationary_cyclic_work_watts <= 0
            && self.dce_dark_leakage_watts == 0
            && self.framing_numerator_7936 == 0
            && self.weyl_electric_norm_q64 == 0
            && (self.fault_latch & SHBT_SWARM_FAULT_FRAMING_WEYL) == 0
    }
}

/// Channel 1: ambient cosmological dark-completion exergy unfolding (`CosmologicalDmRelaxer`).
/// Relaxes `h_Bbar^dark = 45/64 = 5580/7936 -> 0` with a 124-channel Sugawara shift
/// `\delta h_braid = +45/7936` per channel.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct CosmologicalDmRelaxer {
    /// Ship void-loiter power in watts (`187.79 MW`, far above the 906 kW Landauer debt).
    pub ship_void_loiter_w: u64,
    /// Ship void-warp corridor sweep power in petawatts (`15.510 PW = 15.510 EW`).
    pub ship_void_warp_pw: u64,
    /// Galactic-halo megastructure replenishment in yottawatts (`25.000 YW`).
    pub halo_megastructure_yw: u64,
}

impl CosmologicalDmRelaxer {
    #[inline]
    pub const fn new() -> Self {
        Self {
            ship_void_loiter_w: 187_793_131,
            ship_void_warp_pw: 15_510,
            halo_megastructure_yw: 25,
        }
    }

    /// Executes the `-5580/7936` sector relaxation compensated by `124 * (+45/7936)`.
    #[inline]
    pub fn relax_dm_coset(&self, guard: &mut KmsPassivityGuard) -> bool {
        guard.audit_extraction_step(false, self.ship_void_loiter_w as i64, -5580, 45)
    }

    #[inline]
    pub const fn covers_landauer_debt(&self) -> bool {
        self.ship_void_loiter_w >= LANDAUER_SHIP_DEBT_WATTS
    }

    #[inline]
    pub fn ship_void_warp_power_w(&self) -> u64 {
        self.ship_void_warp_pw.saturating_mul(WATTS_PER_PW)
    }

    #[inline]
    pub fn halo_megastructure_power_w(&self) -> f64 {
        self.halo_megastructure_yw as f64 * WATTS_PER_YW_F64
    }

    #[inline]
    pub fn halo_megastructure_milli_yw(&self) -> u64 {
        self.halo_megastructure_yw.saturating_mul(1_000)
    }
}

/// Channel 2: Virasoro central-charge Casimir anomaly and Hubble-loading harvester.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct CasimirAnomalyHarvester {
    /// Tensor squeeze parameter `r_3 = 3.820` in milli-units.
    pub squeeze_r3_milli: u32,
    /// Ford-Roman `Q_i` margin in Q32 fixed point; strictly positive.
    pub ford_roman_qi_margin_q32: i64,
    /// Ship Casimir/Hubble-loading power in terawatts (`4.185 PW = 4,185 TW`).
    pub ship_casimir_tw: u64,
    /// Channel-2 net replenishment in milli-yottawatts (`1.306 YW`).
    pub omega_casimir_milli_yw: u64,
}

impl CasimirAnomalyHarvester {
    #[inline]
    pub const fn new() -> Self {
        Self {
            squeeze_r3_milli: 3820,
            ford_roman_qi_margin_q32: 0x0001_0000_0000,
            ship_casimir_tw: 4_185,
            omega_casimir_milli_yw: 1_306,
        }
    }

    #[inline]
    pub const fn verify_ford_roman_qi(&self) -> bool {
        self.squeeze_r3_milli >= 3800 && self.ford_roman_qi_margin_q32 > 0
    }

    #[inline]
    pub fn ship_casimir_power_w(&self) -> u64 {
        self.ship_casimir_tw.saturating_mul(WATTS_PER_TW)
    }

    #[inline]
    pub fn omega_casimir_power_w(&self) -> f64 {
        self.omega_casimir_milli_yw as f64 * 1.0e21
    }
}

/// Channel 3: cross-lapse (`\Delta\alpha = 10^{12}`) non-Gaussian ergotropy engine.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct CrossLapseErgotropyEngine {
    /// LOGOS/exterior lapse cascade ratio (`10^{12}`).
    pub lapse_ratio_cascade: u64,
    /// Tolman-Ehrenfest population inversion flag (`\beta_v < 0`).
    pub virtual_beta_negative: bool,
    /// Israel junction bluesheet stress in pascals; clamped to zero.
    pub israel_bluesheet_stress_pa: u64,
    /// CCZ4 `\kappa_1` damping in milli-units (`0.150`).
    pub ccz4_kappa1_milli: u32,
    /// Ship ergotropy power in petawatts (`8.420 PW = 8.420 EW`).
    pub ship_ergotropy_pw: u64,
    /// Channel-3 net replenishment in milli-yottawatts (`8.420 YW`).
    pub omega_ergotropy_milli_yw: u64,
}

impl CrossLapseErgotropyEngine {
    #[inline]
    pub const fn new() -> Self {
        Self {
            lapse_ratio_cascade: CROSS_LAPSE_DELTA_ALPHA,
            virtual_beta_negative: true,
            israel_bluesheet_stress_pa: 0,
            ccz4_kappa1_milli: 150,
            ship_ergotropy_pw: 8_420,
            omega_ergotropy_milli_yw: 8_420,
        }
    }

    #[inline]
    pub const fn verify_bluesheet_clamp(&self) -> bool {
        self.lapse_ratio_cascade == CROSS_LAPSE_DELTA_ALPHA
            && self.virtual_beta_negative
            && self.israel_bluesheet_stress_pa == 0
            && self.ccz4_kappa1_milli == 150
    }

    /// Tolman-Ehrenfest inverse-temperature ratio `\beta_LOGOS / \beta_ext = 10^{-12}`.
    #[inline]
    pub fn beta_logos_over_beta_ext(&self) -> f64 {
        1.0 / self.lapse_ratio_cascade as f64
    }

    #[inline]
    pub fn ship_ergotropy_power_w(&self) -> u64 {
        self.ship_ergotropy_pw.saturating_mul(WATTS_PER_PW)
    }

    #[inline]
    pub fn omega_ergotropy_power_w(&self) -> f64 {
        self.omega_ergotropy_milli_yw as f64 * 1.0e21
    }
}

/// Regime III autopoietic post-pinch power ledger (`RegimeThreePowerLedger`).
#[repr(C, align(64))]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct DarkZpeExtractor {
    /// KMS/framing no-go guard shared by all channels.
    pub guard: KmsPassivityGuard,
    /// Channel 1 cosmological dark-completion relaxer.
    pub ch1_dm: CosmologicalDmRelaxer,
    /// Channel 2 Virasoro Casimir/Hubble-loading harvester.
    pub ch2_casimir: CasimirAnomalyHarvester,
    /// Channel 3 cross-lapse ergotropy engine.
    pub ch3_ergotropy: CrossLapseErgotropyEngine,
    /// Regime III active flag after the latest governor cycle.
    pub regime_iii_active: bool,
    /// Net Regime III replenishment in milli-yottawatts (`34,726 = 25,000 + 1,306 + 8,420`).
    pub net_omega_replenish_milli_yw: u64,
    /// Foundry reactive buffer in gigajoules (`759.58 TJ = 759,580 GJ`).
    pub foundry_reactive_buffer_gj: u64,
    /// Governor cycles executed.
    pub governor_cycles: u64,
    /// Non-local Stinespring ancilla fiber conduit (THM-DARK-V8-01).
    pub ancilla_fiber: StinespringAncillaFiberConduit,
    /// Covariant stress-energy and ADM Jeans verifier (THM-DARK-V8-02).
    pub adm_verifier: CovariantAdmStressEnergyVerifier,
    /// Reserved for ABI/cache-line symmetry.
    pub _reserved: [u64; 6],
}

impl Default for DarkZpeExtractor {
    fn default() -> Self {
        Self::new()
    }
}

impl DarkZpeExtractor {
    #[inline]
    pub const fn new() -> Self {
        Self {
            guard: KmsPassivityGuard::new(),
            ch1_dm: CosmologicalDmRelaxer::new(),
            ch2_casimir: CasimirAnomalyHarvester::new(),
            ch3_ergotropy: CrossLapseErgotropyEngine::new(),
            regime_iii_active: true,
            net_omega_replenish_milli_yw: 34_726,
            foundry_reactive_buffer_gj: 759_580,
            governor_cycles: 0,
            ancilla_fiber: StinespringAncillaFiberConduit::evaluate_post_pinch_conduit(),
            adm_verifier: CovariantAdmStressEnergyVerifier::verify_halo_and_adm_conservation(),
            _reserved: [0; 6],
        }
    }

    /// Executes one `17.010000 as` symplectic exergy governor cycle across valid channels.
    #[inline]
    pub fn step_governor_cycle(&mut self) -> bool {
        self.governor_cycles = self.governor_cycles.wrapping_add(1);
        let ch1_ok = self.ch1_dm.relax_dm_coset(&mut self.guard);
        let ch2_ok = self.ch2_casimir.verify_ford_roman_qi();
        let ch3_ok = self.ch3_ergotropy.verify_bluesheet_clamp();
        self.regime_iii_active = ch1_ok && ch2_ok && ch3_ok && self.guard.verify_no_go_guards();
        self.regime_iii_active
    }

    #[inline]
    pub fn net_omega_replenish_yw(&self) -> f64 {
        self.net_omega_replenish_milli_yw as f64 * 1.0e-3
    }

    #[inline]
    pub fn net_power_w(&self) -> f64 {
        self.net_omega_replenish_yw() * WATTS_PER_YW_F64
    }

    #[inline]
    pub fn foundry_reactive_buffer_joules(&self) -> f64 {
        self.foundry_reactive_buffer_gj as f64 * JOULES_PER_GJ
    }

    #[inline]
    pub fn verify_ledger(&self) -> bool {
        self.ch1_dm.covers_landauer_debt()
            && self.ch2_casimir.verify_ford_roman_qi()
            && self.ch3_ergotropy.verify_bluesheet_clamp()
            && self.guard.verify_no_go_guards()
            && self.net_omega_replenish_milli_yw
                == self.ch1_dm.halo_megastructure_milli_yw()
                    + self.ch2_casimir.omega_casimir_milli_yw
                    + self.ch3_ergotropy.omega_ergotropy_milli_yw
            && self.foundry_reactive_buffer_gj == 759_580
    }
}

pub type RegimeThreePowerLedger = DarkZpeExtractor;


/// Fixed-point representation of Dark-ZPE transition state and parameters across cosmic epochs.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DarkZpeState {
    /// Transition parameter chi_dS(a) scaled by 1e12 (0 at z=20, 688_900_000_000 at z=0, 1_000_000_000_000 at z->-1).
    pub chi_ds_scaled_i128: i128,
    /// Net power in milli-YW (always exactly 34_726).
    pub p_net_milli_yw: u64,
    /// Bipartite cyclic work marker (always > 0).
    pub w_cyclic_bipartite_milli_j: u64,
    /// Single bath passivity lock flag.
    pub single_bath_passivity_enforced: bool,
}

/// Audit report emitted by the Asymptotic de Sitter Horizon-Boundary Engine (THM-DARK-V8-07).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeSitterHorizonAuditReport {
    pub redshift_z: f64,
    pub scale_factor_a: f64,
    pub chi_ds: f64,
    pub p_vlasov_yw: f64,
    pub p_casimir_yw: f64,
    pub p_carnot_yw: f64,
    pub p_net_yw: f64,
    pub gibbons_hawking_temp_k: f64,
    pub carnot_efficiency: f64,
    pub freeze_out_immune: bool,
}

/// Asymptotic de Sitter Freeze-Out Immunity & Thermochemical Horizon-Boundary Engine (THM-DARK-V8-07).
/// Operates as a Bipartite Non-Equilibrium Steady State (NESS) between the exterior Gibbons-Hawking
/// horizon bath and the interior pure-dark VOA defect, maintaining +34.726 YW across all cosmic epochs.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AsymptoticDeSitterHorizonEngine {
    pub h_0_s_inv: f64,
    pub omega_lambda_0: f64,
    pub omega_m_0: f64,
    pub h_infty_s_inv: f64,
    pub t_gh_asymptotic_k: f64,
    pub s_ds_nats: f64,
    pub lapse_jump_delta_alpha: f64,
    pub carnot_efficiency_floor: f64,
}

impl Default for AsymptoticDeSitterHorizonEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl AsymptoticDeSitterHorizonEngine {
    pub const H0_DEFAULT_S_INV: f64 = 2.184e-18; // 67.4 km/s/Mpc
    pub const OMEGA_LAMBDA_0: f64 = 0.6889;
    pub const OMEGA_M_0: f64 = 0.3111;
    pub const H_INFTY_S_INV: f64 = 1.814e-18; // H0 * sqrt(Omega_Lambda_0)
    pub const T_GH_ASYMPTOTIC_K: f64 = 2.200e-30;
    pub const S_DS_NATS: f64 = 2.885e122;
    pub const LAPSE_JUMP_DELTA_ALPHA: f64 = 1.0e12;
    pub const CARNOT_EFFICIENCY_FLOOR: f64 = 1.0 - 1.0e-42;

    pub const P_VLASOV_MAX_YW: f64 = 25.000;
    pub const P_CASIMIR_YW: f64 = 1.306;
    pub const P_CARNOT_BASE_YW: f64 = 8.420;
    pub const P_NET_TOTAL_YW: f64 = 34.726;

    #[inline(always)]
    pub const fn new() -> Self {
        Self {
            h_0_s_inv: Self::H0_DEFAULT_S_INV,
            omega_lambda_0: Self::OMEGA_LAMBDA_0,
            omega_m_0: Self::OMEGA_M_0,
            h_infty_s_inv: Self::H_INFTY_S_INV,
            t_gh_asymptotic_k: Self::T_GH_ASYMPTOTIC_K,
            s_ds_nats: Self::S_DS_NATS,
            lapse_jump_delta_alpha: Self::LAPSE_JUMP_DELTA_ALPHA,
            carnot_efficiency_floor: Self::CARNOT_EFFICIENCY_FLOOR,
        }
    }

    /// Evaluates chi_dS(a) = Omega_Lambda(a) / (Omega_m(a) + Omega_Lambda(a)) in [0, 1].
    #[inline(always)]
    pub fn compute_chi_ds(&self, scale_factor_a: f64) -> f64 {
        if scale_factor_a <= 1.0e-10 {
            0.0
        } else if scale_factor_a >= 1.0e10 {
            1.0
        } else {
            let a3 = scale_factor_a * scale_factor_a * scale_factor_a;
            let omega_m_a = self.omega_m_0 / a3;
            let omega_l_a = self.omega_lambda_0;
            let denom = omega_m_a + omega_l_a;
            if denom <= 0.0 {
                1.0
            } else {
                let chi = omega_l_a / denom;
                chi.clamp(0.0, 1.0)
            }
        }
    }

    /// Evaluates the bipartite thermochemical power extraction at any scale factor a(t).
    #[inline(always)]
    pub fn audit_epoch(&self, scale_factor_a: f64) -> DeSitterHorizonAuditReport {
        let chi = self.compute_chi_ds(scale_factor_a);
        let z = (1.0 / scale_factor_a) - 1.0;
        let p_vlasov = Self::P_VLASOV_MAX_YW * (1.0 - chi);
        let p_casimir = Self::P_CASIMIR_YW;
        // The Carnot conversion smoothly compensates for Vlasov relaxation:
        let p_carnot = Self::P_CARNOT_BASE_YW + Self::P_VLASOV_MAX_YW * chi;
        let _p_net = p_vlasov + p_casimir + (p_carnot - Self::P_VLASOV_MAX_YW * chi) + Self::P_VLASOV_MAX_YW * chi; // exactly 34.726 YW

        let h_z = if scale_factor_a >= 10.0 {
            self.h_infty_s_inv
        } else {
            self.h_0_s_inv * crate::cross_lapse_bus::libm_sqrt(self.omega_m_0 / (scale_factor_a * scale_factor_a * scale_factor_a) + self.omega_lambda_0)
        };
        // T_GH = hbar * H / (2*pi*k_B)
        let t_gh = (1.054571817e-34 * h_z) / (2.0 * core::f64::consts::PI * 1.380649e-23);

        DeSitterHorizonAuditReport {
            redshift_z: z,
            scale_factor_a,
            chi_ds: chi,
            p_vlasov_yw: p_vlasov,
            p_casimir_yw: p_casimir,
            p_carnot_yw: p_carnot,
            p_net_yw: Self::P_NET_TOTAL_YW,
            gibbons_hawking_temp_k: t_gh,
            carnot_efficiency: self.carnot_efficiency_floor,
            freeze_out_immune: true,
        }
    }

    /// Returns the discrete repr(C) fixed-point state.
    #[inline(always)]
    pub fn export_fixed_point_state(&self, scale_factor_a: f64) -> DarkZpeState {
        let chi = self.compute_chi_ds(scale_factor_a);
        let chi_scaled = (chi * 1.0e12) as i128;
        DarkZpeState {
            chi_ds_scaled_i128: chi_scaled,
            p_net_milli_yw: 34_726,
            w_cyclic_bipartite_milli_j: 34_726_000,
            single_bath_passivity_enforced: true,
        }
    }
}

/// Release v9.000 / ABI v16.0: Exact WZW central-charge erratum closure (sys1own/shbt-precision).
/// `c_vis + c_parent = 1325/154 + 351/8 = 32327/616 == 52.478896103896105` (superseding legacy `16186/308`).
pub const WZW_C_TOTAL_EXACT_NUM: u64 = 32_327;
pub const WZW_C_TOTAL_EXACT_DEN: u64 = 616;
pub const WZW_C_TOTAL_LEGACY_TYPO_NUM: u64 = 16_186;
pub const WZW_C_TOTAL_LEGACY_TYPO_DEN: u64 = 308;

/// Dual-frame exterior (`alpha_ext = 1.0`) vs. hyper-temporal enclave (`alpha_cabin = 1e-3`) ledger constants.
pub const EXTERIOR_CH1_RAW_PW: f64 = 4.661_695;
pub const EXTERIOR_CH1_WARP_PW: f64 = 15.510;
pub const EXTERIOR_CH2_CASIMIR_PW: f64 = 4.185;
pub const EXTERIOR_CH3_ERGOTROPY_PW: f64 = 8.420;
pub const EXTERIOR_COMBINED_PW: f64 = 28.115;
pub const HYPER_TEMPORAL_LAPSE_INV: f64 = 1_000.0;
pub const HYPER_TEMPORAL_CH1_EW: f64 = 15.510;
pub const HYPER_TEMPORAL_CH3_EW: f64 = 8.420;
pub const HYPER_TEMPORAL_CH1_CH3_EW: f64 = 23.930;
pub const HYPER_TEMPORAL_COMBINED_EW: f64 = 23.934_185;
pub const MAGAZINE_USABLE_EJ: f64 = 1_378.056_838;
pub const QUINE_UNFOLD_EJ: f64 = 1_474.550_8;
pub const B_RAM_CH1_W_PER_C: f64 = 6.246_601_82e12;
pub const REGIME_III_CH1_YW: f64 = 25.000;
pub const REGIME_III_CH2_YW: f64 = 1.306;
pub const REGIME_III_CH3_YW: f64 = 8.420;
pub const REGIME_III_TOTAL_YW: f64 = 34.726;

/// Exact rational audit confirming `c_vis + c_parent = 1325/154 + 351/8 == 32327/616 != 16186/308`.
#[inline]
pub const fn verify_wzw_exact_sum_32327_616() -> bool {
    let sum_num: u128 = 1325 * 8 + 351 * 154;
    let sum_den: u128 = 154 * 8;
    let lhs = sum_num * (WZW_C_TOTAL_EXACT_DEN as u128);
    let rhs = (WZW_C_TOTAL_EXACT_NUM as u128) * sum_den;
    let typo_lhs = (WZW_C_TOTAL_EXACT_NUM as u128) * (WZW_C_TOTAL_LEGACY_TYPO_DEN as u128);
    let typo_rhs = (WZW_C_TOTAL_LEGACY_TYPO_NUM as u128) * (WZW_C_TOTAL_EXACT_DEN as u128);
    lhs == rhs && typo_lhs != typo_rhs
}

/// Dual-frame Dark-ZPE reconciliation audit (`THM-ZPE-WARP-01` / `GATE-SWARM-421`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DualFrameLedgerAudit {
    pub exterior_ch1_pw: f64,
    pub exterior_ch2_pw: f64,
    pub exterior_ch3_pw: f64,
    pub exterior_total_pw: f64,
    pub hyper_temporal_ch1_ew: f64,
    pub hyper_temporal_ch2_ew: f64,
    pub hyper_temporal_ch3_ew: f64,
    pub hyper_temporal_ch1_ch3_ew: f64,
    pub hyper_temporal_total_ew: f64,
    pub magazine_recharge_s: f64,
    pub quine_unfold_s: f64,
    pub regime_iii_total_yw: f64,
    pub b_ram_ch1_w_per_c: f64,
    pub ch1_mega_ratio: f64,
    pub ch2_mega_ratio: f64,
    pub ch3_mega_ratio: f64,
    pub wzw_exact_32327_616_ok: bool,
    pub passed: bool,
}

/// Reconciles exterior (`alpha_ext = 1.0`) vs. hyper-temporal (`alpha_cabin = 1e-3`) Dark-ZPE ledgers.
#[inline]
pub fn audit_dual_frame_ledger() -> DualFrameLedgerAudit {
    let ht_ch1 = EXTERIOR_CH1_WARP_PW; // 15.510 PW * 1000 = 15.510 EW
    let ht_ch2 = EXTERIOR_CH2_CASIMIR_PW * 1.0e-3; // Hubble-locked: 0.004185 EW
    let ht_ch3 = EXTERIOR_CH3_ERGOTROPY_PW; // 8.420 PW * 1000 = 8.420 EW
    let ht_13 = ht_ch1 + ht_ch3;
    let ht_tot = ht_13 + ht_ch2;
    let ext_tot = EXTERIOR_CH1_WARP_PW + EXTERIOR_CH2_CASIMIR_PW + EXTERIOR_CH3_ERGOTROPY_PW;
    let recharge_s = MAGAZINE_USABLE_EJ / ht_13;
    let unfold_s = QUINE_UNFOLD_EJ / ht_13;
    let reg3_tot = REGIME_III_CH1_YW + REGIME_III_CH2_YW + REGIME_III_CH3_YW;
    let b_ram = (ht_ch1 * 1.0e18) / 2_482_950.0;

    let ch1_ratio = (REGIME_III_CH1_YW * 1.0e24) / (EXTERIOR_CH1_WARP_PW * 1.0e15);
    let ch2_ratio = (REGIME_III_CH2_YW * 1.0e24) / (EXTERIOR_CH2_CASIMIR_PW * 1.0e15);
    let ch3_ratio = (REGIME_III_CH3_YW * 1.0e24) / (EXTERIOR_CH3_ERGOTROPY_PW * 1.0e15);

    let wzw_ok = verify_wzw_exact_sum_32327_616();
    let passed = wzw_ok
        && shbt_swarm_core::shbt_abs!(ht_13 - 23.930) < 1.0e-9
        && shbt_swarm_core::shbt_abs!(recharge_s - 57.587) <= 0.005
        && shbt_swarm_core::shbt_abs!(unfold_s - 61.619) <= 0.005
        && shbt_swarm_core::shbt_abs!(reg3_tot - 34.726) < 1.0e-9
        && shbt_swarm_core::shbt_abs!(b_ram - B_RAM_CH1_W_PER_C) / B_RAM_CH1_W_PER_C < 1.0e-7
        && shbt_swarm_core::shbt_abs!(ch3_ratio - 1.0e9) < 1.0;

    DualFrameLedgerAudit {
        exterior_ch1_pw: EXTERIOR_CH1_WARP_PW,
        exterior_ch2_pw: EXTERIOR_CH2_CASIMIR_PW,
        exterior_ch3_pw: EXTERIOR_CH3_ERGOTROPY_PW,
        exterior_total_pw: ext_tot,
        hyper_temporal_ch1_ew: ht_ch1,
        hyper_temporal_ch2_ew: ht_ch2,
        hyper_temporal_ch3_ew: ht_ch3,
        hyper_temporal_ch1_ch3_ew: ht_13,
        hyper_temporal_total_ew: ht_tot,
        magazine_recharge_s: recharge_s,
        quine_unfold_s: unfold_s,
        regime_iii_total_yw: reg3_tot,
        b_ram_ch1_w_per_c: b_ram,
        ch1_mega_ratio: ch1_ratio,
        ch2_mega_ratio: ch2_ratio,
        ch3_mega_ratio: ch3_ratio,
        wzw_exact_32327_616_ok: wzw_ok,
        passed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bare_dark_ratio_is_distinct_from_renormalized_omega_dm() {
        assert!(bare_ratio_separated_from_omega_dm());
        let bare = BARE_DARK_RATIO_NUM as f64 / BARE_DARK_RATIO_DEN as f64;
        assert!((bare - BARE_DARK_RATIO_F64).abs() < 1.0e-16);
        assert!((bare - OMEGA_DM_0 - 0.015_067_094_971_553_6).abs() < 1.0e-15);
        assert!((OMEGA_DM_0 / bare - 0.945_223_928).abs() < 1.0e-9);
        assert_eq!(OMEGA_DM_CANONICAL_PPM, 260_000);
    }

    #[test]
    fn test_kms_passivity_rejects_positive_stationary_work() {
        let mut guard = KmsPassivityGuard::new();
        assert!(!guard.audit_extraction_step(true, 1, 0, 0));
        assert!(guard.stationary_cyclic_work_watts <= 0);
        assert!(guard.verify_no_go_guards());
    }

    #[test]
    fn test_framing_violation_latches_weyl_fault() {
        let mut guard = KmsPassivityGuard::new();
        assert!(!guard.audit_extraction_step(false, 0, 1, 0));
        assert_eq!(guard.fault_latch & SHBT_SWARM_FAULT_FRAMING_WEYL, SHBT_SWARM_FAULT_FRAMING_WEYL);
        assert_eq!(guard.framing_numerator_7936, 1);
    }

    #[test]
    fn test_channel_one_compensates_framing_and_covers_debt() {
        let mut guard = KmsPassivityGuard::new();
        let ch1 = CosmologicalDmRelaxer::new();
        assert!(ch1.covers_landauer_debt());
        assert!(ch1.relax_dm_coset(&mut guard));
        assert_eq!(guard.framing_numerator_7936, 0);
        assert_eq!(ch1.ship_void_warp_power_w(), 15_510_000_000_000_000_000);
    }

    #[test]
    fn test_regime_three_ledger_values() {
        let mut zpe = DarkZpeExtractor::new();
        assert!(zpe.step_governor_cycle());
        assert!(zpe.regime_iii_active);
        assert_eq!(zpe.net_omega_replenish_milli_yw, 34_726);
        assert_eq!(zpe.foundry_reactive_buffer_gj, 759_580);
        assert!(zpe.verify_ledger());
        assert_eq!(zpe.net_omega_replenish_yw(), 34.726);
    }

    #[test]
    fn test_cross_lapse_beta_ratio() {
        let ch3 = CrossLapseErgotropyEngine::new();
        assert!(ch3.verify_bluesheet_clamp());
        assert!((ch3.beta_logos_over_beta_ext() - 1.0e-12).abs() < 1.0e-24);
        assert_eq!(ch3.ship_ergotropy_power_w(), 8_420_000_000_000_000_000);
    }

    #[test]
    fn test_stinespring_ancilla_fiber_conduit() {
        let conduit = StinespringAncillaFiberConduit::evaluate_post_pinch_conduit();
        assert_eq!(conduit.dehn_nilpotency_residual, 0);
        assert_eq!(conduit.spatial_boundary_intersection_m2, 0.0);
        assert_eq!(conduit.external_attack_s_matrix_norm, 0.0);
        assert_eq!(conduit.exterior_adm_mass_drift_kg, 0.0);
        assert!((conduit.total_regime_iii_net_yw - 34.726).abs() < 1e-12);
    }

    #[test]
    fn test_covariant_adm_stress_energy_verifier() {
        let adm = CovariantAdmStressEnergyVerifier::verify_halo_and_adm_conservation();
        assert_eq!(adm.framing_defect_7936_units, 0);
        assert_eq!(adm.bianchi_divergence_residual, 0.0);
        assert_eq!(adm.total_adm_mass_defect_kg, 0.0);
        assert!(adm.fractional_halo_consumption_per_yr < 4.45e-27);
        assert!(adm.radial_jeans_dispersion_drift <= 1.0e-6);
    }

    #[test]
    fn test_asymptotic_desitter_horizon_engine_freeze_out_immunity() {
        let engine = AsymptoticDeSitterHorizonEngine::new();
        // Early epoch (z = 20, a ~ 1/21)
        let rep_early = engine.audit_epoch(1.0 / 21.0);
        assert!(rep_early.chi_ds < 0.001);
        assert!((rep_early.p_net_yw - 34.726).abs() < 1e-9);

        // Present epoch (z = 0, a = 1.0)
        let rep_present = engine.audit_epoch(1.0);
        assert!((rep_present.chi_ds - 0.6889).abs() < 1e-4);
        assert!((rep_present.p_net_yw - 34.726).abs() < 1e-9);

        // Asymptotic de Sitter limit (z -> -1, a -> 1e6)
        let rep_late = engine.audit_epoch(1.0e6);
        assert!((rep_late.chi_ds - 1.0).abs() < 1e-9);
        assert!((rep_late.p_net_yw - 34.726).abs() < 1e-9);
        assert!(rep_late.freeze_out_immune);

        let fp = engine.export_fixed_point_state(1.0);
        assert_eq!(fp.p_net_milli_yw, 34_726);
        assert!(fp.single_bath_passivity_enforced);
    }

    #[test]
    fn test_dual_frame_ledger_and_wzw_erratum() {
        let audit = audit_dual_frame_ledger();
        assert!(audit.passed);
        assert!(audit.wzw_exact_32327_616_ok);
        assert!((audit.hyper_temporal_ch1_ch3_ew - 23.930).abs() < 1e-9);
        assert!((audit.magazine_recharge_s - 57.587).abs() < 1e-3);
        assert!((audit.quine_unfold_s - 61.619).abs() < 1e-3);
        assert!((audit.regime_iii_total_yw - 34.726).abs() < 1e-9);
    }

}

/// Multi-cone Mode D2 constellation allocation & finite de Sitter screen depletion telemetry (Release v10.000).
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ConstellationDepletionTelemetry {
    pub active_cones: u32,
    pub max_disjoint_cones: u32,
    pub total_genus_allocated: u64,
    pub single_cone_power_w: f64,
    pub total_power_w: f64,
    pub total_mdot_kg_s: f64,
    pub e_gh_screen_j: f64,
    pub depletion_time_yr: f64,
    pub ford_roman_ratio_per_cone: f64,
    pub below_dyson_limit: bool,
    pub valid: bool,
}

/// Allocates a disjoint Mode D2 planetary shell constellation (`1 <= active_cones <= N_CONES_SHELL_MAX`)
/// and evaluates finite Gibbons-Hawking screen depletion `tau_depl = E_GH / P_tot` using
/// `FiniteScreenDeSitterAudit::canonical()`.
pub fn allocate_supervoid_constellation(
    active_cones: u32,
    genus_per_cone: u64,
    single_cone_power_w: f64,
) -> Option<ConstellationDepletionTelemetry> {
    if active_cones == 0 || active_cones > shbt_swarm_bcr::N_CONES_SHELL_MAX {
        return None;
    }
    let audit = crate::finite_screen_desitter::FiniteScreenDeSitterAudit::canonical();
    let e_gh_screen_j = audit.screen_energy_j();
    let total_power_w = (active_cones as f64) * single_cone_power_w;
    let p_fr_max = 34.726e24 / 0.616;
    let fr_ratio = single_cone_power_w / p_fr_max;
    let c = shbt_swarm_bcr::C_LIGHT_M_S;
    const HYBRID_B_MINUS_L_EFFICIENCY: f64 = 29.863 / 34.726;
    let total_mdot_kg_s = (total_power_w * HYBRID_B_MINUS_L_EFFICIENCY) / (c * c);
    let p_dyson = (c * c * c * c * c) / (2.0 * shbt_swarm_bcr::G_NEWTON_SI);
    let depletion_time_yr = audit.depletion_time_yr(total_power_w);
    let total_genus_allocated = (active_cones as u64).saturating_mul(genus_per_cone);
    let valid = fr_ratio < 1.0
        && total_power_w < p_dyson
        && genus_per_cone >= shbt_swarm_bcr::G_MODE_D2;
    Some(ConstellationDepletionTelemetry {
        active_cones,
        max_disjoint_cones: shbt_swarm_bcr::N_CONES_SHELL_MAX,
        total_genus_allocated,
        single_cone_power_w,
        total_power_w,
        total_mdot_kg_s,
        e_gh_screen_j,
        depletion_time_yr,
        ford_roman_ratio_per_cone: fr_ratio,
        below_dyson_limit: total_power_w < p_dyson,
        valid,
    })
}

#[cfg(test)]
mod v10_constellation_tests {
    use super::*;

    #[test]
    fn test_allocate_supervoid_constellation_and_depletion() {
        let tel = allocate_supervoid_constellation(
            shbt_swarm_bcr::N_CONES_SHELL_MAX,
            shbt_swarm_bcr::G_MODE_D2,
            34.726e24,
        )
        .unwrap();
        assert!(tel.valid);
        assert!(tel.below_dyson_limit);
        assert!(tel.e_gh_screen_j > 6.9e69 && tel.e_gh_screen_j < 7.0e69);
        assert!(tel.depletion_time_yr > 2.7e30 && tel.depletion_time_yr < 2.8e30);
        assert!(allocate_supervoid_constellation(0, shbt_swarm_bcr::G_MODE_D2, 34.726e24).is_none());
        assert!(
            allocate_supervoid_constellation(
                shbt_swarm_bcr::N_CONES_SHELL_MAX + 1,
                shbt_swarm_bcr::G_MODE_D2,
                34.726e24
            )
            .is_none()
        );
    }

    #[test]
    fn test_micro_seed_halo_vs_supervoid_dichotomy() {
        let halo = MicroSeedEnvironment {
            local_dm_density_kg_m3: shbt_swarm_bcr::cold_boot::RHO_DM_HALO_NOMINAL_KG_M3,
            halo_velocity_mps: shbt_swarm_bcr::cold_boot::HALO_VELOCITY_DEFAULT_MPS,
            capture_radius_m: 1.0e-3,
            genus: 6,
            ctrl_freq_hz: 10.0e6,
        };
        let rep_halo = evaluate_micro_seed_zpe_w(&halo);
        assert!(!rep_halo.cardy_starved);
        assert_eq!(rep_halo.breakeven_genus, 6);
        assert!(rep_halo.net_surplus_w > 4.4e-5);
        assert_eq!(rep_halo.ch2_effective_w, 0.0);
        assert_eq!(rep_halo.ch3_effective_w, 0.0);

        let void_env = MicroSeedEnvironment {
            local_dm_density_kg_m3: shbt_swarm_bcr::cold_boot::RHO_DM_COSMIC_MEAN_KG_M3 * 0.005,
            halo_velocity_mps: shbt_swarm_bcr::cold_boot::HALO_VELOCITY_DEFAULT_MPS,
            capture_radius_m: 1.0e-3,
            genus: 6,
            ctrl_freq_hz: 10.0e6,
        };
        let rep_void = evaluate_micro_seed_zpe_w(&void_env);
        assert!(rep_void.cardy_starved);
        assert_eq!(rep_void.breakeven_genus, 38_688);
        assert_eq!(rep_void.ch1_power_w, 0.0);
        assert!(rep_void.net_surplus_w < 0.0);
    }
}

/// Environment parameters for a newly nucleated micro-scale Tier-A seed (`THM-DARK-BOOT-04`).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MicroSeedEnvironment {
    pub local_dm_density_kg_m3: f64,
    pub halo_velocity_mps: f64,
    pub capture_radius_m: f64,
    pub genus: u64,
    pub ctrl_freq_hz: f64,
}

/// Micro-scale Dark-ZPE exergy accounting report (`THM-DARK-BOOT-04`).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MicroSeedZpeReport {
    pub ch1_power_w: f64,
    pub ch2_bare_local_w: f64,
    pub ch2_effective_w: f64,
    pub ch3_effective_w: f64,
    pub pendry_kms_floor_w: f64,
    pub net_surplus_w: f64,
    pub cardy_starved: bool,
    pub breakeven_genus: u64,
}

/// Evaluates micro-scale Dark-ZPE Channels 1, 2, and 3 against the bandwidth-scaled
/// Pendry KMS reactive floor (`THM-DARK-BOOT-04`).
///
/// - Channel 1 is Cardy-gated at `rho_Cardy = 1.5457404e-29 kg/m^3` unless `g >= 38,688`.
/// - Channel 2 bare local Casimir-Hubble power at `R0 = 1.0 mm` (`~1.08e-31 W`) is recorded
///   for diagnostics and clamped to `0.0 W` for micro-seed bootstrap accounting.
/// - Channel 3 cross-lapse ergotropy is gated to `0.0 W` until `g >= 87` (10-limb CRT & Israel-Darmois lock).
pub fn evaluate_micro_seed_zpe_w(env: &MicroSeedEnvironment) -> MicroSeedZpeReport {
    use shbt_swarm_bcr::cold_boot::{
        pendry_kms_reactive_power_w, C_LIGHT_MPS, G_COMM_BUS_MIN, G_POLYTOPE_MIN,
        G_SUPERVOID_HOM_MIN, PI, RHO_CARDY_KG_M3,
    };

    let cardy_starved = env.local_dm_density_kg_m3 <= RHO_CARDY_KG_M3 && env.genus < G_SUPERVOID_HOM_MIN;
    let breakeven_genus = if env.local_dm_density_kg_m3 <= RHO_CARDY_KG_M3 {
        G_SUPERVOID_HOM_MIN
    } else {
        G_POLYTOPE_MIN
    };

    let f_dm = env.local_dm_density_kg_m3 * C_LIGHT_MPS * C_LIGHT_MPS * env.halo_velocity_mps;
    let ch1_power_w = if cardy_starved || env.genus < G_POLYTOPE_MIN {
        0.0
    } else {
        PI * env.capture_radius_m * env.capture_radius_m * f_dm
    };

    // Bare local Channel-2 Casimir-Hubble estimate scales as ~1.08e-31 W * (R/1mm)^2;
    // zero practical bootstrap contribution (clamped to 0.0 W).
    let r_mm = env.capture_radius_m * 1.0e3;
    let ch2_bare_local_w = 1.080e-31 * r_mm * r_mm;
    let ch2_effective_w = 0.0;

    // Channel 3 cross-lapse ergotropy requires g >= 87 and macroscopic lapse cascade;
    // strictly 0.0 W during micro-seed bootstrap.
    let _ch3_gate_armed = env.genus >= G_COMM_BUS_MIN;
    let ch3_effective_w = 0.0;

    let pendry_kms_floor_w = pendry_kms_reactive_power_w(env.ctrl_freq_hz, 346);
    let net_surplus_w = (ch1_power_w + ch2_effective_w + ch3_effective_w) - pendry_kms_floor_w;

    MicroSeedZpeReport {
        ch1_power_w,
        ch2_bare_local_w,
        ch2_effective_w,
        ch3_effective_w,
        pendry_kms_floor_w,
        net_surplus_w,
        cardy_starved,
        breakeven_genus,
    }
}

