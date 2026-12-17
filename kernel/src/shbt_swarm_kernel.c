/*
 * kernel/src/shbt_swarm_kernel.c
 * Freestanding C11 50.518 kHz (tau_0 = 19.795 us) Microkernel Tick Handler
 * Enforces ADM Mass Balance, B-L Conservation, Thermal Clamping, SECDED Scrubbing,
 * and the 1.701 ps Weyl-Exciton / PCSS Hardware Crowbar Interlock.
 */

#include "../include/shbt_ecc.h"

void shbt_swarm_kernel_tick(shbt_swarm_mmio_t *mmio, shbt_unified_stinespring_hyperframe_t *hyperframe) {
    if (mmio == NULL) {
        return;
    }

    uint32_t faults = mmio->fault_mask_reg;

    /* 1. Verify ADM Mass Balance during active clone or synthesis commands */
    uint32_t cmd = mmio->cmd_reg;
    uint32_t synth_cmds = SHBT_SWARM_CMD_EXEC_CLONE_SHIP
                        | SHBT_SWARM_CMD_EXEC_CLONE_BIO
                        | SHBT_SWARM_CMD_EXEC_UNIV_SYNTH
                        | SHBT_SWARM_CMD_DIRECT_BOUNDARY_SYNTH;
    if ((cmd & synth_cmds) != 0U) {
        if (mmio->feedstock_mass_ug != mmio->target_payload_mass_ug || mmio->feedstock_mass_ug == 0ULL) {
            faults |= SHBT_SWARM_FAULT_ADM_IMBALANCE;
        }
        if (mmio->net_b_minus_l_balance != 0LL) {
            faults |= SHBT_SWARM_FAULT_BL_ANOMALY;
        }
    }

    /* 2. Verify Cryogenic & Superhydride Thermal Clamping (T_QC <= 4.2 K, T_MAR <= 192.50 K) */
    if (mmio->temp_qc_mk > 4200U || mmio->temp_nacelle_mk > SHBT_MAR312X_TCRIT_SUPERHYDRIDE_MK) {
        faults |= SHBT_SWARM_FAULT_THERMAL_CLAMP;
    }

    /* 3. Scrub active synthesis banks with SECDED Hamming(72,64) if hyperframe is mapped */
    if (hyperframe != NULL && mmio->synth_bank_mask != 0U) {
        for (uint32_t b = 0U; b < 32U; b++) {
            if (((mmio->synth_bank_mask >> b) & 1U) != 0U) {
                shbt_unified_stinespring_frame_t *frame = &hyperframe->daughter_synth_ram[b];
                for (uint32_t k = 0U; k < SHBT_BRAIDS_PER_FRAME; k++) {
                    uint64_t word = frame->ctrl_view.braid_descriptors[k];
                    uint8_t par = frame->ctrl_view.secded_parity[k];
                    shbt_ecc_status_t st = shbt_ecc_decode_hamming72_64(&word, &par);
                    if (st == SHBT_ECC_SINGLE_CORRECTED) {
                        frame->ctrl_view.braid_descriptors[k] = word;
                        frame->ctrl_view.secded_parity[k] = par;
                        mmio->secded_syndrome_cnt++;
                    } else if (st == SHBT_ECC_DOUBLE_DETECTED) {
                        faults |= SHBT_SWARM_FAULT_SECDED_UNCORR;
                    }
                }
                if ((cmd & SHBT_SWARM_CMD_AUTOPOIETIC_SELF_HEAL) != 0U) {
                    frame->ctrl_view.dark_sten.autopoietic_heal_cycle_cnt++;
                }
            }
        }
    }

    mmio->fault_mask_reg = faults;

    /* 4. Hardware Fault Interlock: Trigger 1.701 ps Weyl-Exciton / PCSS Crowbar if any fault is active */
    if (mmio->fault_mask_reg != 0U) {
        mmio->cmd_reg = SHBT_SWARM_CMD_WEYL_EXCITON_CROWBAR;
    }
}

#include "../include/shbt_mmio_apotheosis.h"

/* Compile-Time Static Asserts for Extended MMIO Registers, Commands & Faults */
_Static_assert(SHBT_OMEGA_REG_OPACITY_QUENCH == 0x00008030U, "SHBT_OMEGA_REG_OPACITY_QUENCH");
_Static_assert(SHBT_OMEGA_REG_ADIABATIC_GAMMA == 0x00008034U, "SHBT_OMEGA_REG_ADIABATIC_GAMMA");
_Static_assert(SHBT_OMEGA_REG_DYNAMO_BRAKE_TENSOR == 0x00008038U, "SHBT_OMEGA_REG_DYNAMO_BRAKE_TENSOR");
_Static_assert(SHBT_OMEGA_REG_DECONSTRUCT_M_DOT == 0x0000803CU, "SHBT_OMEGA_REG_DECONSTRUCT_M_DOT");

