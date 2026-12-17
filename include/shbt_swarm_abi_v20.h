/*
 * shbt_swarm_abi_v20.h
 * Freestanding C11 Bare-Metal MMIO ABI v20.0 for sys1own/shbt-swarm (Release v10.300)
 *
 * Strictly backward-compatible with ABI v19.0..v14.0:
 *   - Embeds shbt_swarm_mmio_v19_t (1,216 B, CL0..CL18 @ 0x70000000..0x700004BF) at offset 0.
 *   - Appends CL19 (64 B @ 0x700004C0..0x700004FF) -> shbt_swarm_mmio_v20_t (1,280 B, 20 CL).
 *   - Preserves all prior apertures (0x7000B000..0x70010000).
 *   - Allocates 512 B (8 CL) Universal Metric Control & Metrology Aperture @ 0x70011000..0x700111FF.
 *   - Preserves exact 60,928 B guard gap (0x70011200..0x7001FFFF) before Hyperframe SRAM (0x70020000).
 *   - Per-CL integrity: Castagnoli CRC-32C (+0x38) over [0x00..0x37] and Hamming(72,64) SECDED (+0x3C).
 */

#ifndef SHBT_SWARM_ABI_V20_H
#define SHBT_SWARM_ABI_V20_H

#include <stdalign.h>
#include <stddef.h>
#include <stdint.h>
#include "shbt_swarm_abi_v19.h"

