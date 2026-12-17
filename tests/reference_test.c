/*
 * tests/reference_test.c
 * C11 Static & Runtime Verification Suite for SHBT-MMIO-SWARM v15.2 (832 B) + Phase 6.1 ABI v15.2 (128 B),
 * 64-Bank UnifiedStinespringHyperFrame, SECDED Hamming(72,64), and Crowbar Interlocks.
 */

#include <stdio.h>
#include <stddef.h>
#include <string.h>
#include <assert.h>
#include "../include/shbt_swarm_mmio.h"
#include "../include/shbt_mmio_apotheosis.h"
#include "../include/shbt_nested_sim_abi.h"
#include "../include/shbt_zpe_warp_abi.h"
#include "../include/shbt_swarm_abi_v17.h"
#include "../include/shbt_swarm_abi_v18.h"
#include "../include/shbt_swarm_abi_v19.h"
#include "../include/shbt_swarm_abi_v20.h"
#include "../kernel/include/shbt_ecc.h"

/* The standalone `gcc tests/reference_test.c` verification command has no separate
 * kernel library link step, so compile the freestanding kernel translation units
 * directly into this test binary. */
#include "../kernel/src/shbt_ecc.c"
#include "../kernel/src/shbt_swarm_kernel.c"

static shbt_unified_stinespring_hyperframe_t g_test_hyperframe;
static shbt_swarm_mmio_t g_test_mmio;