_Static_assert(SHBT_OMEGA_CMD_BYPASS_EDDINGTON == 0x00000002U, "SHBT_OMEGA_CMD_BYPASS_EDDINGTON");
_Static_assert(SHBT_OMEGA_CMD_ENGAGE_DYNAMO_BRAKE == 0x00000004U, "SHBT_OMEGA_CMD_ENGAGE_DYNAMO_BRAKE");
_Static_assert(SHBT_OMEGA_FAULT_RADIATION_PRESSURE == 0x00000020U, "SHBT_OMEGA_FAULT_RADIATION_PRESSURE");
_Static_assert(SHBT_OMEGA_FAULT_CORE_COLLAPSE_RISK == 0x00000040U, "SHBT_OMEGA_FAULT_CORE_COLLAPSE_RISK");

_Static_assert(SHBT_LOGOS_REG_BORRMANN_SUSCEPT == 0x0000A030U, "SHBT_LOGOS_REG_BORRMANN_SUSCEPT");
_Static_assert(SHBT_LOGOS_REG_FRACTON_DENSITY == 0x0000A034U, "SHBT_LOGOS_REG_FRACTON_DENSITY");
_Static_assert(SHBT_LOGOS_REG_ISRAEL_LAPSE_GRAD == 0x0000A038U, "SHBT_LOGOS_REG_ISRAEL_LAPSE_GRAD");
_Static_assert(SHBT_LOGOS_REG_TIDAL_SHEAR_MAX == 0x0000A03CU, "SHBT_LOGOS_REG_TIDAL_SHEAR_MAX");

_Static_assert(SHBT_LOGOS_CMD_BORRMANN_TUNE == 0x00000001U, "SHBT_LOGOS_CMD_BORRMANN_TUNE");
_Static_assert(SHBT_LOGOS_CMD_FRACTON_SHUNT_ENGAGE == 0x00000002U, "SHBT_LOGOS_CMD_FRACTON_SHUNT_ENGAGE");
_Static_assert(SHBT_LOGOS_FAULT_HOT_PHONON_TRIP == 0x00000040U, "SHBT_LOGOS_FAULT_HOT_PHONON_TRIP");
_Static_assert(SHBT_LOGOS_FAULT_TIDAL_FRACTURE == 0x00000080U, "SHBT_LOGOS_FAULT_TIDAL_FRACTURE");

_Static_assert(SHBT_APOTH_REG_QND_EGO_COMMUTATOR == 0x0000C030U, "SHBT_APOTH_REG_QND_EGO_COMMUTATOR");
_Static_assert(SHBT_APOTH_REG_LIND_PURIFY_RATE == 0x0000C034U, "SHBT_APOTH_REG_LIND_PURIFY_RATE");
_Static_assert(SHBT_APOTH_REG_HORIZON_DEFLECT_STAT == 0x0000C038U, "SHBT_APOTH_REG_HORIZON_DEFLECT_STAT");
_Static_assert(SHBT_APOTH_REG_MULTI_DEITY_COMMUT == 0x0000C03CU, "SHBT_APOTH_REG_MULTI_DEITY_COMMUT");

_Static_assert(SHBT_APOTH_CMD_QND_HANDSHAKE == 0x00000001U, "SHBT_APOTH_CMD_QND_HANDSHAKE");
_Static_assert(SHBT_APOTH_CMD_HORIZON_DEFLECT_ARM == 0x00000002U, "SHBT_APOTH_CMD_HORIZON_DEFLECT_ARM");
_Static_assert(SHBT_APOTH_CMD_MERA_MEM_COMPRESS == 0x00000004U, "SHBT_APOTH_CMD_MERA_MEM_COMPRESS");
_Static_assert(SHBT_APOTH_FAULT_QND_COLLAPSE == 0x00000040U, "SHBT_APOTH_FAULT_QND_COLLAPSE");
_Static_assert(SHBT_APOTH_FAULT_P_ZOMBIE_COLLAPSE == 0x00000080U, "SHBT_APOTH_FAULT_P_ZOMBIE_COLLAPSE");

#include "../include/shbt_zpe_warp_abi.h"

uint32_t shbt_zpe_warp_validate_aperture(const shbt_zpe_warp_aperture_t *ap) {
    if (ap == NULL) {
        return SHBT_COURIER_FAULT_KMS_FR;
    }

    uint32_t faults = ap->cl14.courier_fault_latch_u32;
    if (ap->cl13.zpe_warp_abi_magic != SHBT_SWARM_ABI_V16_MAGIC
        && ap->cl13.zpe_warp_abi_magic != SHBT_ZPE_WARP_APERTURE_MAGIC) {
        faults |= SHBT_COURIER_FAULT_KMS_FR;
    }

    uint32_t crc13 = shbt_crc32c_castagnoli((const uint8_t *)&ap->cl13, 0x3CU);
    uint32_t crc14 = shbt_crc32c_castagnoli((const uint8_t *)&ap->cl14, 0x3CU);
    if (crc13 != ap->cl13.cl13_crc32c_u32 || crc14 != ap->cl14.cl14_crc32c_u32) {
        faults |= SHBT_COURIER_FAULT_BOG_WZW;
    }

    if (ap->cl13.bogoliubov_band_mask_u32 != SHBT_COURIER_BOG_12BAND_MASK) {
        faults |= SHBT_COURIER_FAULT_BOG_WZW;
    }

    if (ap->cl13.crt_bank_depth_u32 == 0U || ap->cl13.crt_bank_depth_u32 > SHBT_COURIER_MAX_CRT_BANKS) {
        faults |= SHBT_COURIER_FAULT_FRAMING_GENUS;
    }

    if (ap->cl14.relay_sheaf_h1_zero_u16 != 0U) {
        faults |= SHBT_COURIER_FAULT_SHEAF_CTC;
    }

    if (ap->cl14.det_g_err_atto_u32 > SHBT_COURIER_DET_G_ERR_ATTO_MAX) {
        faults |= SHBT_COURIER_FAULT_CFL_CCZ4;
    }

    if (ap->cl14.adm_wake_err_atto_u32 > SHBT_COURIER_ADM_WAKE_ATTO_MAX) {
        faults |= SHBT_COURIER_FAULT_CFL_CCZ4;
    }

    return faults;
}