#ifdef __cplusplus
extern "C" {
#endif

/* =========================================================================
 * Canonical Base Addresses, Magic Identifiers, and Guard-Gap Constants
 * ========================================================================= */
#define SHBT_SWARM_MMIO_BASE_ADDR               0x70000000UL
#define SHBT_SWARM_MMIO_V19_SIZE_BYTES          1216UL
#define SHBT_SWARM_MMIO_V20_SIZE_BYTES          1280UL
#define SHBT_SWARM_MMIO_V20_CL19_OFFSET         0x04C0UL
#define SHBT_SWARM_ABI_V20_MAGIC                0x00140312UL

#define SHBT_UNIV_METRIC_APERTURE_BASE_ADDR     0x70011000UL
#define SHBT_UNIV_METRIC_APERTURE_SIZE_BYTES    512UL
#define SHBT_UNIV_METRIC_APERTURE_END_ADDR      0x700111FFUL
#define SHBT_UNIV_METRIC_APERTURE_MAGIC         0x00140001UL

#define SHBT_HYPERFRAME_SRAM_BASE_ADDR          0x70020000UL
#define SHBT_V20_GUARD_GAP_START_ADDR           0x70011200UL
#define SHBT_V20_GUARD_GAP_BYTES                60928UL

#define SHBT_CRC32C_CASTAGNOLI_POLY_REV         0x82F63B78UL
#define SHBT_CRT_PRIMARY_MODULUS                2901360UL
#define SHBT_CRT_CONDUCTOR_MODULUS              362670UL
#define SHBT_CL_CRC32C_OFFSET                   0x38UL
#define SHBT_CL_SECDED_OFFSET                   0x3CUL

/* =========================================================================
 * Active 8-Domain + Dark-Sense Bitmask (CL19 +0x08)
 * ========================================================================= */
#define SHBT_DOM_ACTIVE_D1_MATTERFOLD           (1UL << 0)
#define SHBT_DOM_ACTIVE_D2_GHOSTGRAVITY         (1UL << 1)
#define SHBT_DOM_ACTIVE_D3_WARPSOLITON          (1UL << 2)
#define SHBT_DOM_ACTIVE_D4_CROSSLAPSELENS       (1UL << 3)
#define SHBT_DOM_ACTIVE_D5_QUINEIMPRINT         (1UL << 4)
#define SHBT_DOM_ACTIVE_D6_SPATIALMETRIC        (1UL << 5)
#define SHBT_DOM_ACTIVE_D7_GRAVITOMAGNETIC      (1UL << 6)
#define SHBT_DOM_ACTIVE_D8_TOPOSURGERY          (1UL << 7)
#define SHBT_DOM_ACTIVE_DARK_SENSE              (1UL << 8)
#define SHBT_DOM_ACTIVE_FULL_LOCK_MASK          0x000001FFUL

/* =========================================================================
 * Unified 32-Bit Non-Overlapping Power-of-2 Fault Bitmask (CL19.v20_fault_mask)
 *   Bits [8..15]  : Preserved Dark-BCR / v18-v19 hardware interlocks
 *   Bits [16..27] : Universal Metric Control, Dark-Sense & Domain 8 interlocks
 * ========================================================================= */
#define SHBT_FAULT_CRT_CONFLATION               0x00000100UL
#define SHBT_FAULT_KZ_CURVATURE                 0x00000200UL
#define SHBT_FAULT_PSEUDO_ANOSOV                0x00000400UL
#define SHBT_FAULT_FRAMING_OVERLOAD             0x00000800UL
#define SHBT_FAULT_ESW_CAUSALITY                0x00001000UL
#define SHBT_FAULT_BLUESHEET_CLAMP              0x00002000UL
#define SHBT_FAULT_GOI_NILPOTENT_ABORT          0x00004000UL
#define SHBT_FAULT_CRYO_COLDSTART_V19           0x00008000UL

#define SHBT_FAULT_D6_DET_GAMMA_SINGULAR        0x00010000UL
#define SHBT_FAULT_D6_GW_BCH_LEAK               0x00020000UL
#define SHBT_FAULT_D7_KERR_AREA_VIOLATION       0x00040000UL
#define SHBT_FAULT_D7_ADM_ANGMOM_DRIFT          0x00080000UL
#define SHBT_FAULT_DS_QCRB_BACKACTION           0x00100000UL
#define SHBT_FAULT_DS_EM_PHOTON_LEAK            0x00200000UL
#define SHBT_FAULT_D8_CHRONOLOGY_H1_NONZERO     0x00400000UL
#define SHBT_FAULT_D8_POST_HORIZON_NOGO         0x00800000UL
#define SHBT_FAULT_D8_FORD_ROMAN_SHELL          0x01000000UL
#define SHBT_FAULT_D8_ISRAEL_TENSION            0x02000000UL
#define SHBT_FAULT_UNI_GENUS_POOL_EXHAUST       0x04000000UL
#define SHBT_FAULT_UNI_COMMUTATOR_MUTEX         0x08000000UL

/* =========================================================================
 * Granular Per-Domain Sub-Fault Bitmasks (AP CL1.d6_fault_flags & AP CL3.d7_fault_flags)
 * Each sub-fault deterministically rolls up to its CL19.v20_fault_mask summary bit
 * and latches SHBT_FAULT_GOI_NILPOTENT_ABORT (0x00004000) within 17.010000 as.
 * ========================================================================= */
#define SHBT_D6_SUBFAULT_BAG_OF_GOLD            (1UL << 0) /* MOTS/Buchdahl or unballasted 6A-II -> 0x00010000 */
#define SHBT_D6_SUBFAULT_BOUSSO_NECK            (1UL << 1) /* S_int > S_Bousso(R_neck)           -> 0x00010000 */
#define SHBT_D6_SUBFAULT_UNIMOD_DET             (1UL << 2) /* |det(tilde_gamma)-1| > 1e-12       -> 0x00010000 */
#define SHBT_D6_SUBFAULT_TIDAL_SAT              (1UL << 3) /* h_wall >= 0.1 or tracking breach   -> 0x00020000 */

#define SHBT_D7_SUBFAULT_CTC_SPIN               (1UL << 0) /* beta_GM > 0.500 or sigma > CCZ4    -> 0x00080000 */
#define SHBT_D7_SUBFAULT_CS_SINK_OVF            (1UL << 1) /* k_CS=312 spin sink overflow        -> 0x00080000 */
#define SHBT_D7_SUBFAULT_HAWKING_AREA           (1UL << 2) /* dA_H/dt < 0 or standoff breach     -> 0x00040000 */
#define SHBT_D7_SUBFAULT_BZ_LEAK                (1UL << 3) /* P_jet^BZ > 0 or Omega_F != omega_K -> 0x00040000 */

/* Domain 8A Surgery Submode Enumeration (AP CL6 +0x04) */
#define SHBT_D8A_SUBMODE_NONE                   0UL
#define SHBT_D8A_SUBMODE_COBORDISM_PINCH        1UL
#define SHBT_D8A_SUBMODE_DEHN_AIRLOCK           2UL
#define SHBT_D8A_SUBMODE_MODE_A_STARGATE        3UL
#define SHBT_D8A_SUBMODE_REGIME_II_GENESIS      4UL

/* Dark-Sense Tomography Mode Enumeration (AP CL4 +0x04) */
#define SHBT_DS_MODE_CCZ4_CLOSED_LOOP           0UL
#define SHBT_DS_MODE_DM_FILAMENT                1UL
#define SHBT_DS_MODE_PLANETARY_CORE             2UL
#define SHBT_DS_MODE_DARK_PROJECTILE            3UL
#define SHBT_DS_MODE_MERGER_TIDAL_FRONT         4UL

/* =========================================================================
 * Main MMIO Extension CL19 (64 B @ 0x700004C0..0x700004FF)
 * ========================================================================= */
typedef struct __attribute__((aligned(64))) shbt_universal_metric_summary_cl19_s {
    uint32_t abi_v20_magic;             /* +0x00: 0x00140312 */
    uint32_t aperture_v20_magic;        /* +0x04: 0x00140001 */
    uint32_t active_domain_mask;        /* +0x08: bits 0..7 D1..8, bit 8 Dark-Sense */
    uint32_t v20_fault_mask;            /* +0x0C: unified 32-bit latched fault mask */
    uint64_t constellation_genus_used;  /* +0x10: sum_{d=1..8} g_d + g_sense */
    uint64_t constellation_genus_cap;   /* +0x18: dynamic Bousso-bounded genus pool */
    uint32_t crt_banks_allocated;       /* +0x20: ceil(genus_used / 2,901,360) */
    uint32_t arbiter_epoch_seq;         /* +0x24: monotonic 17.01 as tick counter */
    int64_t  framing_closure_resid_q;   /* +0x28: Q32.32 sum Delta_fr (must == 0) */
    int32_t  ccz4_theta_norm_log10_q;   /* +0x30: Q16.16 log10(||Theta||_inf) (<= -19<<16) */
    uint32_t tier_b_tmsv_retired_flag;  /* +0x34: 1 = AEGIS L4 visible TMSV retired */
    uint32_t cl19_crc32c;               /* +0x38: Castagnoli CRC-32C over [0x00..0x37] */
    uint32_t cl19_secded_ecc;           /* +0x3C: Hamming(72,64) SECDED parity/syndrome */
} shbt_universal_metric_summary_cl19_t;

typedef struct __attribute__((aligned(64))) shbt_swarm_mmio_v20_s {
    shbt_swarm_mmio_v19_t                v19;  /* +0x0000..+0x04BF: byte-identical v19.0 (1,216 B) */
    shbt_universal_metric_summary_cl19_t cl19; /* +0x04C0..+0x04FF: ABI v20.0 summary CL19 (64 B) */
} shbt_swarm_mmio_v20_t;

/* =========================================================================
 * Standalone 512 B (8 CL) Universal Metric Control & Metrology Aperture
 * Mapped @ 0x70011000..0x700111FF (Magic 0x00140001)
 * ========================================================================= */

/* AP CL0: Domain 6 SpatialMetric Command (0x70011000..0x7001103F) */
typedef struct __attribute__((aligned(64))) shbt_d6_spatial_cmd_cl0_s {
    uint32_t aperture_magic;            /* +0x00: 0x00140001 */
    uint32_t d6_cmd_flags;              /* +0x04: b0:en b1:weyl_cloak b2:gw_synth b3:gw_cloak b4:aniso */
    uint64_t d6_genus_budget;           /* +0x08: allocated genus g_d6 */
    uint64_t d6_conformal_psi_q32;      /* +0x10: Q32.32 target conformal factor psi > 0 */
    double   d6_gw_h_plus_target;       /* +0x18: target h_+^{TT} strain amplitude */
    double   d6_gw_h_cross_target;      /* +0x20: target h_x^{TT} strain amplitude */
    double   d6_weyl_e_cancel_norm;     /* +0x28: target Weyl E_ij cancellation norm (s^-2) */
    uint64_t d6_crt_limb_selector;      /* +0x30: 10/20-limb CRT phase register descriptor */
    uint32_t cl0_crc32c;                /* +0x38: Castagnoli CRC-32C */
    uint32_t cl0_secded_ecc;            /* +0x3C: Hamming(72,64) SECDED */
} shbt_d6_spatial_cmd_cl0_t;

/* AP CL1: Domain 6 SpatialMetric Telemetry (0x70011040..0x7001107F) */
typedef struct __attribute__((aligned(64))) shbt_d6_spatial_tlm_cl1_s {
    uint32_t d6_status_flags;           /* +0x00: b0:active b1:det_pos_ok b2:framing_ok */
    uint32_t d6_fault_flags;            /* +0x04: SHBT_D6_SUBFAULT_* granular bitmask */
    double   d6_det_gamma;              /* +0x08: measured det(gamma_ij) > 0 */
    double   d6_resid_weyl_e_norm;      /* +0x10: residual ||E_ext + E_act||_F (s^-2) */
    double   d6_resid_gw_strain;        /* +0x18: residual ||h_TT,net|| (<= 1e-120 cloak) */
    double   d6_framing_load_nats;      /* +0x20: |Delta h_vis,6| (<= g_d6 * C_braid) */
    double   d6_bogoliubov_leak_sq;     /* +0x28: |beta_k|^2 (<= 5.5242e-129) */
    uint32_t d6_crt_banks_used;         /* +0x30: active CRT banks for Domain 6 */
    uint32_t d6_tick_latency_as_q16;    /* +0x34: Q16.16 tick latency (17.010000 as) */
    uint32_t cl1_crc32c;                /* +0x38: Castagnoli CRC-32C */
    uint32_t cl1_secded_ecc;            /* +0x3C: Hamming(72,64) SECDED */
} shbt_d6_spatial_tlm_cl1_t;

/* AP CL2: Domain 7 Gravitomagnetic Command (0x70011080..0x700110BF) */
typedef struct __attribute__((aligned(64))) shbt_d7_gravitomag_cmd_cl2_s {
    uint32_t d7_cmd_flags;              /* +0x00: b0:en b1:lt_null b2:gm_torque b3:kerr_penrose */
    uint32_t d7_kerr_horizon_guard;     /* +0x04: 1 = enforce dA_H >= 0 & r > r_+ hard lock */
    uint64_t d7_genus_budget;           /* +0x08: allocated genus g_d7 */
    double   d7_omega_lt_target_x;      /* +0x10: target curl Omega_LT,x (rad/s) */
    double   d7_omega_lt_target_y;      /* +0x18: target curl Omega_LT,y (rad/s) */
    double   d7_omega_lt_target_z;      /* +0x20: target curl Omega_LT,z (rad/s) */
    double   d7_torque_cmd_nm;          /* +0x28: propellantless torque command (N*m) */
    double   d7_kerr_spin_a_star;       /* +0x30: dimensionless Kerr spin a* in [0, 0.998] */
    uint32_t cl2_crc32c;                /* +0x38: Castagnoli CRC-32C */
    uint32_t cl2_secded_ecc;            /* +0x3C: Hamming(72,64) SECDED */
} shbt_d7_gravitomag_cmd_cl2_t;

/* AP CL3: Domain 7 Gravitomagnetic Telemetry (0x700110C0..0x700110FF) */
typedef struct __attribute__((aligned(64))) shbt_d7_gravitomag_tlm_cl3_s {
    uint32_t d7_status_flags;           /* +0x00: b0:active b1:kerr_area_ok b2:adm_j_ok */
    uint32_t d7_fault_flags;            /* +0x04: SHBT_D7_SUBFAULT_* granular bitmask */
    double   d7_resid_curl_beta;        /* +0x08: residual ||curl(beta) - 2*Omega|| (rad/s) */
    double   d7_weyl_b_norm;            /* +0x10: magnetic Weyl ||B_ij||_F (s^-2) */
    double   d7_kerr_extract_power_w;   /* +0x18: pure-dark Penrose-Floer yield (W) */
    double   d7_kerr_eff_fraction;      /* +0x20: efficiency <= 1 - 1/sqrt(2) = 0.292893 */
    double   d7_area_delta_m2;          /* +0x28: horizon area change dA_H >= 0.0 */
    double   d7_framing_load_nats;      /* +0x30: |Delta h_vis,7| (<= g_d7 * C_braid) */
    uint32_t cl3_crc32c;                /* +0x38: Castagnoli CRC-32C */
    uint32_t cl3_secded_ecc;            /* +0x3C: Hamming(72,64) SECDED */
} shbt_d7_gravitomag_tlm_cl3_t;

/* AP CL4: Dark-Sense Adjoint Observer Command (0x70011100..0x7001113F) */
typedef struct __attribute__((aligned(64))) shbt_dark_sense_cmd_cl4_s {
    uint32_t ds_cmd_flags;              /* +0x00: b0:en b1:qnd_lock b2:ccz4_fb b3:hl_ent b4:retire_tmsv */
    uint32_t ds_tomography_mode;        /* +0x04: SHBT_DS_MODE_* */
    uint64_t ds_genus_sense;            /* +0x08: allocated sensor genus g_sense (>= 6) */
    double   ds_baseline_m;             /* +0x10: interferometric baseline L_base (m) */
    uint64_t ds_braid_quanta_nbar;      /* +0x18: coherent quanta per channel n_bar (1..2,901,360) */
    double   ds_ccz4_fb_gain_kp;        /* +0x20: closed-loop Gundlach CCZ4 gain K_p in (0, 0.85) */
    double   ds_theta_core_rad;         /* +0x28: Stinespring angle (must == pi/2) */
    uint64_t ds_crt_limb_mask;          /* +0x30: 10-limb active mask (0x03FF = all 10 limbs) */
    uint32_t cl4_crc32c;                /* +0x38: Castagnoli CRC-32C */
    uint32_t cl4_secded_ecc;            /* +0x3C: Hamming(72,64) SECDED */
} shbt_dark_sense_cmd_cl4_t;

/* AP CL5: Dark-Sense Telemetry & Inverse Fefferman-Graham Readout (0x70011140..0x7001117F) */
typedef struct __attribute__((aligned(64))) shbt_dark_sense_tlm_cl5_s {
    uint32_t ds_status_flags;           /* +0x00: b0:locked b1:qnd_ok b2:esw_ok b3:em_zero_ok */
    uint32_t ds_fault_flags;            /* +0x04: Dark-Sense No-Go fault subset */
    double   ds_est_weyl_e_norm;        /* +0x08: reconstructed ||E_hat_ij||_F (s^-2) */
    double   ds_est_weyl_b_norm;        /* +0x10: reconstructed ||B_hat_ij||_F (s^-2) */
    double   ds_est_gw_strain_h;        /* +0x18: reconstructed ||h_hat_ij^TT|| */
    double   ds_est_ccz4_theta;         /* +0x20: reconstructed ||Theta_hat||_inf (<= 1e-19) */
    double   ds_qfi_strain_asd;         /* +0x28: certified QCRB/HL strain ASD (Hz^-1/2) */
    double   ds_qnd_wake_log10;         /* +0x30: log10(|h_wake|) (<= -120.0; nominal -171.6) */
    uint32_t cl5_crc32c;                /* +0x38: Castagnoli CRC-32C */
    uint32_t cl5_secded_ecc;            /* +0x3C: Hamming(72,64) SECDED */
} shbt_dark_sense_tlm_cl5_t;

/* AP CL6: Domain 8 TopoSurgery Command (0x70011180..0x700111BF) */
typedef struct __attribute__((aligned(64))) shbt_d8_topo_cmd_cl6_s {
    uint32_t d8_cmd_flags;              /* +0x00: b0:en b1:8A_surg b2:8B_lapse b3:8C_relief */
    uint32_t d8_surgery_submode;        /* +0x04: SHBT_D8A_SUBMODE_* */
    uint64_t d8_genus_budget;           /* +0x08: allocated genus g_d8 (includes g_relief) */
    double   d8_target_alpha_in;        /* +0x10: Sub-Op 8B interior lapse in [1e-9, 1e12] */
    double   d8_enclave_radius_m;       /* +0x18: Sub-Op 8B shell radius R_enc (m) */
    double   d8_shell_thickness_m;      /* +0x20: Sub-Op 8B C^2 shell thickness w_shell (m) */
    double   d8_target_core_mass_msun;  /* +0x28: Sub-Op 8C core mass M (M_sun) */
    double   d8_target_core_radius_m;   /* +0x30: Sub-Op 8C core radius R (must > 9/8 R_s) */
    uint32_t cl6_crc32c;                /* +0x38: Castagnoli CRC-32C */
    uint32_t cl6_secded_ecc;            /* +0x3C: Hamming(72,64) SECDED */
} shbt_d8_topo_cmd_cl6_t;

/* AP CL7: Domain 8 TopoSurgery Telemetry (0x700111C0..0x700111FF) */
typedef struct __attribute__((aligned(64))) shbt_d8_topo_tlm_cl7_s {
    uint32_t d8_status_flags;           /* +0x00: b0:active b1:h1_zero b2:israel_zero b3:pre_buch_ok */
    uint32_t d8_fault_flags;            /* +0x04: Domain 8 fault subset */
    uint32_t d8_sheaf_h1_rank;          /* +0x08: must == 0 (Lorentzian sheaf chronology lock) */
    uint32_t d8_nilpotent_n2_resid_q;   /* +0x0C: must == 0 (||N_+^2||_F == 0) */
    double   d8_israel_tension_resid;   /* +0x10: |sigma_Israel| (must == 0.0) */
    double   d8_impedance_rel_err;      /* +0x18: |delta_lambda / lambda| (<= 1e-60) */
    double   d8_instanton_action_s;     /* +0x20: S_inst(g_relief) (>= 276.31) */
    double   d8_buchdahl_ratio;         /* +0x28: R / ((9/8) R_s) (must > 1.0 + eps_B_min) */
    double   d8_df_causal_ratio;        /* +0x30: tau_DF / tau_dyn (must < 1.0) */
    uint32_t cl7_crc32c;                /* +0x38: Castagnoli CRC-32C */
    uint32_t cl7_secded_ecc;            /* +0x3C: Hamming(72,64) SECDED */
} shbt_d8_topo_tlm_cl7_t;

typedef struct __attribute__((aligned(64))) shbt_universal_metric_aperture_v20_s {
    shbt_d6_spatial_cmd_cl0_t    d6_cmd;  /* +0x000..+0x03F (0x70011000) */
    shbt_d6_spatial_tlm_cl1_t    d6_tlm;  /* +0x040..+0x07F (0x70011040) */
    shbt_d7_gravitomag_cmd_cl2_t d7_cmd;  /* +0x080..+0x0BF (0x70011080) */
    shbt_d7_gravitomag_tlm_cl3_t d7_tlm;  /* +0x0C0..+0x0FF (0x700110C0) */
    shbt_dark_sense_cmd_cl4_t    ds_cmd;  /* +0x100..+0x13F (0x70011100) */
    shbt_dark_sense_tlm_cl5_t    ds_tlm;  /* +0x140..+0x17F (0x70011140) */
    shbt_d8_topo_cmd_cl6_t       d8_cmd;  /* +0x180..+0x1BF (0x70011180) */
    shbt_d8_topo_tlm_cl7_t       d8_tlm;  /* +0x1C0..+0x1FF (0x700111C0) */
} shbt_universal_metric_aperture_v20_t;

/* =========================================================================
 * Compile-Time C11 ABI Layout & Guard-Gap Verification (_Static_assert)
 * ========================================================================= */
_Static_assert(sizeof(shbt_swarm_mmio_v19_t)                == 1216UL, "v19.0 size drift");
_Static_assert(sizeof(shbt_universal_metric_summary_cl19_t) == 64UL,   "CL19 must be 64 B");
_Static_assert(sizeof(shbt_swarm_mmio_v20_t)                == 1280UL, "v20.0 must be 1,280 B (20 CL)");
_Static_assert(offsetof(shbt_swarm_mmio_v20_t, v19)         == 0UL,    "v19.0 must sit at offset 0");
_Static_assert(offsetof(shbt_swarm_mmio_v20_t, cl19)        == 1216UL, "CL19 must sit at +0x04C0");

_Static_assert(sizeof(shbt_d6_spatial_cmd_cl0_t)            == 64UL,   "AP CL0 must be 64 B");
_Static_assert(sizeof(shbt_d6_spatial_tlm_cl1_t)            == 64UL,   "AP CL1 must be 64 B");
_Static_assert(sizeof(shbt_d7_gravitomag_cmd_cl2_t)         == 64UL,   "AP CL2 must be 64 B");
_Static_assert(sizeof(shbt_d7_gravitomag_tlm_cl3_t)         == 64UL,   "AP CL3 must be 64 B");
_Static_assert(sizeof(shbt_dark_sense_cmd_cl4_t)            == 64UL,   "AP CL4 must be 64 B");
_Static_assert(sizeof(shbt_dark_sense_tlm_cl5_t)            == 64UL,   "AP CL5 must be 64 B");
_Static_assert(sizeof(shbt_d8_topo_cmd_cl6_t)               == 64UL,   "AP CL6 must be 64 B");
_Static_assert(sizeof(shbt_d8_topo_tlm_cl7_t)               == 64UL,   "AP CL7 must be 64 B");
_Static_assert(sizeof(shbt_universal_metric_aperture_v20_t) == 512UL,  "Aperture v20 must be 512 B (8 CL)");

_Static_assert(offsetof(shbt_universal_metric_summary_cl19_t, cl19_crc32c)     == 0x38UL, "CL19 CRC offset");
_Static_assert(offsetof(shbt_universal_metric_summary_cl19_t, cl19_secded_ecc) == 0x3CUL, "CL19 ECC offset");
_Static_assert(offsetof(shbt_d6_spatial_cmd_cl0_t, cl0_crc32c)                 == 0x38UL, "CL0 CRC offset");
_Static_assert(offsetof(shbt_d6_spatial_cmd_cl0_t, cl0_secded_ecc)             == 0x3CUL, "CL0 ECC offset");
_Static_assert(offsetof(shbt_d6_spatial_tlm_cl1_t, cl1_crc32c)                 == 0x38UL, "CL1 CRC offset");
_Static_assert(offsetof(shbt_d6_spatial_tlm_cl1_t, cl1_secded_ecc)             == 0x3CUL, "CL1 ECC offset");
_Static_assert(offsetof(shbt_d7_gravitomag_cmd_cl2_t, cl2_crc32c)              == 0x38UL, "CL2 CRC offset");
_Static_assert(offsetof(shbt_d7_gravitomag_cmd_cl2_t, cl2_secded_ecc)          == 0x3CUL, "CL2 ECC offset");
_Static_assert(offsetof(shbt_d7_gravitomag_tlm_cl3_t, cl3_crc32c)              == 0x38UL, "CL3 CRC offset");
_Static_assert(offsetof(shbt_d7_gravitomag_tlm_cl3_t, cl3_secded_ecc)          == 0x3CUL, "CL3 ECC offset");
_Static_assert(offsetof(shbt_dark_sense_cmd_cl4_t, cl4_crc32c)                 == 0x38UL, "CL4 CRC offset");
_Static_assert(offsetof(shbt_dark_sense_cmd_cl4_t, cl4_secded_ecc)             == 0x3CUL, "CL4 ECC offset");
_Static_assert(offsetof(shbt_dark_sense_tlm_cl5_t, cl5_crc32c)                 == 0x38UL, "CL5 CRC offset");
_Static_assert(offsetof(shbt_dark_sense_tlm_cl5_t, cl5_secded_ecc)             == 0x3CUL, "CL5 ECC offset");
_Static_assert(offsetof(shbt_d8_topo_cmd_cl6_t, cl6_crc32c)                    == 0x38UL, "CL6 CRC offset");
_Static_assert(offsetof(shbt_d8_topo_cmd_cl6_t, cl6_secded_ecc)                == 0x3CUL, "CL6 ECC offset");
_Static_assert(offsetof(shbt_d8_topo_tlm_cl7_t, cl7_crc32c)                    == 0x38UL, "CL7 CRC offset");
_Static_assert(offsetof(shbt_d8_topo_tlm_cl7_t, cl7_secded_ecc)                == 0x3CUL, "CL7 ECC offset");

_Static_assert((SHBT_UNIV_METRIC_APERTURE_BASE_ADDR + SHBT_UNIV_METRIC_APERTURE_SIZE_BYTES)
               == SHBT_V20_GUARD_GAP_START_ADDR, "Aperture end must align to guard gap start");
_Static_assert((SHBT_HYPERFRAME_SRAM_BASE_ADDR - SHBT_V20_GUARD_GAP_START_ADDR)
               == SHBT_V20_GUARD_GAP_BYTES, "Guard gap must be exact 60,928 B");

/* Validate ABI v20.0 CL19 Universal Metric Summary; returns fault bitmask (0 = clean). */
uint32_t shbt_v20_validate_cl19(const shbt_universal_metric_summary_cl19_t *cl19);

/* Validate ABI v20.0 Standalone 512 B Universal Metric Aperture; returns fault bitmask (0 = clean). */
uint32_t shbt_v20_validate_aperture(const shbt_universal_metric_aperture_v20_t *ap);

/* Encode Castagnoli CRC-32C (+0x38) and Hamming(72,64) SECDED (+0x3C) for a 64-byte ABI v20 CL. */
void shbt_v20_cl_crc32c_secded_encode(uint8_t cl64[64]);

#ifdef __cplusplus
}
#endif

#endif /* SHBT_SWARM_ABI_V20_H */