int main(void) {
    /* 1. Verify struct sizes and field offsets */
    assert(sizeof(shbt_sten_dark_telemetry_t) == 356U);
    assert(sizeof(shbt_unified_stinespring_frame_t) == 2112U);
    assert(sizeof(shbt_unified_stinespring_hyperframe_t) == 135168U);
    assert(sizeof(shbt_swarm_mmio_t) == 128U);
    assert(sizeof(shbt_mmio_cacheline_10_divertor_t) == 64U);
    assert(sizeof(shbt_aegis_absolute_cl11_t) == 64U);
    assert(sizeof(shbt_dark_os_zpe_cl12_t) == 64U);
    assert(sizeof(shbt_swarm_cl5_foundry_t) == 64U);
    assert(sizeof(shbt_swarm_cl5_elysium_biosphere_t) == 64U);
    assert(sizeof(shbt_swarm_mmio_regs_t) == 832U);
    assert(sizeof(shbt_mar_omega_aperture_t) == 256U);
    assert(sizeof(shbt_universal_harvest_aperture_t) == 256U);
    assert(sizeof(shbt_swarm_mmio_v12_t) == 704U);
    assert(sizeof(shbt_swarm_mmio_v13_t) == 704U);
    assert(sizeof(shbt_swarm_mmio_v14_t) == 768U);
    assert(sizeof(shbt_swarm_mmio_v15_t) == 832U);
    assert(sizeof(shbt_nested_sim_mmio_regs_t) == 128U);
    assert(offsetof(shbt_swarm_mmio_regs_t, abi_version) == 0x00C0U);
    assert(offsetof(shbt_swarm_mmio_regs_t, chiral_ee_q16) == 0x0100U);
    assert(offsetof(shbt_swarm_mmio_regs_t, clathrate_vortex_drift_velocity) == 0x0118U);
    assert(offsetof(shbt_swarm_mmio_regs_t, branch_prune_entropy_debt) == 0x0134U);
    assert(offsetof(shbt_swarm_mmio_regs_t, eddington_damping_factor) == 0x01C0U);
    assert(offsetof(shbt_swarm_mmio_regs_t, dark_ledger_anyon_braid_count) == 0x01E0U);
    assert(offsetof(shbt_swarm_mmio_regs_t, omega_gross_power_watts) == 0x0240U);
    assert(offsetof(shbt_swarm_mmio_regs_t, power_bus_arbiter_flags) == 0x0268U);
    assert(offsetof(shbt_swarm_mmio_regs_t, cl10_divertor) == 0x0280U);
    assert(offsetof(shbt_swarm_mmio_regs_t, cl11_aegis_absolute) == 0x02C0U);
    assert(offsetof(shbt_swarm_mmio_regs_t, cl12_dark_os_zpe) == 0x0300U);
    assert(offsetof(shbt_dark_os_zpe_cl12_t, zpe_ch1_dm_power_w) == 0x20U);
    assert(sizeof(shbt_galactic_aperture_mmio_t) == 256U);
    assert(sizeof(shbt_dense_matter_mmio_t) == 160U);
    assert(sizeof(shbt_mera_gal_addr_t) == 64U);
    assert(sizeof(shbt_elysium_hab_ctrl_t) == 64U);
    assert(sizeof(shbt_aegis_ctrl_t) == 128U);
    assert(sizeof(shbt_omega_ctrl_t) == 256U);
    assert(sizeof(shbt_logos_core_ctrl_t) == 64U);
    assert(sizeof(shbt_logos_therm_shunt_t) == 64U);
    assert(sizeof(shbt_logos_omnibus_ctrl_t) == 128U);
    assert(sizeof(shbt_logos_ctrl_t) == 256U);
    assert(sizeof(shbt_causal_observer_frame_t) == 128U);
    assert(sizeof(shbt_vessel_admissibility_cert_t) == 64U);
    assert(sizeof(shbt_apotheosis_ctrl_t) == 256U);
    assert(sizeof(shbt_omega_ext_ctrl_t) == 32U);
    assert(sizeof(shbt_logos_ext_ctrl_t) == 32U);
    assert(sizeof(shbt_apoth_ext_ctrl_t) == 32U);

    /* Verify Phase 5B, Phase 6 & v13.0 ABI & control definitions */
    assert(SHBT_SWARM_ABI_VERSION == 0x000F0312U);
    assert(SHBT_SWARM_ABI_VERSION_V12 == 0x000C0312U);
    assert(SHBT_SWARM_ABI_VERSION_V13 == 0x000D0312U);
    assert(SHBT_SWARM_ABI_VERSION_V14 == 0x000E0312U);
    assert(SHBT_SWARM_ABI_VERSION_V15 == 0x000F0312U);
    assert(SHBT_SWARM_FORMAL_PROOFS_COUNT == 136U);
    assert(SHBT_SWARM_HIL_GATES_COUNT == 420U);
    assert(SHBT_SWARM_ABI_MINOR_REV == 2U);

    /* Phase 6.1 SHBT-RECURSIVE-MULTIVERSE aperture (ABI v15.2, 128 B @ 0x7000B000) */
    assert(sizeof(shbt_nested_sim_mmio_regs_t) == 128U);
    assert(_Alignof(shbt_nested_sim_mmio_regs_t) == 64U);
    assert(SHBT_NESTED_SIM_ABI_VERSION_V15_2 == 0x000F0002U);
    assert(offsetof(shbt_nested_sim_mmio_regs_t, root_ctrl) == 0x00U);
    assert(offsetof(shbt_nested_sim_mmio_regs_t, depth_current) == 0x08U);
    assert(offsetof(shbt_nested_sim_mmio_regs_t, merkle_seed) == 0x10U);
    assert(offsetof(shbt_nested_sim_mmio_regs_t, abi_regime_ctrl) == 0x18U);
    assert(offsetof(shbt_nested_sim_mmio_regs_t, entropy_budget) == 0x20U);
    assert(offsetof(shbt_nested_sim_mmio_regs_t, interface_s_norm_q16_48) == 0x28U);
    assert(offsetof(shbt_nested_sim_mmio_regs_t, safeword_latch) == 0x30U);
    assert(offsetof(shbt_nested_sim_mmio_regs_t, interface_mi_flux_q32_32) == 0x38U);
    assert(offsetof(shbt_nested_sim_mmio_regs_t, cbf_trip_status) == 0x40U);
    assert(offsetof(shbt_nested_sim_mmio_regs_t, oracle_fault_branch_reg) == 0x48U);
    assert(offsetof(shbt_nested_sim_mmio_regs_t, phi_mera_thresh_q16_48) == 0x50U);
    assert(offsetof(shbt_nested_sim_mmio_regs_t, crt_6lane_genus_state) == 0x58U);
    assert(offsetof(shbt_nested_sim_mmio_regs_t, hereditary_x1_digest) == 0x60U);
    assert(SHBT_NESTED_SIM_ABI_REGIME_CTRL_ADDR - SHBT_NESTED_SIM_MMIO_BASE == 0x18U);
    assert(SHBT_NESTED_SIM_HERED_X1_DIGEST_ADDR - SHBT_NESTED_SIM_MMIO_BASE == 0x60U);
    assert(SHBT_PHI_MERA_SAPIENCE_THRESH_UQ16_48 == (UINT64_C(64) << 48));
    assert(SHBT_DARK_N_PRIM_MODULUS == 16U * 3U * 5U * 7U * 11U * 157U);
    assert(SHBT_DARK_N_PRIM_MODULUS == 2901360U);
    assert(SHBT_DARK_N_PRIM_MODULUS == 8U * SHBT_DARK_D_COND_MODULUS);
    assert(SHBT_DARK_D_COND_MODULUS == 362670U);
    assert(SHBT_KZ_CLOCK_FEMTO_AS == 17010000U);
    {
        static shbt_nested_sim_mmio_regs_t ns;
        atomic_store(&ns.abi_regime_ctrl, (uint64_t)SHBT_NESTED_SIM_ABI_VERSION_V15_2
                     | SHBT_REGIME_II_AUTONOMOUS_BOUNDARY | SHBT_REGIME_PINCH_LOCKED_BIT
                     | SHBT_REGIME_HEREDITARY_X1_COMPILED_BIT | SHBT_REGIME_MIYAMOTO_ZERO_LEAK_BIT
                     | SHBT_REGIME_BRAUER_PICARD_LOCK_BIT);
        atomic_store(&ns.phi_mera_thresh_q16_48, SHBT_PHI_MERA_SAPIENCE_THRESH_UQ16_48);
        atomic_store(&ns.interface_s_norm_q16_48, UINT64_C(0));
        uint64_t rc = atomic_load(&ns.abi_regime_ctrl);
        assert((rc & SHBT_REGIME_ABI_MASK) == 0x000F0002U);
        assert((rc & SHBT_REGIME_MODE_MASK) == SHBT_REGIME_II_AUTONOMOUS_BOUNDARY);
        assert((rc & SHBT_REGIME_FIBER_CONDUIT_OPEN_BIT) == 0U);
        assert(atomic_load(&ns.phi_mera_thresh_q16_48) == UINT64_C(0x0040000000000000));
        assert(atomic_load(&ns.interface_s_norm_q16_48) == 0U);
        assert((SHBT_NEST_FAULT_ORACLE_NOGO_TRIP | SHBT_NEST_FAULT_INTERFACE_CONSERV_ERR
                | SHBT_NEST_FAULT_KO_DIM_CONTRACTION | SHBT_NEST_FAULT_MIYAMOTO_LOG_LEAK
                | SHBT_NEST_FAULT_EGRESS_ORACLE_SMUGGLE | SHBT_NEST_FAULT_BRANCH_QUOTA_DIVERGE
                | SHBT_NEST_FAULT_POLLING_IN_REGIME_II) == 0x7FU);
    }
    assert(SHBT_SWARM_MMIO_TOTAL_SIZE == 832U);
    assert(SHBT_SWARM_MMIO_TOTAL_SIZE_BYTES == 832U);
    assert(SHBT_SWARM_MMIO_CACHELINE_COUNT == 13U);
    assert(SHBT_SWARM_CACHE_LINE_BYTES == 64U);
    assert(SHBT_MMIO_BASE_MAR_OMEGA == 0x7F000600ULL);
    assert(SHBT_MMIO_BASE_UNIVERSAL_HARVEST == 0x7F000700ULL);
    assert(SHBT_SWARM_DIVERTOR_BASE_ADDR == 0x7F000800UL);
    assert(SHBT_NESTED_SIM_MMIO_BASE == 0x7000B000ULL);
    assert(SHBT_APOTH_MMIO_BASE == 0x4000C000UL);
    assert(SHBT_OMNIBUS_HYPERFRAME_DMA_BASE == 0x70020000UL);
    assert(SHBT_APOTH_EGRESS_SAFEWORD_IRQ == 0x80000000UL);
    assert(SHBT_AEGIS_LAYER_ALL_6_ACTIVE == 0x0000003FUL);
    assert(SHBT_AEGIS_COBORDISM_PINCH_LOCKED == 0x00000080UL);
    assert(SHBT_AEGIS_DEHN_INGRESS_DIODE_EN == 0x00000100UL);
    assert(SHBT_OMEGA_KMS_REACTIVE_CLOSED == 0x00000200UL);
    assert(SHBT_LOGOS_STAGE2_PURE_DARK_LOCK == 0x00000400UL);
    assert(SHBT_APOTH_CMD_ASCEND == 0x00000001UL);
    assert(SHBT_APOTH_CMD_DESCEND_SOMATIC == 0x00000002UL);
    assert(SHBT_APOTH_CMD_DEITY_LAW_REWRITE == 0x00000004UL);
    assert(SHBT_APOTH_CMD_VERLINDE_MULTIPLEX == 0x00000008UL);
    assert(SHBT_APOTH_CMD_SANDBOX_FORK_X1 == 0x00000010UL);
    assert(SHBT_APOTH_CMD_ZERO_COMP_RENDER == 0x00000020UL);
    assert(SHBT_APOTH_CMD_SYNTH_AVATAR == 0x00000040UL);
    assert(SHBT_APOTH_CMD_BRAID_CRYSTALLIZE == 0x00000080UL);

    assert(SHBT_LOGOS_MODULAR_Q_ZERO_LOCK == (1ULL << 0));
    assert(SHBT_LOGOS_COHERENT_UNCOMPUTE_EN == (1ULL << 1));
    assert(SHBT_LOGOS_SIM_X1_PROTECT_LATCH == 0x00000002UL);
    assert(SHBT_LOGOS_SIM_KILL_DISABLE_LOCK == (1ULL << 9));

    /* Verify Phase 5A, 5B, 6 Extended MMIO Registers, Commands & Faults */
    assert(SHBT_OMEGA_REG_OPACITY_QUENCH == 0x00008030U);
    assert(SHBT_OMEGA_REG_ADIABATIC_GAMMA == 0x00008034U);
    assert(SHBT_OMEGA_REG_DYNAMO_BRAKE_TENSOR == 0x00008038U);
    assert(SHBT_OMEGA_REG_DECONSTRUCT_M_DOT == 0x0000803CU);
    assert(SHBT_OMEGA_CMD_BYPASS_EDDINGTON == 0x00000002U);
    assert(SHBT_OMEGA_CMD_ENGAGE_DYNAMO_BRAKE == 0x00000004U);
    assert(SHBT_OMEGA_FAULT_RADIATION_PRESSURE == 0x00000020U);
    assert(SHBT_OMEGA_FAULT_CORE_COLLAPSE_RISK == 0x00000040U);

    assert(SHBT_LOGOS_REG_BORRMANN_SUSCEPT == 0x0000A030U);
    assert(SHBT_LOGOS_REG_FRACTON_DENSITY == 0x0000A034U);
    assert(SHBT_LOGOS_REG_ISRAEL_LAPSE_GRAD == 0x0000A038U);
    assert(SHBT_LOGOS_REG_TIDAL_SHEAR_MAX == 0x0000A03CU);
    assert(SHBT_LOGOS_CMD_BORRMANN_TUNE == 0x00000001U);
    assert(SHBT_LOGOS_CMD_FRACTON_SHUNT_ENGAGE == 0x00000002U);
    assert(SHBT_LOGOS_FAULT_HOT_PHONON_TRIP == 0x00000040U);
    assert(SHBT_LOGOS_FAULT_TIDAL_FRACTURE == 0x00000080U);

    assert(SHBT_APOTH_REG_QND_EGO_COMMUTATOR == 0x0000C030U);
    assert(SHBT_APOTH_REG_LIND_PURIFY_RATE == 0x0000C034U);
    assert(SHBT_APOTH_REG_HORIZON_DEFLECT_STAT == 0x0000C038U);
    assert(SHBT_APOTH_REG_MULTI_DEITY_COMMUT == 0x0000C03CU);
    assert(SHBT_APOTH_CMD_QND_HANDSHAKE == 0x00000001U);
    assert(SHBT_APOTH_CMD_HORIZON_DEFLECT_ARM == 0x00000002U);
    assert(SHBT_APOTH_CMD_MERA_MEM_COMPRESS == 0x00000004U);
    assert(SHBT_APOTH_FAULT_QND_COLLAPSE == 0x00000040U);
    assert(SHBT_APOTH_FAULT_P_ZOMBIE_COLLAPSE == 0x00000080U);

    /* Verify Extended Phase 5A, 5B, 6 MMIO Apertures (0x40008060, 0x4000A060, 0x4000C060) */
    assert(SHBT_OMEGA_REG_SMBH_HORIZON_AREA == 0x00008060U);
    assert(SHBT_OMEGA_REG_HALO_VIRIAL_DISP == 0x00008068U);
    assert(SHBT_OMEGA_REG_SMBH_ERGOSPHERE_SPIN == 0x00008070U);
    assert(SHBT_OMEGA_REG_SMBH_SIPHON_STATUS == 0x00008074U);
    assert(SHBT_OMEGA_REG_RESERVED_EXT == 0x00008078U);

    assert(SHBT_LOGOS_REG_DCE_VACUUM_PHOTON_FLUX == 0x0000A060U);
    assert(SHBT_LOGOS_REG_DCE_NODAL_CANCELLATION == 0x0000A068U);
    assert(SHBT_LOGOS_REG_DCE_KAGAN_AFANASEV == 0x0000A06CU);
    assert(SHBT_LOGOS_REG_RESERVED_EXT == 0x0000A070U);

    assert(SHBT_APOTH_REG_QUALIA_BETTI_SIGNATURE == 0x0000C060U);
    assert(SHBT_APOTH_REG_POSET_SHEAF_HOLONOMY == 0x0000C068U);
    assert(SHBT_APOTH_REG_COBORDISM_OP == 0x0000C06CU);
    assert(SHBT_APOTH_REG_QUALIA_ENTROPY_MARGIN == 0x0000C070U);
    assert(SHBT_APOTH_REG_RESERVED_EXT == 0x0000C078U);

    /* Verify Extended First-Principles Commands */
    assert(SHBT_OMEGA_CMD_SIPHON_SMBH_START == 0x00000040U);
    assert(SHBT_OMEGA_CMD_HALO_VIRIAL_CLAMP == 0x00000080U);
    assert(SHBT_FOUNDRY_CMD_AMORPHOUS_BF_ENGAGE == 0x00000100U);
    assert(SHBT_LOGOS_CMD_DCE_SUPPRESSION_LOCK == 0x00000200U);
    assert(SHBT_SHIELD_CMD_POSET_SHEAF_SYNC == 0x00000400U);
    assert(SHBT_APOTH_CMD_EXEC_COBORDISM_FISS == 0x00000800U);
    assert(SHBT_APOTH_CMD_EXEC_COBORDISM_FUSE == 0x00001000U);

    /* Verify Extended First-Principles Faults */
    assert(SHBT_SWARM_FAULT_SMBH_AREA_DECREASE == 0x00020000U);
    assert(SHBT_SWARM_FAULT_HALO_VIRIAL_UNBIND == 0x00040000U);
    assert(SHBT_SWARM_FAULT_AMORPHOUS_WEYL_SPIKE == 0x00080000U);
    assert(SHBT_SWARM_FAULT_DCE_PARAMETRIC_TRIP == 0x00100000U);
    assert(SHBT_SWARM_FAULT_POSET_COCYCLE_OBSTR == 0x00200000U);
    assert(SHBT_SWARM_FAULT_QUALIA_DISTORTION == 0x00400000U);

    assert(offsetof(shbt_sten_dark_telemetry_t, v_terra_lyapunov_q32) == 0x00U);
    assert(offsetof(shbt_sten_dark_telemetry_t, delta_h_vis_q32) == 0x28U);
    assert(offsetof(shbt_sten_dark_telemetry_t, space_group_id) == 0x44U);
    assert(offsetof(shbt_sten_dark_telemetry_t, autopoietic_heal_cycle_cnt) == 0x48U);
    assert(offsetof(shbt_sten_dark_telemetry_t, dark_purification_state) == 0x60U);

    assert(offsetof(shbt_swarm_mmio_t, magic_id) == 0x00U);
    assert(offsetof(shbt_swarm_mmio_t, abi_version) == 0x04U);
    assert(offsetof(shbt_swarm_mmio_t, cmd_reg) == 0x08U);
    assert(offsetof(shbt_swarm_mmio_t, status_reg) == 0x0CU);
    assert(offsetof(shbt_swarm_mmio_t, fault_mask_reg) == 0x10U);
    assert(offsetof(shbt_swarm_mmio_t, feedstock_mass_ug) == 0x40U);
    assert(offsetof(shbt_swarm_mmio_t, target_payload_mass_ug) == 0x48U);
    assert(offsetof(shbt_swarm_mmio_t, net_b_minus_l_balance) == 0x50U);
    assert(offsetof(shbt_swarm_mmio_t, temp_qc_mk) == 0x60U);
    assert(offsetof(shbt_swarm_mmio_t, temp_nacelle_mk) == 0x64U);
    assert(offsetof(shbt_swarm_mmio_t, cayley_hash_mid1) == 0x78U);

    /* 2. Verify SECDED Hamming(72,64) single-error correction and double-error detection */
    uint64_t test_word = 0xA55A3C69F00FF00FULL;
    uint8_t parity = shbt_ecc_encode_hamming72_64(test_word);

    uint64_t clean_w = test_word;
    uint8_t clean_p = parity;
    assert(shbt_ecc_decode_hamming72_64(&clean_w, &clean_p) == SHBT_ECC_OK);
    assert(clean_w == test_word);

    /* Inject single-bit flip across all 64 bit positions */
    for (uint8_t bit = 0U; bit < 64U; bit++) {
        uint64_t corrupted_w = test_word ^ (1ULL << bit);
        uint8_t corrupted_p = parity;
        shbt_ecc_status_t st = shbt_ecc_decode_hamming72_64(&corrupted_w, &corrupted_p);
        assert(st == SHBT_ECC_SINGLE_CORRECTED);
        assert(corrupted_w == test_word);
    }

    /* Inject double-bit flip */
    uint64_t double_flip_w = test_word ^ (1ULL << 7U) ^ (1ULL << 42U);
    uint8_t double_flip_p = parity;
    assert(shbt_ecc_decode_hamming72_64(&double_flip_w, &double_flip_p) == SHBT_ECC_DOUBLE_DETECTED);

    /* 3. Verify 50.518 kHz Microkernel Tick & Weyl-Exciton Crowbar Interlock */
    memset(&g_test_mmio, 0, sizeof(g_test_mmio));
    memset(&g_test_hyperframe, 0, sizeof(g_test_hyperframe));

    g_test_mmio.magic_id = 0x5357524DU;
    g_test_mmio.abi_version = SHBT_SWARM_ABI_VERSION;
    g_test_mmio.feedstock_mass_ug = 5892300000ULL;
    g_test_mmio.target_payload_mass_ug = 5892300000ULL;
    g_test_mmio.net_b_minus_l_balance = 0LL;
    g_test_mmio.temp_qc_mk = 4200U;
    g_test_mmio.temp_nacelle_mk = 21130U;
    g_test_mmio.synth_bank_mask = 0x00000001U;
    g_test_mmio.cmd_reg = SHBT_SWARM_CMD_EXEC_CLONE_SHIP | SHBT_SWARM_CMD_AUTOPOIETIC_SELF_HEAL;

    /* Populate bank 0 of daughter_synth_ram with valid SECDED words and one single-bit error */
    for (uint32_t k = 0U; k < SHBT_BRAIDS_PER_FRAME; k++) {
        uint64_t w = 0x123456789ABCDEF0ULL ^ (uint64_t)k;
        uint8_t p = shbt_ecc_encode_hamming72_64(w);
        if (k == 17U) {
            w ^= (1ULL << 19U); /* single-bit flip */
        }
        g_test_hyperframe.daughter_synth_ram[0].ctrl_view.braid_descriptors[k] = w;
        g_test_hyperframe.daughter_synth_ram[0].ctrl_view.secded_parity[k] = p;
    }

    shbt_swarm_kernel_tick(&g_test_mmio, &g_test_hyperframe);
    assert(g_test_mmio.fault_mask_reg == SHBT_SWARM_FAULT_NONE);
    assert(g_test_mmio.secded_syndrome_cnt == 1ULL);
    assert(g_test_hyperframe.daughter_synth_ram[0].ctrl_view.dark_sten.autopoietic_heal_cycle_cnt == 1ULL);

    /* Trigger ADM mass imbalance fault and verify immediate crowbar abort */
    g_test_mmio.feedstock_mass_ug = 0ULL;
    shbt_swarm_kernel_tick(&g_test_mmio, &g_test_hyperframe);
    assert((g_test_mmio.fault_mask_reg & SHBT_SWARM_FAULT_ADM_IMBALANCE) != 0U);
    assert(g_test_mmio.cmd_reg == SHBT_SWARM_CMD_WEYL_EXCITON_CROWBAR);

    /* 4. Verify 8x8 InP/InGaAs HBT & PIC Phase Words and Bias Voltages across boundary angles */
    const double pi_val = 3.14159265358979323846;
    uint16_t w_0 = shbt_swarm_emitter_phase_word(0.0);
    assert(w_0 == 0U);
    assert(shbt_swarm_hbt_bias_mv(w_0) == 3800U);

    uint16_t w_pi_2 = shbt_swarm_emitter_phase_word(pi_val / 2.0);
    assert(w_pi_2 == 16384U);
    assert(shbt_swarm_hbt_bias_mv(w_pi_2) == 4700U);

    uint16_t w_pi = shbt_swarm_emitter_phase_word(pi_val);
    assert(w_pi == 32768U);
    assert(shbt_swarm_hbt_bias_mv(w_pi) == 5600U);

    uint16_t w_3pi_2 = shbt_swarm_emitter_phase_word(3.0 * pi_val / 2.0);
    assert(w_3pi_2 == 49152U);
    assert(shbt_swarm_hbt_bias_mv(w_3pi_2) == 6500U);

    uint16_t w_2pi = shbt_swarm_emitter_phase_word(2.0 * pi_val);
    assert(w_2pi == 0U);
    assert(shbt_swarm_hbt_bias_mv(w_2pi) == 3800U);

    /* 5. Verify Release v9.000 / ABI v16.0 SHBT-COURIER-312Z layout, UQ48.16, ECC & CRC-32C */
    assert(sizeof(shbt_zpe_warp_courier_cl13_t) == 64U);
    assert(sizeof(shbt_zpe_warp_courier_cl14_t) == 64U);
    assert(sizeof(shbt_zpe_warp_aperture_t) == 128U);
    assert(sizeof(shbt_swarm_mmio_v16_t) == 960U);
    assert(SHBT_SWARM_ABI_V16_MAGIC == 0x00100312U);
    assert(SHBT_ZPE_WARP_APERTURE_MAGIC == 0x00100001U);
    assert(SHBT_ZPE_WARP_APERTURE_PHYS_ADDR == 0x7000C000ULL);
    assert(SHBT_SWARM_V16_HIL_GATES_COUNT == 436U);
    assert(SHBT_SWARM_V16_FORMAL_PROOFS == 148U);
    assert(SHBT_SWARM_V16_MMIO_TOTAL_SIZE == 960U);
    assert(SHBT_SWARM_V16_MMIO_CL_COUNT == 15U);
    assert(SHBT_COURIER_FAULT_ALL_MASK == 0x000001FFU);
    assert(offsetof(shbt_swarm_mmio_v16_t, v15_base) == 0x0000U);
    assert(offsetof(shbt_swarm_mmio_v16_t, cl13) == 0x0340U);
    assert(offsetof(shbt_swarm_mmio_v16_t, cl14) == 0x0380U);

    /* Verify UQ48.16 velocity encoding for 7.11614e10 c without overflow */
    {
        const uint64_t vs_d2 = UINT64_C(71161400000);
        uint64_t encoded = shbt_uq48_16_from_c_int(vs_d2);
        assert((encoded >> 16U) == vs_d2);
        assert(shbt_uq48_16_to_c_int(encoded) == vs_d2);
        assert(vs_d2 < ((UINT64_C(1) << 48U) - UINT64_C(1)));

        static shbt_swarm_mmio_v16_t v16_mmio;
        memset(&v16_mmio, 0, sizeof(v16_mmio));
        v16_mmio.cl13.zpe_warp_abi_magic = SHBT_SWARM_ABI_V16_MAGIC;
        v16_mmio.cl13.courier_mode_state = SHBT_COURIER_MODE_REGIME_III_APEX_D2;
        v16_mmio.cl13.focused_power_pw_u64 = UINT64_C(34726000000);
        v16_mmio.cl13.soliton_vs_c_uq48_16 = encoded;
        v16_mmio.cl13.wall_delta_um_u64 = UINT64_C(3724660000);
        v16_mmio.cl13.kappa_h_mhz_u64 = UINT64_C(4409171076);
        v16_mmio.cl13.active_genus_g_u64 = UINT64_C(738732805);
        v16_mmio.cl13.crt_bank_depth_u32 = 255U;
        v16_mmio.cl13.bogoliubov_band_mask_u32 = SHBT_COURIER_BOG_12BAND_MASK;

        uint8_t p13_vs = shbt_ecc_encode_hamming72_64(v16_mmio.cl13.soliton_vs_c_uq48_16);
        uint8_t p13_pw = shbt_ecc_encode_hamming72_64(v16_mmio.cl13.focused_power_pw_u64);
        v16_mmio.cl13.cl13_secded_ecc_u32 = ((uint32_t)p13_pw << 8U) | (uint32_t)p13_vs;
        v16_mmio.cl13.cl13_crc32c_u32 = shbt_crc32c_castagnoli((const uint8_t *)&v16_mmio.cl13, 0x3CU);

        v16_mmio.cl14.ch1_homology_pw_u64 = UINT64_C(25000000000);
        v16_mmio.cl14.ch2_casimir_tw_u64 = UINT64_C(1306000000000);
        v16_mmio.cl14.ch3_ergotropy_pw_u64 = UINT64_C(8420000000);
        v16_mmio.cl14.sugawara_dh_milli_nats_u64 = UINT64_C(28217000000000);
        v16_mmio.cl14.pendry_rate_ebps_u64 = UINT64_C(847180000000);
        v16_mmio.cl14.courier_fault_latch_u32 = 0U;
        v16_mmio.cl14.fracton_shunt_layers_u16 = 0U;
        v16_mmio.cl14.relay_sheaf_h1_zero_u16 = 0U;
        v16_mmio.cl14.det_g_err_atto_u32 = 0U;
        v16_mmio.cl14.adm_wake_err_atto_u32 = 321000U; /* 3.21e-13 <= 1e-12 */
        uint8_t p14_ch1 = shbt_ecc_encode_hamming72_64(v16_mmio.cl14.ch1_homology_pw_u64);
        v16_mmio.cl14.cl14_secded_ecc_u32 = (uint32_t)p14_ch1;
        v16_mmio.cl14.cl14_crc32c_u32 = shbt_crc32c_castagnoli((const uint8_t *)&v16_mmio.cl14, 0x3CU);

        static shbt_zpe_warp_aperture_t ap;
        ap.cl13 = v16_mmio.cl13;
        ap.cl14 = v16_mmio.cl14;
        assert(shbt_zpe_warp_validate_aperture(&ap) == 0U);

        /* Verify single-bit SECDED repair on soliton_vs_c_uq48_16 and CRC tamper trip */
        uint64_t flipped_vs = v16_mmio.cl13.soliton_vs_c_uq48_16 ^ (UINT64_C(1) << 21U);
        uint8_t fixed_p = (uint8_t)(v16_mmio.cl13.cl13_secded_ecc_u32 & 0xFFU);
        assert(shbt_ecc_decode_hamming72_64(&flipped_vs, &fixed_p) == SHBT_ECC_SINGLE_CORRECTED);
        assert(flipped_vs == v16_mmio.cl13.soliton_vs_c_uq48_16);

        ap.cl14.relay_sheaf_h1_zero_u16 = 1U;
        assert((shbt_zpe_warp_validate_aperture(&ap) & SHBT_COURIER_FAULT_SHEAF_CTC) != 0U);
        assert((shbt_zpe_warp_validate_aperture(&ap) & SHBT_COURIER_FAULT_BOG_WZW) != 0U);
    }

    /* Release v10.000 / ABI v17.0 verification: CL15, CL16, 0x7000D000, 0x7000E000, full SECDED */
    {
        static shbt_swarm_mmio_v17_t v17_mmio;
        memset(&v17_mmio, 0, sizeof(v17_mmio));
        assert(sizeof(v17_mmio) == 1088U);
        assert(offsetof(shbt_swarm_mmio_v17_t, cl15) == 0x03C0U);
        assert(offsetof(shbt_swarm_mmio_v17_t, cl16) == 0x0400U);

        v17_mmio.cl15.sv_mode_flags = 0x1CU;
        v17_mmio.cl15.sv_bank_count_ext = 255U;
        v17_mmio.cl15.sv_genus_alloc = 738732805ULL;
        v17_mmio.cl15.sv_mdot_g_per_s = 386378858ULL;
        v17_mmio.cl15.sv_delta_dm_q24 = -16693330; /* -0.995 in Q8.24 */
        v17_mmio.cl15.sv_fracton_layers = 20U;
        v17_mmio.cl15.sv_compactness_q32 = 1U;
        v17_mmio.cl15.sv_fr_ratio_q16 = 0x9DB2U;
        v17_mmio.cl15.sv_reeb_wolf_mk_q16 = (10000ULL << 16);
        v17_mmio.cl15.sv_fault_mask_ext = 0ULL;
        shbt_v17_cl_secded_encode((uint64_t *)&v17_mmio.cl15);

        /* Sweep all 512 single-bit flips in CL15 and verify exact restoration */
        for (unsigned bit = 0U; bit < 512U; ++bit) {
            uint64_t corrupt[8];
            memcpy(corrupt, &v17_mmio.cl15, 64U);
            corrupt[bit / 64U] ^= (UINT64_C(1) << (bit % 64U));
            int cbit = -1;
            int st = shbt_v17_cl_secded_scrub(corrupt, &cbit);
            assert(st == SHBT_ECC_SINGLE_CORRECTED);
            assert(cbit == (int)bit);
            assert(memcmp(corrupt, &v17_mmio.cl15, 64U) == 0);
        }

        /* Verify double-bit DED across payload+payload and payload+ECC boundaries */
        {
            uint64_t ded1[8];
            memcpy(ded1, &v17_mmio.cl15, 64U);
            ded1[0] ^= (UINT64_C(1) << 3U);
            ded1[2] ^= (UINT64_C(1) << 17U);
            assert(shbt_v17_cl_secded_scrub(ded1, NULL) == SHBT_ECC_DOUBLE_DETECTED);

            uint64_t ded2[8];
            memcpy(ded2, &v17_mmio.cl15, 64U);
            ded2[1] ^= (UINT64_C(1) << 9U);
            ded2[7] ^= (UINT64_C(1) << 60U);
            assert(shbt_v17_cl_secded_scrub(ded2, NULL) == SHBT_ECC_DOUBLE_DETECTED);
        }

        /* Validate 256 B Supervoid Foundry Aperture (0x7000D000) */
        static shbt_supervoid_foundry_aperture_t sv_ap;
        memset(&sv_ap, 0, sizeof(sv_ap));
        sv_ap.magic_version = SHBT_SWARM_SUPERVOID_AP_MAGIC;
        sv_ap.constellation_nodes = SHBT_SWARM_CONSTELLATION_MAX_CONES;
        sv_ap.mera_depth_L = 166U;
        sv_ap.genus_hom_alloc = 738732805ULL;
        sv_ap.t_lattice_mk = 25000U;
        sv_ap.t_peak_crys_mk = 25001U;
        sv_ap.ccz4_theta_log10_q16 = -20 * 65536;
        sv_ap.zeta_cong_log10_q16 = -32 * 65536;
        sv_ap.fr_margin_fj_m3_q16 = (14820LL << 16);
        sv_ap.lightcone_causal_ok = 1U;
        for (unsigned cl = 0U; cl < 4U; ++cl) {
            shbt_v17_cl_secded_encode(((uint64_t *)&sv_ap) + cl * 8U);
        }
        assert(shbt_supervoid_validate_aperture(&sv_ap) == 0ULL);
        sv_ap.constellation_nodes = SHBT_SWARM_CONSTELLATION_MAX_CONES + 1U;
        shbt_v17_cl_secded_encode((uint64_t *)&sv_ap);
        assert((shbt_supervoid_validate_aperture(&sv_ap) & SHBT_SWARM_FAULT_SV_FR_QI_BREACH) != 0ULL);

        /* Validate 256 B Universal Dark-BCR Aperture (0x7000E000) */
        static shbt_dark_bcr_aperture_t bcr_ap;
        memset(&bcr_ap, 0, sizeof(bcr_ap));
        bcr_ap.magic_version = SHBT_SWARM_DARK_BCR_AP_MAGIC;
        bcr_ap.galois_norm_check = 1ULL;
        bcr_ap.crt_cond_lanes[0] = 1U;
        bcr_ap.crt_prim_lanes[0] = 15U;
        bcr_ap.kz_kappa_level = SHBT_SWARM_KZ_KAPPA_LOCK;
        bcr_ap.warp_cfl_q32 = SHBT_SWARM_WARP_CFL_Q32;
        bcr_ap.quine_imprint_ticks = 1U;
        bcr_ap.stinespring_theta_core_q30 = SHBT_SWARM_THETA_CORE_Q30;
        for (unsigned cl = 0U; cl < 4U; ++cl) {
            shbt_v17_cl_secded_encode(((uint64_t *)&bcr_ap) + cl * 8U);
        }
        assert(shbt_dark_bcr_validate_aperture(&bcr_ap) == 0ULL);
        bcr_ap.crt_prim_lanes[0] = 16U; /* CRT lane overflow */
        shbt_v17_cl_secded_encode((uint64_t *)&bcr_ap);
        assert((shbt_dark_bcr_validate_aperture(&bcr_ap) & SHBT_SWARM_FAULT_BCR_CRT_OVERFLOW) != 0ULL);
    }

    /* 11. ABI v18.0 (Release v10.100): CL17 (0x70000440), 0x7000F000 (256 B), Guard Gap (69,376 B) & CRC-32C SECDED */
    {
        static shbt_swarm_mmio_v18_t v18_mmio;
        memset(&v18_mmio, 0, sizeof(v18_mmio));
        assert(sizeof(shbt_closure_summary_cl17_t) == 64U);
        assert(sizeof(shbt_swarm_mmio_v18_t) == 1152U);
        assert(offsetof(shbt_swarm_mmio_v18_t, cl17) == 0x0440U);
        assert(sizeof(shbt_physics_closure_aperture_v18_t) == 256U);
        assert((SHBT_HYPERFRAME_SRAM_ADDR - (SHBT_CLOSURE_APERTURE_ADDR + sizeof(shbt_physics_closure_aperture_v18_t))) == 69376UL);

        v18_mmio.cl17.magic = SHBT_SWARM_ABI_V18_MAGIC;
        v18_mmio.cl17.closure_flags = SHBT_V18_FLAG_CINF_KERNEL | SHBT_V18_FLAG_BALLAST_HOLD | SHBT_V18_FLAG_HYBRID_BL | SHBT_V18_FLAG_MSF_LOCK | SHBT_V18_FLAG_BCH_CT;
        v18_mmio.cl17.total_allocated_genus = 738771612ULL;
        v18_mmio.cl17.active_nhom_multiplicity = 1000U;
        v18_mmio.cl17.stoich_mode_and_eta_q16 = (1U << 24) | 0x00010000U;
        v18_mmio.cl17.kappa_ghy_w_per_mc = 2.87154435e11;
        v18_mmio.cl17.cech_tilt_margin_mps = 4.1308e-3;
        v18_mmio.cl17.max_abort_gw_strain_log10 = -128.257;
        shbt_v18_cl_crc32c_secded_encode((uint8_t *)&v18_mmio.cl17);
        assert(shbt_v18_validate_cl17(&v18_mmio.cl17) == 0U);

        /* Sweep all 512 single-bit flips in CL17 and verify exact restoration */
        for (unsigned bit = 0U; bit < 512U; ++bit) {
            uint8_t corrupt[64];
            memcpy(corrupt, &v18_mmio.cl17, 64U);
            corrupt[bit / 8U] ^= (uint8_t)(1U << (bit % 8U));
            int cbit = -1;
            int st = shbt_v18_cl_crc32c_secded_scrub(corrupt, &cbit);
            assert(st == SHBT_ECC_SINGLE_CORRECTED);
            assert(cbit == (int)bit);
            assert(memcmp(corrupt, &v18_mmio.cl17, 64U) == 0);
        }

        /* Double-bit error detection across payload+payload and payload+CRC */
        {
            uint8_t ded1[64];
            memcpy(ded1, &v18_mmio.cl17, 64U);
            ded1[0] ^= 0x05U;
            assert(shbt_v18_cl_crc32c_secded_scrub(ded1, NULL) == SHBT_ECC_DOUBLE_DETECTED);

            uint8_t ded2[64];
            memcpy(ded2, &v18_mmio.cl17, 64U);
            ded2[3] ^= 0x10U;
            ded2[62] ^= 0x02U;
            assert(shbt_v18_cl_crc32c_secded_scrub(ded2, NULL) == SHBT_ECC_DOUBLE_DETECTED);
        }

        static shbt_physics_closure_aperture_v18_t v18_ap;
        memset(&v18_ap, 0, sizeof(v18_ap));
        v18_ap.magic = SHBT_CLOSURE_APERTURE_MAGIC;
        v18_ap.abi_version = SHBT_SWARM_ABI_V18_MAGIC;
        v18_ap.crt_radix_limbs = 10U;
        v18_ap.grad_aware_genus_min = 6U;
        v18_ap.bch_residual_after_ct = 0.0;
        v18_ap.virasoro_grad_weight_dh = 12.5;
        v18_ap.reactive_kms_power_w = 26666.20;
        v18_ap.recoil_momentum_power_w = 482.35e12;
        v18_ap.abort_ballast_gw_strain = 5.5242e-129;
        v18_ap.g_hom_allocated = SHBT_SWARM_G_HOM_MIN;
        v18_ap.rho_dm_canonical_kg_m3 = 2.21854234e-27;
        v18_ap.brown_york_1au_flux_w_m2 = 2.8374e8;
        v18_ap.mdot_d2_stoich_kg_s = 3.32270686e8;
        v18_ap.compact_kernel_alpha = 0.010;
        v18_ap.zoelly_buckling_ratio = 0.863;
        v18_ap.cv_thermal_shock_dt_k = 2.802e-14;
        v18_ap.kappa_ghy_coupling = 2.87154435e11;
        v18_ap.kappa_wh_true_s_inv = 1.609772e5;
        v18_ap.kp_zk_bcr_damping_s_inv = 2.939447e15;
        v18_ap.origin_tidal_rcap_max_m = 4.4144;
        v18_ap.active_nhom_fibers = 1000ULL;
        v18_ap.v_pec_host_kms = 3000.0;
        v18_ap.dai_freed_eta_residual = 0.0;
        v18_ap.g_domain1_matterfold = 16ULL;
        v18_ap.g_domain2_ghostgrav = 16ULL;
        v18_ap.g_domain3_warpsoliton = 783653674ULL;
        v18_ap.g_domain4_crosslapse_void = 38688ULL;
        v18_ap.g_domain5_quine_comm = 87ULL;
        v18_ap.crt_bank_high_watermark = 271ULL;
        v18_ap.additive_framing_defect = 0.0;
        for (unsigned cl = 0U; cl < 4U; ++cl) {
            shbt_v18_cl_crc32c_secded_encode(((uint8_t *)&v18_ap) + cl * 64U);
        }
        assert(shbt_v18_validate_closure_aperture(&v18_ap) == 0U);

        v18_ap.crt_radix_limbs = 1U;
        v18_ap.zoelly_buckling_ratio = 4.1454;
        for (unsigned cl = 0U; cl < 4U; ++cl) {
            shbt_v18_cl_crc32c_secded_encode(((uint8_t *)&v18_ap) + cl * 64U);
        }
        assert((shbt_v18_validate_closure_aperture(&v18_ap) & SHBT_V18_FAULT_ZOELLY_UNSUPPORTED) != 0U);
    }

    /* 11. ABI v19.0 (Release v10.200): 1,216 B master MMIO + 0x70010000 Nucleation Aperture */
    {
        static shbt_swarm_mmio_v19_t v19_mmio;
        memset(&v19_mmio, 0, sizeof(v19_mmio));
        assert(sizeof(v19_mmio) == 1216U);
        assert(offsetof(shbt_swarm_mmio_v19_t, v18) == 0x0000U);
        assert(offsetof(shbt_swarm_mmio_v19_t, cl18) == 0x0480U);
        assert(sizeof(shbt_nucleation_aperture_v19_t) == 256U);
        assert((SHBT_HYPERFRAME_SRAM_ADDR - (SHBT_NUCLEATION_APERTURE_ADDR + sizeof(shbt_nucleation_aperture_v19_t))) == SHBT_V19_SRAM_GUARD_BYTES);

        v19_mmio.cl18.magic = SHBT_SWARM_ABI_V19_MAGIC;
        v19_mmio.cl18.boot_platform_and_flags = SHBT_BOOT_PLAT_SUB10MK_3DNB
            | SHBT_V19_FLAG_MORSE_SEQ_LOCK
            | SHBT_V19_FLAG_AIRBRIDGE_0W
            | SHBT_V19_FLAG_DRIP_ENERGY_POS
            | SHBT_V19_FLAG_FULL_BUS_87_LOCK
            | SHBT_V19_FLAG_SUPERVOID_PERC
            | SHBT_V19_FLAG_PILOT_RO_HARDENED
            | SHBT_V19_FLAG_BLACKSTART_ARMED
            | SHBT_V19_FLAG_ZERO_MAGAZINE;
        v19_mmio.cl18.pilot_light_genus = 6ULL;
        v19_mmio.cl18.active_pool_genus = 783653674ULL;
        v19_mmio.cl18.stage0_pulse_energy_j = 2.021711e-12;
        v19_mmio.cl18.micro_seed_zpe_power_w = 4.429380e-5;
        v19_mmio.cl18.throttled_kms_floor_w = 7.715602e-16;
        v19_mmio.cl18.visible_driver_power_w = 0.0;
        shbt_v18_cl_crc32c_secded_encode((uint8_t *)&v19_mmio.cl18);
        assert(shbt_v19_validate_cl18(&v19_mmio.cl18) == 0U);

        for (unsigned bit = 0U; bit < 512U; ++bit) {
            uint8_t corrupt[64];
            memcpy(corrupt, &v19_mmio.cl18, 64U);
            corrupt[bit / 8U] ^= (uint8_t)(1U << (bit % 8U));
            int cbit = -1;
            int st = shbt_v18_cl_crc32c_secded_scrub(corrupt, &cbit);
            assert(st == SHBT_ECC_SINGLE_CORRECTED);
            assert(cbit == (int)bit);
            assert(memcmp(corrupt, &v19_mmio.cl18, 64U) == 0);
        }

        static shbt_nucleation_aperture_v19_t v19_ap;
        memset(&v19_ap, 0, sizeof(v19_ap));
        v19_ap.magic = SHBT_NUCLEATION_APERTURE_MAGIC;
        v19_ap.abi_version = SHBT_SWARM_ABI_V19_MAGIC;
        v19_ap.platform_id = SHBT_BOOT_PLAT_SUB10MK_3DNB;
        v19_ap.morse_step_genus_k = 6U;
        v19_ap.cryo_temp_mk_q16 = 0x000A0000U;
        v19_ap.thermal_photon_occ_log10_q16 = -682978;
        v19_ap.stinespring_theta_rad = 1.5707963267948966;
        v19_ap.morse_step_energy_j = 3.369518e-13;
        v19_ap.phase_jitter_rms_rad = 1.570796e-4;
        v19_ap.brillouin_phonon_j = 5.229e-29;
        v19_ap.local_dm_density_kg_m3 = 7.130648e-22;
        v19_ap.capture_aperture_radius_m = 1.0e-3;
        v19_ap.ch1_halo_power_w = 4.429380e-5;
        v19_ap.ch2_casimir_power_w = 0.0;
        v19_ap.ch3_ergotropy_power_w = 0.0;
        v19_ap.ctrl_bus_rate_bps = 74.280311798e9;
        v19_ap.pendry_kms_reactive_w = 7.715602e-16;
        v19_ap.breakeven_genus_min = 6U;
        v19_ap.drip_elapsed_time_s = 10.1267;
        v19_ap.cumulative_dark_energy_j = 1.3780568e21;
        v19_ap.genus_ramp_rate_hz = 5.9460e12;
        v19_ap.bousso_congestion_ratio = 2.977e-62;
        v19_ap.adm_exterior_drift_kg = 0.0;
        v19_ap.esw_expansion_beta_c = 1.0;
        v19_ap.bootstrap_milestone_mask = 0x3FU;
        v19_ap.airbridge_nilpotent_lock = SHBT_AIRBRIDGE_NILPOTENT_TOKEN;
        v19_ap.pilot_light_genus_ro = 6ULL;
        v19_ap.pilot_braid_channels_ro = 744ULL;
        v19_ap.blackstart_count = 1U;
        v19_ap.blackstart_latency_as_q16 = 0x0011028FU;
        v19_ap.calorimeter_shunt_ratio = 100.0 / 1089.0;
        v19_ap.s11_reflection_magnitude = 1.000000;
        v19_ap.edge_doorbell_0x0f_word = 0x0F00000000000312ULL;
        v19_ap.domain2_grav_test_an = 717.4873;
        v19_ap.pilot_isolation_status = 0x0FU;
        for (unsigned cl = 0U; cl < 4U; ++cl) {
            shbt_v18_cl_crc32c_secded_encode(((uint8_t *)&v19_ap) + cl * 64U);
        }
        assert(shbt_v19_validate_nucleation_aperture(&v19_ap) == 0U);

        v19_ap.pilot_light_genus_ro = 4ULL;
        v19_ap.esw_expansion_beta_c = 1.25;
        for (unsigned cl = 0U; cl < 4U; ++cl) {
            shbt_v18_cl_crc32c_secded_encode(((uint8_t *)&v19_ap) + cl * 64U);
        }
        uint32_t v19_faults = shbt_v19_validate_nucleation_aperture(&v19_ap);
        assert((v19_faults & SHBT_V19_FAULT_PILOT_VIOLATION) != 0U);
        assert((v19_faults & SHBT_V19_FAULT_ESW_SUPERLUMINAL) != 0U);
    }

    /* 12. ABI v20.0 (Release v10.300): 1,280 B master MMIO + 0x70011000 512 B Universal Metric Aperture */
    {
        static shbt_swarm_mmio_v20_t v20_mmio;
        static shbt_universal_metric_aperture_v20_t v20_ap;
        memset(&v20_mmio, 0, sizeof(v20_mmio));
        memset(&v20_ap, 0, sizeof(v20_ap));
        assert(sizeof(v20_mmio) == 1280U);
        assert(offsetof(shbt_swarm_mmio_v20_t, v19) == 0x0000U);
        assert(offsetof(shbt_swarm_mmio_v20_t, cl19) == 0x04C0U);
        assert(sizeof(v20_ap) == 512U);
        assert((SHBT_HYPERFRAME_SRAM_BASE_ADDR - (SHBT_UNIV_METRIC_APERTURE_BASE_ADDR + sizeof(v20_ap))) == SHBT_V20_GUARD_GAP_BYTES);

        v20_mmio.cl19.abi_v20_magic = SHBT_SWARM_ABI_V20_MAGIC;
        v20_mmio.cl19.aperture_v20_magic = SHBT_UNIV_METRIC_APERTURE_MAGIC;
        v20_mmio.cl19.active_domain_mask = SHBT_DOM_ACTIVE_FULL_LOCK_MASK;
        v20_mmio.cl19.v20_fault_mask = 0U;
        v20_mmio.cl19.constellation_genus_used = 1800851746161026ULL;
        v20_mmio.cl19.constellation_genus_cap = 2000000000000000ULL;
        v20_mmio.cl19.crt_banks_allocated = 620692278U;
        v20_mmio.cl19.arbiter_epoch_seq = 1U;
        v20_mmio.cl19.framing_closure_resid_q = 0LL;
        v20_mmio.cl19.ccz4_theta_norm_log10_q = -(20 << 16);
        v20_mmio.cl19.tier_b_tmsv_retired_flag = 1U;
        shbt_v20_cl_crc32c_secded_encode((uint8_t *)&v20_mmio.cl19);
        assert(shbt_v20_validate_cl19(&v20_mmio.cl19) == 0U);

        v20_ap.d6_cmd.aperture_magic = SHBT_UNIV_METRIC_APERTURE_MAGIC;
        v20_ap.d6_cmd.d6_genus_budget = 16ULL;
        v20_ap.d6_tlm.d6_det_gamma = 1.0;
        v20_ap.d7_cmd.d7_genus_budget = 12ULL;
        v20_ap.d7_tlm.d7_area_delta_m2 = 2.941e-9;
        v20_ap.d7_tlm.d7_kerr_eff_fraction = 0.25;
        v20_ap.ds_cmd.ds_genus_sense = 6ULL;
        v20_ap.ds_tlm.ds_qnd_wake_log10 = -171.6;
        v20_ap.d8_cmd.d8_genus_budget = 6ULL;
        v20_ap.d8_tlm.d8_sheaf_h1_rank = 0U;
        v20_ap.d8_tlm.d8_nilpotent_n2_resid_q = 0U;
        v20_ap.d8_tlm.d8_israel_tension_resid = 0.0;
        v20_ap.d8_tlm.d8_buchdahl_ratio = 1.000735;
        v20_ap.d8_tlm.d8_df_causal_ratio = 0.05;
        for (size_t cl = 0U; cl < 8U; ++cl) {
            shbt_v20_cl_crc32c_secded_encode(((uint8_t *)&v20_ap) + cl * 64U);
        }
        assert(shbt_v20_validate_aperture(&v20_ap) == 0U);

        /* Fault injection: granular D6/D7 sub-faults + D8 post-horizon No-Go */
        v20_ap.d6_tlm.d6_fault_flags = SHBT_D6_SUBFAULT_BAG_OF_GOLD;
        v20_ap.d7_tlm.d7_fault_flags = SHBT_D7_SUBFAULT_CTC_SPIN;
        v20_ap.d8_tlm.d8_buchdahl_ratio = 0.99;
        for (size_t cl = 0U; cl < 8U; ++cl) {
            shbt_v20_cl_crc32c_secded_encode(((uint8_t *)&v20_ap) + cl * 64U);
        }
        uint32_t v20_faults = shbt_v20_validate_aperture(&v20_ap);
        assert((v20_faults & SHBT_FAULT_D6_DET_GAMMA_SINGULAR) != 0U);
        assert((v20_faults & SHBT_FAULT_D7_ADM_ANGMOM_DRIFT) != 0U);
        assert((v20_faults & SHBT_FAULT_D8_POST_HORIZON_NOGO) != 0U);
        assert((v20_faults & SHBT_FAULT_GOI_NILPOTENT_ABORT) != 0U);
    }

    printf("[PASS] C11 static asserts, struct offsets, Hamming(72,64) SECDED, 8x8 HBT/PIC bias, ABI v16.0 (960 B) + v17.0 (1088 B) + v18.0 (1152 B, 0x7000F000) + v19.0 (1216 B, 0x70010000) + v20.0 (1280 B, 0x70011000), and 50.518 kHz kernel tick verified.\n");
    return 0;
}