/* =========================================================================
 * ABI v17.0 (Release v10.000): Cache-Line Hamming(72,64) SECDED + Aperture Validators
 * ========================================================================= */
#include "../include/shbt_swarm_abi_v17.h"

void shbt_v17_cl_secded_encode(uint64_t words[8]) {
    uint64_t packed = 0ULL;
    uint8_t xor_check = 0U;
    for (unsigned i = 0U; i < 7U; ++i) {
        uint8_t p = shbt_ecc_encode_hamming72_64(words[i]);
        xor_check ^= p;
        packed |= ((uint64_t)p) << (8U * i);
    }
    packed |= ((uint64_t)xor_check) << 56U;
    words[7] = packed;
}

static unsigned shbt_popcount8(uint8_t v) {
    unsigned c = 0U;
    for (unsigned b = 0U; b < 8U; ++b) {
        if ((v & (1U << b)) != 0U) {
            ++c;
        }
    }
    return c;
}

int shbt_v17_cl_secded_scrub(uint64_t words[8], int *corrected_bit) {
    if (corrected_bit != NULL) {
        *corrected_bit = -1;
    }

    uint8_t p_bytes[8];
    uint8_t xor_0_6 = 0U;
    for (unsigned i = 0U; i < 7U; ++i) {
        p_bytes[i] = (uint8_t)((words[7] >> (8U * i)) & 0xFFU);
        xor_0_6 ^= p_bytes[i];
    }
    p_bytes[7] = (uint8_t)((words[7] >> 56U) & 0xFFU);
    uint8_t diff_hdr = (uint8_t)(xor_0_6 ^ p_bytes[7]);

    int payload_corr_count = 0;
    int parity_corr_count = 0;
    int last_bit = -1;

    for (unsigned i = 0U; i < 7U; ++i) {
        uint64_t orig_w = words[i];
        uint8_t orig_p = p_bytes[i];
        uint64_t w = orig_w;
        uint8_t p = orig_p;
        shbt_ecc_status_t st = shbt_ecc_decode_hamming72_64(&w, &p);
        if (st == SHBT_ECC_DOUBLE_DETECTED) {
            return (int)SHBT_ECC_DOUBLE_DETECTED;
        }
        if (st == SHBT_ECC_SINGLE_CORRECTED) {
            if (w != orig_w) {
                ++payload_corr_count;
                words[i] = w;
                uint64_t delta = w ^ orig_w;
                for (unsigned bit = 0U; bit < 64U; ++bit) {
                    if ((delta & (UINT64_C(1) << bit)) != 0U) {
                        last_bit = (int)(i * 64U + bit);
                        break;
                    }
                }
            } else if (p != orig_p) {
                ++parity_corr_count;
                p_bytes[i] = p;
                uint8_t dp = (uint8_t)(p ^ orig_p);
                for (unsigned bit = 0U; bit < 8U; ++bit) {
                    if ((dp & (1U << bit)) != 0U) {
                        last_bit = (int)(448U + i * 8U + bit);
                        break;
                    }
                }
            }
        }
    }

    if (payload_corr_count + parity_corr_count > 1) {
        return (int)SHBT_ECC_DOUBLE_DETECTED;
    }

    if (payload_corr_count == 1) {
        if (diff_hdr != 0U) {
            /* Payload flip plus simultaneous ECC/header flip => >=2-bit error */
            return (int)SHBT_ECC_DOUBLE_DETECTED;
        }
        if (corrected_bit != NULL) {
            *corrected_bit = last_bit;
        }
        return (int)SHBT_ECC_SINGLE_CORRECTED;
    }

    if (parity_corr_count == 1) {
        /* A single-bit flip in parity byte i MUST reflect identically in diff_hdr */
        uint8_t recomputed_xor = 0U;
        for (unsigned i = 0U; i < 7U; ++i) {
            recomputed_xor ^= p_bytes[i];
        }
        if (recomputed_xor != p_bytes[7] || shbt_popcount8(diff_hdr) != 1U) {
            return (int)SHBT_ECC_DOUBLE_DETECTED;
        }
        uint64_t packed = ((uint64_t)p_bytes[7]) << 56U;
        for (unsigned i = 0U; i < 7U; ++i) {
            packed |= ((uint64_t)p_bytes[i]) << (8U * i);
        }
        words[7] = packed;
        if (corrected_bit != NULL) {
            *corrected_bit = last_bit;
        }
        return (int)SHBT_ECC_SINGLE_CORRECTED;
    }

    if (diff_hdr != 0U) {
        if (shbt_popcount8(diff_hdr) == 1U) {
            /* Single-bit flip in XOR header check byte 7 itself */
            words[7] = (words[7] & UINT64_C(0x00FFFFFFFFFFFFFF)) | (((uint64_t)xor_0_6) << 56U);
            if (corrected_bit != NULL) {
                for (unsigned bit = 0U; bit < 8U; ++bit) {
                    if ((diff_hdr & (1U << bit)) != 0U) {
                        *corrected_bit = (int)(504U + bit);
                        break;
                    }
                }
            }
            return (int)SHBT_ECC_SINGLE_CORRECTED;
        }
        return (int)SHBT_ECC_DOUBLE_DETECTED;
    }

    return (int)SHBT_ECC_OK;
}

