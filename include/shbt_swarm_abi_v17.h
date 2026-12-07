/*
 * shbt_swarm_abi_v17.h
 * Release v10.000 / ABI v17.0 (0x00110312) Hardware MMIO & Dual Aperture Contract.
 * Phase 6.3: Focused Supervoid Matter Synthesis (CL15 @ 0x700003C0, Aperture @ 0x7000D000).
 * Phase 6.4: Universal Pure-Dark Boundary Character Manipulator (CL16 @ 0x70000400, Aperture @ 0x7000E000).
 * Backward Compatibility: Preserves shbt_swarm_mmio_v16_t (960 B, CL0..CL14),
 * 0x7000B000 (128 B), and 0x7000C000 (128 B) byte-for-byte.
 */

#ifndef SHBT_SWARM_ABI_V17_H
#define SHBT_SWARM_ABI_V17_H

#include <stdint.h>
#include <stddef.h>
#include <stdalign.h>
#include "shbt_zpe_warp_abi.h"

#ifdef __cplusplus
extern "C" {
#endif

#define SHBT_SWARM_ABI_V17_MAGIC           0x00110312U
#define SHBT_SWARM_SUPERVOID_AP_BASE       0x7000D000UL
#define SHBT_SWARM_SUPERVOID_AP_MAGIC      0x00110001U
#define SHBT_SWARM_DARK_BCR_AP_BASE        0x7000E000UL
#define SHBT_SWARM_DARK_BCR_AP_MAGIC       0x00110002U
#define SHBT_SWARM_HYPERFRAME_SRAM_BASE    0x70020000UL
#define SHBT_SWARM_CONSTELLATION_MAX_CONES 2297906U
#define SHBT_SWARM_G_HOM_MIN               38688ULL
#define SHBT_SWARM_G_POLYTOPE_MIN          6ULL
#define SHBT_SWARM_KZ_KAPPA_LOCK           320U
#define SHBT_SWARM_WARP_CFL_Q32            0x18F10838U
#define SHBT_SWARM_BUCHDAHL_MAX_Q32        0xE38E38E4U
#define SHBT_SWARM_FR_RATIO_LIMIT_Q16      0x00010000U
#define SHBT_SWARM_DELTA_DM_CRIT_Q24       (-16660323)
#define SHBT_SWARM_THETA_CORE_Q30          0x6487ED51U

/* Extended 64-bit Fault Bitmask Codes (CL15 +0x30 and 0x7000E000 CL3 +0x30) */
#define SHBT_SWARM_FAULT_SV_CARDY_STARVATION  (1ULL << 0)  /* 0x0001: delta_DM < -0.993033 & g < 38688 */
#define SHBT_SWARM_FAULT_SV_HOMOLOGY_UNLOCK   (1ULL << 1)  /* 0x0002: Poincare-dual cycle anchor loss */
#define SHBT_SWARM_FAULT_SV_FR_QI_BREACH      (1ULL << 2)  /* 0x0004: |rho_wall| >= |rho_QI| */
#define SHBT_SWARM_FAULT_SV_BUCHDAHL_COLLAPSE (1ULL << 3)  /* 0x0008: R <= (9/8) R_S compactness risk */
#define SHBT_SWARM_FAULT_SV_BOUSSO_CONGESTION (1ULL << 4)  /* 0x0010: zeta_congestion >= 1e-6 */
#define SHBT_SWARM_FAULT_SV_REEB_WOLF_THERMAL (1ULL << 5)  /* 0x0020: T_lattice > 35.0 K or shunt fail */
#define SHBT_SWARM_FAULT_SV_ADM_BML_DRIFT     (1ULL << 6)  /* 0x0040: Delta M_ADM != 0 or Delta(B-L) != 0 */
#define SHBT_SWARM_FAULT_SV_GENUS_EXHAUSTION  (1ULL << 7)  /* 0x0080: g_req > g_alloc */
#define SHBT_SWARM_FAULT_BCR_CRT_OVERFLOW     (1ULL << 8)  /* 0x0100: CRT lane >= modulus or conflation */
#define SHBT_SWARM_FAULT_BCR_KZ_CURVATURE     (1ULL << 9)  /* 0x0200: ||F_KZ|| > 0 flatness breach */
#define SHBT_SWARM_FAULT_BCR_PSEUDO_ANOSOV    (1ULL << 10) /* 0x0400: rho_spec(T_partial) > 1.0 */
#define SHBT_SWARM_FAULT_BCR_FRAMING_DEFECT   (1ULL << 11) /* 0x0800: Delta_fr != 0 or |dh| > g*C_braid */
#define SHBT_SWARM_FAULT_BCR_SEMICAUSAL_LOCK  (1ULL << 12) /* 0x1000: spacelike commutator != 0 */
#define SHBT_SWARM_FAULT_BCR_ISRAEL_STRESS    (1ULL << 13) /* 0x2000: sigma_Israel != 0 or |beta|^2 > 1e-120 */
#define SHBT_SWARM_FAULT_BCR_NILPOTENT_ABORT  (1ULL << 14) /* 0x4000: (UM)^2 == 0 abort active */
#define SHBT_SWARM_FAULT_BCR_SECDED_DED       (1ULL << 15) /* 0x8000: Hamming(72,64) double-bit error */

/* Primary Control Block CL15 @ 0x700003C0 (64 bytes exact, zero compiler padding) */
typedef struct __attribute__((aligned(64))) shbt_swarm_cl15_supervoid_s {
    uint32_t sv_mode_flags;       /* +0x00: [2:0] mode, [3] hom_lock, [4] single_pass, [7:5] phase */
    uint32_t sv_bank_count_ext;   /* +0x04: CRT banks (1 to 255 single, >255 constellation) */
    uint64_t sv_genus_alloc;      /* +0x08: allocated symplectic genus g_alloc */
    uint64_t sv_mdot_g_per_s;     /* +0x10: commanded unfolding mass flux (g/s; bit[8] scales kg/s) */
    int32_t  sv_delta_dm_q24;     /* +0x18: signed Q8.24 local overdensity (-0.995 = 0xFF0147AE) */
    uint32_t sv_fracton_layers;   /* +0x1C: Sp(2g,Z) fracton shield depth L_shield (nom 20) */
    uint32_t sv_compactness_q32;  /* +0x20: Q0.32 Buchdahl chi_BH = R_S/R (max 0xE38E38E4) */
    uint32_t sv_fr_ratio_q16;     /* +0x24: Q16.16 |rho_wall|/|rho_QI| (D2 = 0x9DB2; max 0x10000) */
    uint64_t sv_reeb_wolf_mk_q16; /* +0x28: Q48.16 thermal headroom (T_limit - T_lattice) in mK */
    uint64_t sv_fault_mask_ext;   /* +0x30: latched Supervoid + Dark-BCR extended fault bits */
    uint64_t sv_secded_ecc;       /* +0x38: 7x Hamming(72,64) bytes + header parity byte */
} shbt_swarm_cl15_supervoid_t;

/* Primary Control Block CL16 @ 0x70000400 (64 bytes exact, zero compiler padding) */
typedef struct __attribute__((aligned(64))) shbt_swarm_cl16_dark_bcr_s {
    uint32_t bcr_ctrl_flags;      /* +0x00: [4:0] 5-domain mask, [5] tier_a, [6] tier_b, [7] goi_arm */
    uint32_t bcr_active_domain;   /* +0x04: 0=Idle,1=Matter,2=Ghost,3=Warp,4=Lapse,5=Quine */
    uint32_t bcr_crt_prim_val;    /* +0x08: primary lift state mod 2,901,360 */
    uint32_t bcr_crt_cond_val;    /* +0x0C: conductor ring state mod 362,670 */
    uint32_t bcr_theta_core_q30;  /* +0x10: Q2.30 core angle (pi/2 = 0x6487ED51) */
    uint32_t bcr_theta_tgt_q30;   /* +0x14: Q2.30 target boundary angle */
    uint64_t bcr_kz_tick_counter; /* +0x18: monotonic 17.010000 as flat-KZ tick counter */
    int64_t  bcr_cocycle_t_q32;   /* +0x20: signed Q31.32 Connes Radon-Nikodym flow parameter */
    uint64_t bcr_spec_rad_q32;    /* +0x28: Q32.32 rho_spec(T_partial) (locked 0x100000000) */
    uint64_t bcr_abort_count;     /* +0x30: [31:0] nilpotent abort count, [63:32] last fault ID */
    uint64_t bcr_secded_ecc;      /* +0x38: 7x Hamming(72,64) bytes + header parity byte */
} shbt_swarm_cl16_dark_bcr_t;

/* Unified Primary MMIO Region @ 0x70000000 (1,088 B = 17 cache lines) */
typedef struct __attribute__((aligned(64))) shbt_swarm_mmio_v17_s {
    shbt_swarm_mmio_v16_t       v16_base; /* 0x0000..0x03BF (960 B, CL0..CL14 verbatim) */
    shbt_swarm_cl15_supervoid_t cl15;     /* 0x03C0..0x03FF (64 B, Supervoid summary) */
    shbt_swarm_cl16_dark_bcr_t  cl16;     /* 0x0400..0x043F (64 B, Dark-BCR summary) */
} shbt_swarm_mmio_v17_t;

/* Dedicated Supervoid Foundry Aperture @ 0x7000D000 (256 bytes / 4 CL exact) */
typedef struct __attribute__((aligned(64))) shbt_supervoid_foundry_aperture_s {
    /* CL0 (+0x00 through +0x3F) */
    uint32_t magic_version;           /* 0x00110001 */
    uint32_t status_flags;
    uint32_t constellation_nodes;     /* N_F (1 to 2,297,906) */
    uint32_t mera_depth_L;            /* Adaptive TTN-MERA depth (94 to 169) */
    uint64_t target_mass_kg_mant;     /* Mantissa in grams */
    int32_t  target_mass_kg_exp;      /* Base-10 exponent */
    uint32_t space_group_id;          /* 1 to 230 crystal, 0 amorphous/bio */
    uint64_t synthesized_mass_lo;
    uint64_t synthesized_mass_hi;
    uint64_t genus_hom_alloc;
    uint64_t ecc_cl0;
    /* CL1 (+0x40 through +0x7F) */
    uint64_t p_ch1_mw_lo;
    uint64_t p_ch2_mw_lo;
    uint64_t p_ch3_mw_lo;
    uint64_t p_total_yw_q32;
    uint64_t rho_dm_eff_q48;          /* Ratio rho_DM_eff / rho_DM_0 in Q16.48 */
    int32_t  dh_vis_num;
    uint32_t dh_vis_den;
    int32_t  dh_braid_num;
    uint32_t dh_braid_den;
    uint64_t ecc_cl1;
    /* CL2 (+0x80 through +0xBF) */
    uint64_t dH_chem_kj_kg;
    uint64_t dS_rw_j_kgk;
    uint32_t t_lattice_mk;
    uint32_t t_peak_crys_mk;
    int32_t  f_sensible_log10_q16;
    uint32_t p_brem_nw;               /* Must remain 0 */
    uint64_t rho_disloc_inv_cm2;      /* Must remain 0 */
    int32_t  ccz4_theta_log10_q16;    /* Must remain <= -19 << 16 */
    int32_t  zeta_cong_log10_q16;     /* Must remain <= -6 << 16 */
    uint64_t von_mises_npa;
    uint64_t ecc_cl2;
    /* CL3 (+0xC0 through +0xFF) */
    int64_t  fr_margin_fj_m3_q16;     /* Signed fJ/m^3 in Q48.16; must stay > 0 */
    int32_t  gh_screen_frac_log10_q16;
    int32_t  wall_depl_log10_q16;
    int32_t  bousso_margin_log10_q16;
    uint32_t r_phys_mm;
    uint64_t r_schwarzschild_fm;
    uint32_t lightcone_causal_ok;     /* 1 = verified J^-(A) support & B -/-> A */
    uint32_t adm_delta_m_q32;         /* Must remain 0 */
    int64_t  b_minus_l_delta;         /* Must remain 0 */
    uint64_t reserved_zero;
    uint64_t ecc_cl3;
} shbt_supervoid_foundry_aperture_t;

/* Dedicated Universal Dark-BCR Aperture @ 0x7000E000 (256 bytes / 4 CL exact) */
typedef struct __attribute__((aligned(64))) shbt_dark_bcr_aperture_s {
    /* CL0 (+0x00 through +0x3F) */
    uint32_t magic_version;           /* 0x00110002 */
    uint32_t ctrl_mode_flags;
    uint32_t domain_select;
    uint32_t tier_failover_state;
    uint16_t crt_cond_lanes[6];
    uint32_t crt_cond_pad;
    uint16_t crt_prim_lanes[6];
    uint32_t crt_prim_pad;
    uint64_t galois_norm_check;       /* Must equal 1 on cyclotomic torus */
    uint64_t ecc_cl0;
    /* CL1 (+0x40 through +0x7F) */
    uint32_t kz_kappa_level;          /* Locked 320 */
    uint32_t kz_curv_norm_q32;        /* Must remain 0 */
    int64_t  framing_defect_q32;      /* Must remain 0 */
    uint64_t braid_channels_124g;
    uint64_t dh_vis_q32_32;
    int64_t  dh_braid_q32_32;
    int64_t  cocycle_t_q31_32;
    int64_t  voa_entropy_delta_q32;   /* Must remain 0 */
    uint64_t ecc_cl1;
    /* CL2 (+0x80 through +0xBF) */
    uint64_t ghost_delta_n_bits_lo;
    uint64_t ghost_delta_n_bits_hi;
    uint32_t ghost_target_accel_ug;
    uint32_t ghost_coriolis_q32;      /* Must remain 0 */
    uint64_t warp_vs_c_q16;
    uint64_t warp_delta_wall_mm;
    uint32_t warp_cfl_q32;            /* Locked 0x18F10838 (0.097428) */
    int32_t  lapse_delta_alpha_log10_q16;
    uint64_t israel_sigma_q32;        /* Must remain 0 */
    uint64_t ecc_cl2;
    /* CL3 (+0xC0 through +0xFF) */
    uint64_t quine_ribbon_id;
    uint32_t quine_imprint_ticks;     /* Locked 1 */
    uint32_t quine_cyc_err_q32;       /* Must remain 0 */
    uint32_t stinespring_theta_core_q30;
    uint32_t stinespring_theta_iface_q30;
    uint64_t semicausal_comm_norm_q32; /* Must remain 0 */
    uint64_t q_int_dark_zj_bit;        /* Must remain 0 */
    uint64_t nilpotent_um2_norm_q32;   /* Must remain 0 */
    uint64_t fault_latched_mask;
    uint64_t ecc_cl3;
} shbt_dark_bcr_aperture_t;

_Static_assert(sizeof(shbt_swarm_cl15_supervoid_t) == 64U, "CL15 must be 64 B");
_Static_assert(alignof(shbt_swarm_cl15_supervoid_t) == 64U, "CL15 must be 64 B aligned");
_Static_assert(offsetof(shbt_swarm_cl15_supervoid_t, sv_secded_ecc) == 0x38U, "CL15 ECC offset mismatch");
_Static_assert(sizeof(shbt_swarm_cl16_dark_bcr_t) == 64U, "CL16 must be 64 B");
_Static_assert(alignof(shbt_swarm_cl16_dark_bcr_t) == 64U, "CL16 must be 64 B aligned");
_Static_assert(offsetof(shbt_swarm_cl16_dark_bcr_t, bcr_secded_ecc) == 0x38U, "CL16 ECC offset mismatch");
_Static_assert(sizeof(shbt_swarm_mmio_v17_t) == 1088U, "MMIO v17.0 must be 1088 B (17 CL)");
_Static_assert(offsetof(shbt_swarm_mmio_v17_t, v16_base) == 0x0000U, "v16_base offset mismatch");
_Static_assert(offsetof(shbt_swarm_mmio_v17_t, cl15) == 0x03C0U, "CL15 offset mismatch");
_Static_assert(offsetof(shbt_swarm_mmio_v17_t, cl16) == 0x0400U, "CL16 offset mismatch");
_Static_assert(sizeof(shbt_supervoid_foundry_aperture_t) == 256U, "0x7000D000 must be 256 B");
_Static_assert(offsetof(shbt_supervoid_foundry_aperture_t, ecc_cl0) == 0x38U, "SV CL0 ECC mismatch");
_Static_assert(offsetof(shbt_supervoid_foundry_aperture_t, ecc_cl1) == 0x78U, "SV CL1 ECC mismatch");
_Static_assert(offsetof(shbt_supervoid_foundry_aperture_t, ecc_cl2) == 0xB8U, "SV CL2 ECC mismatch");
_Static_assert(offsetof(shbt_supervoid_foundry_aperture_t, ecc_cl3) == 0xF8U, "SV CL3 ECC mismatch");
_Static_assert(sizeof(shbt_dark_bcr_aperture_t) == 256U, "0x7000E000 must be 256 B");
_Static_assert(offsetof(shbt_dark_bcr_aperture_t, ecc_cl0) == 0x38U, "BCR CL0 ECC mismatch");
_Static_assert(offsetof(shbt_dark_bcr_aperture_t, ecc_cl1) == 0x78U, "BCR CL1 ECC mismatch");
_Static_assert(offsetof(shbt_dark_bcr_aperture_t, ecc_cl2) == 0xB8U, "BCR CL2 ECC mismatch");
_Static_assert(offsetof(shbt_dark_bcr_aperture_t, ecc_cl3) == 0xF8U, "BCR CL3 ECC mismatch");
_Static_assert(
    (SHBT_SWARM_HYPERFRAME_SRAM_BASE - (SHBT_SWARM_DARK_BCR_AP_BASE + sizeof(shbt_dark_bcr_aperture_t))) == 73472UL,
    "Guard gap before 0x70020000 hyperframe SRAM must be 73,472 B"
);

/* Compute per-cache-line Hamming(72,64) SECDED bytes [0..6] + XOR check byte [7] into words[7]. */
void shbt_v17_cl_secded_encode(uint64_t words[8]);

/* Scrub a 64 B cache line (words[0..7]): returns 0=clean, 1=single-bit corrected, 2=DED double-bit fault. */
int shbt_v17_cl_secded_scrub(uint64_t words[8], int *corrected_bit);

/* Validate Supervoid Foundry aperture invariants & per-CL SECDED integrity; returns 64-bit fault mask. */
uint64_t shbt_supervoid_validate_aperture(const shbt_supervoid_foundry_aperture_t *ap);

/* Validate Universal Dark-BCR aperture invariants & per-CL SECDED integrity; returns 64-bit fault mask. */
uint64_t shbt_dark_bcr_validate_aperture(const shbt_dark_bcr_aperture_t *ap);

#ifdef __cplusplus
}
#endif

#endif /* SHBT_SWARM_ABI_V17_H */
