//! `crates/shbt-swarm-logos/src/dark_bcr.rs`
//! Release v10.000 Dark-OS Bridge & Re-export for `shbt-swarm-bcr`.
//! Unifies `DarkOsKernel` (`VoaIsaOpcode` 0x00..0x0F, `M_5(Z[zeta_10])`) with
//! `DarkBcrController` (`PureDarkCharacterManipulator`) at `tau_KZ = 17.010000 as`.

#![forbid(unsafe_code)]

pub use shbt_swarm_bcr::*;

use crate::dark_os_kernel::{
    CrtPrimaryModule, CyclotomicMatrix2x2, CyclotomicMatrix5x5, DarkOsKernel,
    GaloisCrtNormProjector, VoaIsaOpcode, CRT_IDEMPOTENTS,
};

/// Unified `SHBT-LOGOS-312` + `Dark-BCR` controller coupling `DarkOsKernel` VOA-ISA retirement
/// directly to the 5-domain pure-dark character manipulator.
#[derive(Copy, Clone, Debug)]
pub struct LogosDarkBcrBridge {
    pub kernel: DarkOsKernel,
    pub controller: DarkBcrController,
}

impl Default for LogosDarkBcrBridge {
    fn default() -> Self {
        Self::new_nominal(G_NOM_DEFAULT)
    }
}

impl LogosDarkBcrBridge {
    /// Initializes in autonomous Tier A mode (`g_alloc >= 6`, `theta_core = pi/2`).
    #[inline]
    pub const fn new_nominal(genus_alloc: u64) -> Self {
        Self {
            kernel: DarkOsKernel::new(),
            controller: DarkBcrController::new_nominal(genus_alloc),
        }
    }

    /// Initializes in Stage-0 pre-dark Tier B cold-start state (`g_alloc == 0`).
    #[inline]
    pub const fn new_cold_start() -> Self {
        Self {
            kernel: DarkOsKernel::new(),
            controller: DarkBcrController::new_cold_start(),
        }
    }

    /// Verifies that `GaloisCrtNormProjector::CRT_IDEMPOTENTS` and `dark_os_kernel::CRT_IDEMPOTENTS`
    /// match the strict non-conflated dual CRT ring constants in `shbt-swarm-bcr`.
    #[inline]
    pub fn verify_dual_crt_parity(&self) -> bool {
        let mut i = 0;
        while i < 6 {
            if GaloisCrtNormProjector::CRT_IDEMPOTENTS[i] != PRIM_IDEMPOTENTS[i] as u64 {
                return false;
            }
            if CRT_IDEMPOTENTS[i] != COND_IDEMPOTENTS[i] as u64 {
                return false;
            }
            i += 1;
        }
        verify_dual_crt_ring_separation()
            && CyclotomicMatrix5x5::LAMBDA_ENTANGLE.verify_zero_leakage()
            && CyclotomicMatrix2x2::verify_non_abelian_cyclotomic_identities()
    }

    /// Retires the matching `VoaIsaOpcode` inside `DarkOsKernel` and dispatches one
    /// flat-KZ (`17.010000 as`) tick of `DarkBcrController`.
    pub fn dispatch_unified_domain(
        &mut self,
        target: DarkBcrActuationTarget,
        spec_rad_q32: u64,
        kz_curv_norm_q32: u32,
        semicausal_comm_q32: u64,
    ) -> Result<DarkBcrStepReceipt, DarkBcrFault> {
        let opcode = match target {
            DarkBcrActuationTarget::MatterFold { .. } => VoaIsaOpcode::VoaCartanFold346,
            DarkBcrActuationTarget::GhostGravity { .. } => VoaIsaOpcode::VoaSp2gRelabel,
            DarkBcrActuationTarget::WarpSoliton { .. } => VoaIsaOpcode::VoaKzHolonomyStep,
            DarkBcrActuationTarget::CrossLapseLens { .. } => VoaIsaOpcode::VoaTomitaCocycle,
            DarkBcrActuationTarget::QuineImprint { .. } => VoaIsaOpcode::VoaGaloisSnap,
        };
        let state_a = CrtPrimaryModule::from_primary_index(self.controller.kz_ticks);
        let state_b = CrtPrimaryModule::from_primary_index(1);
        let (_out_mod, _clean) = self.kernel.execute_voa_instruction(opcode, state_a, state_b);
        self.controller.dispatch_tick_checked(
            target,
            spec_rad_q32,
            kz_curv_norm_q32,
            semicausal_comm_q32,
            &PRIM_IDEMPOTENTS,
            &COND_IDEMPOTENTS,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_logos_dark_bcr_bridge_all_five_domains() {
        let mut bridge = LogosDarkBcrBridge::new_nominal(G_NOM_DEFAULT);
        assert!(bridge.verify_dual_crt_parity());

        let targets = [
            DarkBcrActuationTarget::MatterFold {
                space_group_id: 227,
                phase_class: TargetPhaseClass::CrystallineSpaceGroup,
                target_theta_q30: THETA_VISIBLE_Q30,
                dh_vis_q32_32: 120 << 32,
                fracton_layers: 20,
            },
            DarkBcrActuationTarget::GhostGravity {
                delta_n_bits_lo: 8_708_200,
                delta_n_bits_hi: 0,
                target_accel_ug: 1_000_000,
                standoff_mm: 12_500,
                zeta_cong_log10_q16: -39 << 16,
            },
            DarkBcrActuationTarget::WarpSoliton {
                mode: FocusingMode::ModeD2,
                vs_over_c_q16: 0x0001_0000,
                delta_wall_mm: 3_724_657,
                ccz4_theta_log10_q16: -20 << 16,
            },
            DarkBcrActuationTarget::CrossLapseLens {
                delta_alpha_log10_q16: 6 << 16,
                dilation_err_log10_q16: -60 << 16,
                israel_sigma_q32: 0,
            },
            DarkBcrActuationTarget::QuineImprint {
                ribbon_id: 0x312,
                cyclotomic_err_q32: 0,
                target_theta_q30: THETA_PURE_DARK_Q30,
            },
        ];

        for (idx, t) in targets.iter().enumerate() {
            let receipt = bridge
                .dispatch_unified_domain(*t, RHO_SPEC_UNITY_Q32, 0, 0)
                .unwrap();
            assert_eq!(receipt.kz_tick_index, (idx + 1) as u64);
            assert_eq!(receipt.q_internal_dark_zj, 0);
        }
        assert_eq!(bridge.kernel.voa_ops_executed, 5);
    }
}