uint64_t shbt_supervoid_validate_aperture(const shbt_supervoid_foundry_aperture_t *ap) {
    if (ap == NULL) {
        return SHBT_SWARM_FAULT_BCR_SECDED_DED;
    }
    uint64_t faults = 0ULL;
    for (unsigned cl = 0U; cl < 4U; ++cl) {
        uint64_t line[8];
        const uint8_t *base = ((const uint8_t *)ap) + cl * 64U;
        for (unsigned w = 0U; w < 8U; ++w) {
            uint64_t val = 0ULL;
            for (unsigned b = 0U; b < 8U; ++b) {
                val |= ((uint64_t)base[w * 8U + b]) << (8U * b);
            }
            line[w] = val;
        }
        int cbit = -1;
        if (shbt_v17_cl_secded_scrub(line, &cbit) == (int)SHBT_ECC_DOUBLE_DETECTED) {
            faults |= SHBT_SWARM_FAULT_BCR_SECDED_DED;
        }
    }
    if (ap->magic_version != SHBT_SWARM_SUPERVOID_AP_MAGIC) {
        faults |= SHBT_SWARM_FAULT_SV_HOMOLOGY_UNLOCK;
    }
    if (ap->constellation_nodes == 0U || ap->constellation_nodes > SHBT_SWARM_CONSTELLATION_MAX_CONES) {
        faults |= SHBT_SWARM_FAULT_SV_FR_QI_BREACH;
    }
    if (ap->genus_hom_alloc < SHBT_SWARM_G_HOM_MIN) {
        faults |= SHBT_SWARM_FAULT_SV_CARDY_STARVATION;
    }
    if (ap->t_peak_crys_mk > 35000U || ap->p_brem_nw != 0U) {
        faults |= SHBT_SWARM_FAULT_SV_REEB_WOLF_THERMAL;
    }
    if (ap->ccz4_theta_log10_q16 > (-19 * 65536) || ap->zeta_cong_log10_q16 >= (-6 * 65536)) {
        faults |= SHBT_SWARM_FAULT_SV_BOUSSO_CONGESTION;
    }
    if (ap->fr_margin_fj_m3_q16 <= 0) {
        faults |= SHBT_SWARM_FAULT_SV_FR_QI_BREACH;
    }
    if (ap->adm_delta_m_q32 != 0U || ap->b_minus_l_delta != 0) {
        faults |= SHBT_SWARM_FAULT_SV_ADM_BML_DRIFT;
    }
    if (ap->lightcone_causal_ok == 0U) {
        faults |= SHBT_SWARM_FAULT_SV_HOMOLOGY_UNLOCK;
    }
    return faults;
}

uint64_t shbt_dark_bcr_validate_aperture(const shbt_dark_bcr_aperture_t *ap) {
    if (ap == NULL) {
        return SHBT_SWARM_FAULT_BCR_SECDED_DED;
    }
    uint64_t faults = ap->fault_latched_mask;
    for (unsigned cl = 0U; cl < 4U; ++cl) {
        uint64_t line[8];
        const uint8_t *base = ((const uint8_t *)ap) + cl * 64U;
        for (unsigned w = 0U; w < 8U; ++w) {
            uint64_t val = 0ULL;
            for (unsigned b = 0U; b < 8U; ++b) {
                val |= ((uint64_t)base[w * 8U + b]) << (8U * b);
            }
            line[w] = val;
        }
        int cbit = -1;
        if (shbt_v17_cl_secded_scrub(line, &cbit) == (int)SHBT_ECC_DOUBLE_DETECTED) {
            faults |= SHBT_SWARM_FAULT_BCR_SECDED_DED;
        }
    }
    static const uint16_t cond_mods[6] = {2U, 3U, 5U, 7U, 11U, 157U};
    static const uint16_t prim_mods[6] = {16U, 3U, 5U, 7U, 11U, 157U};
    if (ap->magic_version != SHBT_SWARM_DARK_BCR_AP_MAGIC || ap->galois_norm_check != 1ULL) {
        faults |= SHBT_SWARM_FAULT_BCR_CRT_OVERFLOW;
    }
    for (unsigned i = 0U; i < 6U; ++i) {
        if (ap->crt_cond_lanes[i] >= cond_mods[i] || ap->crt_prim_lanes[i] >= prim_mods[i]) {
            faults |= SHBT_SWARM_FAULT_BCR_CRT_OVERFLOW;
        }
    }
    if (ap->kz_kappa_level != SHBT_SWARM_KZ_KAPPA_LOCK || ap->kz_curv_norm_q32 != 0U) {
        faults |= SHBT_SWARM_FAULT_BCR_KZ_CURVATURE;
    }
    if (ap->framing_defect_q32 != 0) {
        faults |= SHBT_SWARM_FAULT_BCR_FRAMING_DEFECT;
    }
    if (ap->israel_sigma_q32 != 0ULL) {
        faults |= SHBT_SWARM_FAULT_BCR_ISRAEL_STRESS;
    }
    if (ap->semicausal_comm_norm_q32 != 0ULL) {
        faults |= SHBT_SWARM_FAULT_BCR_SEMICAUSAL_LOCK;
    }
    if (ap->q_int_dark_zj_bit != 0ULL || ap->quine_cyc_err_q32 != 0U || ap->quine_imprint_ticks != 1U) {
        faults |= SHBT_SWARM_FAULT_BCR_NILPOTENT_ABORT;
    }
    if (ap->warp_cfl_q32 != SHBT_SWARM_WARP_CFL_Q32) {
        faults |= SHBT_SWARM_FAULT_BCR_FRAMING_DEFECT;
    }
    return faults;
}

/* =========================================================================
 * ABI v18.0 (Release v10.100): CRC-32C SECDED Scrubbing + Closure Aperture Validators
 * ========================================================================= */
#include "../include/shbt_swarm_abi_v18.h"

static uint32_t shbt_v18_read_le32(const uint8_t p[4]) {
    return (uint32_t)p[0]
        | ((uint32_t)p[1] << 8U)
        | ((uint32_t)p[2] << 16U)
        | ((uint32_t)p[3] << 24U);
}

static void shbt_v18_write_le32(uint8_t p[4], uint32_t v) {
    p[0] = (uint8_t)(v & 0xFFU);
    p[1] = (uint8_t)((v >> 8U) & 0xFFU);
    p[2] = (uint8_t)((v >> 16U) & 0xFFU);
    p[3] = (uint8_t)((v >> 24U) & 0xFFU);
}

void shbt_v18_cl_crc32c_secded_encode(uint8_t line[64]) {
    uint32_t crc = shbt_crc32c_castagnoli(line, 60U);
    shbt_v18_write_le32(&line[60], crc);
}

int shbt_v18_cl_crc32c_secded_scrub(uint8_t line[64], int *corrected_bit) {
    if (corrected_bit != NULL) {
        *corrected_bit = -1;
    }
    uint32_t stored = shbt_v18_read_le32(&line[60]);
    uint32_t computed = shbt_crc32c_castagnoli(line, 60U);
    uint32_t syn = computed ^ stored;
    if (syn == 0U) {
        return (int)SHBT_ECC_OK;
    }
    if ((syn & (syn - 1U)) == 0U) {
        /* Single-bit error inside the 32-bit CRC trailer [480..511]. */
        unsigned bit = 0U;
        uint32_t tmp = syn;
        while ((tmp & 1U) == 0U) {
            tmp >>= 1U;
            ++bit;
        }
        shbt_v18_write_le32(&line[60], stored ^ syn);
        if (corrected_bit != NULL) {
            *corrected_bit = (int)(480U + bit);
        }
        return (int)SHBT_ECC_SINGLE_CORRECTED;
    }

    uint8_t zeros[60];
    for (unsigned i = 0U; i < 60U; ++i) {
        zeros[i] = 0U;
    }
    uint32_t crc_zero = shbt_crc32c_castagnoli(zeros, 60U);

    for (unsigned b = 0U; b < 480U; ++b) {
        zeros[b / 8U] = (uint8_t)(1U << (b % 8U));
        uint32_t single_syn = shbt_crc32c_castagnoli(zeros, 60U) ^ crc_zero;
        zeros[b / 8U] = 0U;
        if (single_syn == syn) {
            line[b / 8U] ^= (uint8_t)(1U << (b % 8U));
            if (corrected_bit != NULL) {
                *corrected_bit = (int)b;
            }
            return (int)SHBT_ECC_SINGLE_CORRECTED;
        }
    }

    return (int)SHBT_ECC_DOUBLE_DETECTED;
}

uint32_t shbt_v18_validate_cl17(const shbt_closure_summary_cl17_t *cl17) {
    if (cl17 == NULL) {
        return SHBT_V18_FAULT_SECDED_DED;
    }
    uint32_t faults = cl17->fault_bits_v18;
    uint8_t line[64];
    const uint8_t *raw = (const uint8_t *)cl17;
    for (unsigned i = 0U; i < 64U; ++i) {
        line[i] = raw[i];
    }
    int cbit = -1;
    if (shbt_v18_cl_crc32c_secded_scrub(line, &cbit) == (int)SHBT_ECC_DOUBLE_DETECTED) {
        faults |= SHBT_V18_FAULT_SECDED_DED;
    }
    if (cl17->magic != SHBT_SWARM_ABI_V18_MAGIC) {
        faults |= SHBT_V18_FAULT_SECDED_DED;
    }
    if (cl17->max_abort_gw_strain_log10 > -120.0) {
        faults |= SHBT_V18_FAULT_GW_ABORT;
    }
    if (cl17->cech_tilt_margin_mps <= 0.0 || cl17->kappa_ghy_w_per_mc <= 0.0) {
        faults |= SHBT_V18_FAULT_MSF_TILT;
    }
    if (cl17->active_nhom_multiplicity == 0U) {
        faults |= SHBT_V18_FAULT_FRAMING_ARB;
    }
    return faults;
}

uint32_t shbt_v18_validate_closure_aperture(const shbt_physics_closure_aperture_v18_t *ap) {
    if (ap == NULL) {
        return SHBT_V18_FAULT_SECDED_DED;
    }
    uint32_t faults = ap->bcr_closure_faults | ap->arbiter_status_flags;
    for (unsigned cl = 0U; cl < 4U; ++cl) {
        uint8_t line[64];
        const uint8_t *base = ((const uint8_t *)ap) + cl * 64U;
        for (unsigned i = 0U; i < 64U; ++i) {
            line[i] = base[i];
        }
        int cbit = -1;
        if (shbt_v18_cl_crc32c_secded_scrub(line, &cbit) == (int)SHBT_ECC_DOUBLE_DETECTED) {
            faults |= SHBT_V18_FAULT_SECDED_DED;
        }
    }
    if (ap->magic != SHBT_CLOSURE_APERTURE_MAGIC || ap->abi_version != SHBT_SWARM_ABI_V18_MAGIC) {
        faults |= SHBT_V18_FAULT_SECDED_DED;
    }
    if (ap->crt_radix_limbs == 0U
        || (ap->crt_radix_limbs < 10U
            && (ap->crt_radix_limbs != 1U || ap->virasoro_grad_weight_dh != 0.0))) {
        faults |= SHBT_V18_FAULT_CRT_1LIMB_CONT;
    }
    if (ap->grad_aware_genus_min < 6U || ap->bch_residual_after_ct > 1.0e-120) {
        faults |= SHBT_V18_FAULT_BCH_RESIDUAL;
    }
    if (ap->abort_ballast_gw_strain > 1.0e-120) {
        faults |= SHBT_V18_FAULT_GW_ABORT;
    }
    if (ap->g_hom_allocated < SHBT_SWARM_G_HOM_MIN || ap->compact_kernel_alpha <= 0.0) {
        faults |= SHBT_V18_FAULT_BL_STOICH;
    }
    if (ap->zoelly_buckling_ratio >= 1.0) {
        faults |= SHBT_V18_FAULT_ZOELLY_UNSUPPORTED;
    }
    if (ap->v_pec_host_kms < 0.0 || ap->v_pec_host_kms > 3000.0 || ap->dai_freed_eta_residual != 0.0) {
        faults |= SHBT_V18_FAULT_MSF_TILT;
    }
    if (ap->additive_framing_defect != 0.0) {
        faults |= SHBT_V18_FAULT_FRAMING_ARB;
    }
    return faults;
}

/* =========================================================================
 * ABI v19.0 (Release v10.200): Stage-0 Cryogenic Nucleation & Pilot-Light Validators
 * ========================================================================= */
#include "../include/shbt_swarm_abi_v19.h"

uint32_t shbt_v19_validate_cl18(const shbt_cold_boot_summary_cl18_t *cl18) {
    if (cl18 == NULL) {
        return SHBT_V19_FAULT_SECDED_DED;
    }
    uint32_t faults = cl18->boot_fault_bits_v19;
    uint8_t line[64];
    const uint8_t *raw = (const uint8_t *)cl18;
    for (unsigned i = 0U; i < 64U; ++i) {
        line[i] = raw[i];
    }
    int cbit = -1;
    if (shbt_v18_cl_crc32c_secded_scrub(line, &cbit) == (int)SHBT_ECC_DOUBLE_DETECTED) {
        faults |= SHBT_V19_FAULT_SECDED_DED;
    }
    if (cl18->magic != SHBT_SWARM_ABI_V19_MAGIC) {
        faults |= SHBT_V19_FAULT_SECDED_DED;
    }
    if (cl18->pilot_light_genus < 6ULL) {
        faults |= SHBT_V19_FAULT_PILOT_VIOLATION;
    }
    if (cl18->stage0_pulse_energy_j < 2.021710e-14) {
        faults |= SHBT_V19_FAULT_MORSE_UNDERFLOW;
    }
    if (cl18->micro_seed_zpe_power_w <= cl18->throttled_kms_floor_w) {
        faults |= SHBT_V19_FAULT_KMS_DEFICIT;
    }
    if (((cl18->boot_platform_and_flags & SHBT_V19_FLAG_AIRBRIDGE_0W) != 0U)
        && cl18->visible_driver_power_w != 0.0) {
        faults |= SHBT_V19_FAULT_PILOT_VIOLATION;
    }
    return faults;
}

uint32_t shbt_v19_validate_nucleation_aperture(const shbt_nucleation_aperture_v19_t *ap) {
    if (ap == NULL) {
        return SHBT_V19_FAULT_SECDED_DED;
    }
    uint32_t faults = ap->cl0_stage0_faults | ap->cl2_drip_faults;
    for (unsigned cl = 0U; cl < 4U; ++cl) {
        uint8_t line[64];
        const uint8_t *base = ((const uint8_t *)ap) + cl * 64U;
        for (unsigned i = 0U; i < 64U; ++i) {
            line[i] = base[i];
        }
        int cbit = -1;
        if (shbt_v18_cl_crc32c_secded_scrub(line, &cbit) == (int)SHBT_ECC_DOUBLE_DETECTED) {
            faults |= SHBT_V19_FAULT_SECDED_DED;
        }
    }
    if (ap->magic != SHBT_NUCLEATION_APERTURE_MAGIC || ap->abi_version != SHBT_SWARM_ABI_V19_MAGIC) {
        faults |= SHBT_V19_FAULT_SECDED_DED;
    }
    if (ap->morse_step_energy_j < 3.369517e-15) {
        faults |= SHBT_V19_FAULT_MORSE_UNDERFLOW;
    }
    if (ap->phase_jitter_rms_rad > 4.2895e-4) {
        faults |= SHBT_V19_FAULT_PHASE_JITTER;
    }
    if (ap->brillouin_phonon_j >= 1.0e-25) {
        faults |= SHBT_V19_FAULT_BRILLOUIN_EXCESS;
    }
    if (ap->ch1_halo_power_w <= ap->pendry_kms_reactive_w) {
        faults |= SHBT_V19_FAULT_KMS_DEFICIT;
    }
    if (ap->genus_ramp_rate_hz > 5.9460e12) {
        faults |= SHBT_V19_FAULT_DAIFREED_RATE;
    }
    if (ap->esw_expansion_beta_c <= 0.0 || ap->esw_expansion_beta_c > 1.0) {
        faults |= SHBT_V19_FAULT_ESW_SUPERLUMINAL;
    }
    if (ap->bousso_congestion_ratio >= 1.0 || ap->bousso_congestion_ratio < 0.0) {
        faults |= SHBT_V19_FAULT_BOUSSO_CONGEST;
    }
    if (ap->pilot_light_genus_ro < 6ULL
        || ap->pilot_braid_channels_ro != 124ULL * ap->pilot_light_genus_ro
        || ap->airbridge_nilpotent_lock != SHBT_AIRBRIDGE_NILPOTENT_TOKEN
        || ap->adm_exterior_drift_kg != 0.0) {
        faults |= SHBT_V19_FAULT_PILOT_VIOLATION;
    }
    return faults;
}

/* =========================================================================
 * Release v10.300 / ABI v20.0 (0x00140312 / 0x70011000 0x00140001)
 * Per-CL Castagnoli CRC-32C (+0x38) over [0x00..0x37] & SECDED (+0x3C)
 * ========================================================================= */
#include "../include/shbt_swarm_abi_v20.h"

static uint32_t shbt_v20_crc32c_bytes(const uint8_t *data, size_t len) {
    uint32_t crc = 0xFFFFFFFFU;
    for (size_t i = 0U; i < len; ++i) {
        crc ^= (uint32_t)data[i];
        for (unsigned b = 0U; b < 8U; ++b) {
            uint32_t mask = (uint32_t)(-(int32_t)(crc & 1U));
            crc = (crc >> 1U) ^ (SHBT_CRC32C_CASTAGNOLI_POLY_REV & mask);
        }
    }
    return ~crc;
}

static uint32_t shbt_v20_secded_word(const uint8_t cl64[64]) {
    uint64_t fold = 0ULL;
    for (size_t i = 0U; i < 60U; i += 4U) {
        uint32_t w = (uint32_t)cl64[i]
                   | ((uint32_t)cl64[i + 1U] << 8U)
                   | ((uint32_t)cl64[i + 2U] << 16U)
                   | ((uint32_t)cl64[i + 3U] << 24U);
        fold ^= ((uint64_t)w << ((i & 4U) ? 32U : 0U));
    }
    return (uint32_t)shbt_hamming72_64_syndrome(fold);
}

void shbt_v20_cl_crc32c_secded_encode(uint8_t cl64[64]) {
    if (cl64 == NULL) {
        return;
    }
    uint32_t crc = shbt_v20_crc32c_bytes(cl64, 56U);
    cl64[56] = (uint8_t)(crc & 0xFFU);
    cl64[57] = (uint8_t)((crc >> 8U) & 0xFFU);
    cl64[58] = (uint8_t)((crc >> 16U) & 0xFFU);
    cl64[59] = (uint8_t)((crc >> 24U) & 0xFFU);
    uint32_t ecc = shbt_v20_secded_word(cl64);
    cl64[60] = (uint8_t)(ecc & 0xFFU);
    cl64[61] = (uint8_t)((ecc >> 8U) & 0xFFU);
    cl64[62] = (uint8_t)((ecc >> 16U) & 0xFFU);
    cl64[63] = (uint8_t)((ecc >> 24U) & 0xFFU);
}

static int shbt_v20_cl_verify(const uint8_t cl64[64]) {
    uint32_t expected_crc = shbt_v20_crc32c_bytes(cl64, 56U);
    uint32_t stored_crc = (uint32_t)cl64[56]
                        | ((uint32_t)cl64[57] << 8U)
                        | ((uint32_t)cl64[58] << 16U)
                        | ((uint32_t)cl64[59] << 24U);
    uint32_t expected_ecc = shbt_v20_secded_word(cl64);
    uint32_t stored_ecc = (uint32_t)cl64[60]
                        | ((uint32_t)cl64[61] << 8U)
                        | ((uint32_t)cl64[62] << 16U)
                        | ((uint32_t)cl64[63] << 24U);
    return (expected_crc == stored_crc && expected_ecc == stored_ecc) ? 1 : 0;
}

uint32_t shbt_v20_validate_cl19(const shbt_universal_metric_summary_cl19_t *cl19) {
    if (cl19 == NULL) {
        return SHBT_FAULT_GOI_NILPOTENT_ABORT;
    }
    uint32_t faults = 0U;
    if (!shbt_v20_cl_verify((const uint8_t *)cl19)) {
        faults |= SHBT_FAULT_GOI_NILPOTENT_ABORT;
    }
    if (cl19->abi_v20_magic != SHBT_SWARM_ABI_V20_MAGIC
        || cl19->aperture_v20_magic != SHBT_UNIV_METRIC_APERTURE_MAGIC) {
        faults |= SHBT_FAULT_CRT_CONFLATION;
    }
    if (cl19->constellation_genus_used > cl19->constellation_genus_cap) {
        faults |= SHBT_FAULT_UNI_GENUS_POOL_EXHAUST | SHBT_FAULT_GOI_NILPOTENT_ABORT;
    }
    if (cl19->framing_closure_resid_q != 0LL) {
        faults |= SHBT_FAULT_FRAMING_OVERLOAD | SHBT_FAULT_GOI_NILPOTENT_ABORT;
    }
    if (cl19->ccz4_theta_norm_log10_q > -(19 << 16)) {
        faults |= SHBT_FAULT_KZ_CURVATURE;
    }
    return faults;
}

uint32_t shbt_v20_validate_aperture(const shbt_universal_metric_aperture_v20_t *ap) {
    if (ap == NULL) {
        return SHBT_FAULT_GOI_NILPOTENT_ABORT;
    }
    uint32_t faults = 0U;
    const uint8_t *raw = (const uint8_t *)ap;
    for (size_t cl = 0U; cl < 8U; ++cl) {
        if (!shbt_v20_cl_verify(raw + cl * 64U)) {
            faults |= SHBT_FAULT_GOI_NILPOTENT_ABORT;
        }
    }
    if (ap->d6_cmd.aperture_magic != SHBT_UNIV_METRIC_APERTURE_MAGIC) {
        faults |= SHBT_FAULT_CRT_CONFLATION;
    }
    if (ap->d6_tlm.d6_det_gamma <= 0.0 || (ap->d6_tlm.d6_fault_flags & (SHBT_D6_SUBFAULT_BAG_OF_GOLD | SHBT_D6_SUBFAULT_BOUSSO_NECK | SHBT_D6_SUBFAULT_UNIMOD_DET)) != 0U) {
        faults |= SHBT_FAULT_D6_DET_GAMMA_SINGULAR | SHBT_FAULT_GOI_NILPOTENT_ABORT;
    }
    if ((ap->d6_tlm.d6_fault_flags & SHBT_D6_SUBFAULT_TIDAL_SAT) != 0U) {
        faults |= SHBT_FAULT_D6_GW_BCH_LEAK | SHBT_FAULT_GOI_NILPOTENT_ABORT;
    }
    if (ap->d7_tlm.d7_area_delta_m2 < 0.0 || ap->d7_tlm.d7_kerr_eff_fraction > 0.2928932188134525
        || (ap->d7_tlm.d7_fault_flags & (SHBT_D7_SUBFAULT_HAWKING_AREA | SHBT_D7_SUBFAULT_BZ_LEAK)) != 0U) {
        faults |= SHBT_FAULT_D7_KERR_AREA_VIOLATION | SHBT_FAULT_GOI_NILPOTENT_ABORT;
    }
    if ((ap->d7_tlm.d7_fault_flags & (SHBT_D7_SUBFAULT_CTC_SPIN | SHBT_D7_SUBFAULT_CS_SINK_OVF)) != 0U) {
        faults |= SHBT_FAULT_D7_ADM_ANGMOM_DRIFT | SHBT_FAULT_GOI_NILPOTENT_ABORT;
    }
    if (ap->ds_tlm.ds_qnd_wake_log10 > -120.0) {
        faults |= SHBT_FAULT_DS_QCRB_BACKACTION | SHBT_FAULT_GOI_NILPOTENT_ABORT;
    }
    if (ap->d8_tlm.d8_sheaf_h1_rank != 0U || ap->d8_tlm.d8_nilpotent_n2_resid_q != 0U) {
        faults |= SHBT_FAULT_D8_CHRONOLOGY_H1_NONZERO | SHBT_FAULT_GOI_NILPOTENT_ABORT;
    }
    if (ap->d8_tlm.d8_israel_tension_resid != 0.0) {
        faults |= SHBT_FAULT_D8_ISRAEL_TENSION | SHBT_FAULT_GOI_NILPOTENT_ABORT;
    }
    if (ap->d8_tlm.d8_buchdahl_ratio <= 1.0 || ap->d8_tlm.d8_df_causal_ratio >= 1.0) {
        faults |= SHBT_FAULT_D8_POST_HORIZON_NOGO | SHBT_FAULT_GOI_NILPOTENT_ABORT;
    }
    return faults;
}

