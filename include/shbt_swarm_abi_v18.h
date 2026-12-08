/*
 * shbt_swarm_abi_v18.h
 * Release v10.100 / ABI v18.0 (0x00120312) Hardware MMIO & Physics-Closure Contract.
 * Preserves shbt_swarm_mmio_v17_t (1,088 B, CL0..CL16 @ 0x70000000..0x7000043F) and
 * standalone apertures 0x7000B000 (128 B), 0x7000C000 (128 B), 0x7000D000 (256 B),
 * and 0x7000E000 (256 B) byte-for-byte.
 * Appends CL17 Summary Line @ 0x70000440 (64 B -> 1,152 B / 18 CL master MMIO) and
 * the Physics-Closure & Multi-Domain Arbiter Aperture @ 0x7000F000 (256 B, magic 0x00120001),
 * preserving an exact 69,376-byte guard gap before Hyperframe SRAM @ 0x70020000.
 */

#ifndef SHBT_SWARM_ABI_V18_H
#define SHBT_SWARM_ABI_V18_H

#include <stdint.h>
#include <stddef.h>
#include <stdalign.h>
#include "shbt_swarm_abi_v17.h"

#ifdef __cplusplus
extern "C" {
#endif

#define SHBT_SWARM_ABI_V18_MAGIC          0x00120312U
#define SHBT_ABI_V18_MAGIC                SHBT_SWARM_ABI_V18_MAGIC
#define SHBT_CL17_SUMMARY_ADDR            0x70000440UL
#define SHBT_CLOSURE_APERTURE_ADDR        0x7000F000UL
#define SHBT_CLOSURE_APERTURE_MAGIC       0x00120001U
#define SHBT_HYPERFRAME_SRAM_ADDR         0x70020000UL

#define SHBT_V18_FLAG_CINF_KERNEL         (1U << 0)
#define SHBT_V18_FLAG_BALLAST_HOLD        (1U << 1)
#define SHBT_V18_FLAG_HYBRID_BL           (1U << 2)
#define SHBT_V18_FLAG_NHOM_1K             (1U << 3)
#define SHBT_V18_FLAG_MSF_LOCK            (1U << 4)
#define SHBT_V18_FLAG_BCH_CT              (1U << 5)

#define SHBT_V18_FAULT_SECDED_DED         (1U << 0)
#define SHBT_V18_FAULT_CRT_1LIMB_CONT     (1U << 1)
#define SHBT_V18_FAULT_BCH_RESIDUAL       (1U << 2)
#define SHBT_V18_FAULT_GW_ABORT           (1U << 3)
#define SHBT_V18_FAULT_BL_STOICH          (1U << 4)
#define SHBT_V18_FAULT_ZOELLY_UNSUPPORTED (1U << 5)
#define SHBT_V18_FAULT_MSF_TILT           (1U << 6)
#define SHBT_V18_FAULT_FRAMING_ARB        (1U << 7)

/* Additive Main Control Block CL17 (0x70000440..0x7000047F, 64 B) */
typedef struct __attribute__((aligned(64))) shbt_closure_summary_cl17_s {
    uint32_t magic;                      /* 0x00: 0x00120312 */
    uint32_t closure_flags;              /* 0x04: bit0=C_inf_c, bit1=ballast_hold, bit2=hybrid_BL, bit3=nhom_1k, bit4=msf_lock, bit5=bch_ct */
    uint64_t total_allocated_genus;      /* 0x08: g_tot across Domains 1..5 */
    uint64_t metric_hold_ballast_j;      /* 0x10: passive ballast energy (IEEE-754 f64 bits or scaled J) */
    uint32_t active_nhom_multiplicity;   /* 0x18: 1 (Mode A-Baseline) or 1000 (Mode A*) */
    uint32_t stoich_mode_and_eta_q16;    /* 0x1C: [31:24] 1=Hybrid, 2=Strict; [23:0] Q8.16 eta */
    double   kappa_ghy_w_per_mc;         /* 0x20: 2.871544e11 (B2) or 2.986758e11 (B1) */
    double   cech_tilt_margin_mps;       /* 0x28: c^2 / v_s alignment bound (m/s) */
    double   max_abort_gw_strain_log10;  /* 0x30: <= -120.0 */
    uint32_t fault_bits_v18;             /* 0x38: bit0..7 v18 closure faults */
    uint32_t secded_ecc_crc32;           /* 0x3C: Castagnoli CRC32C SECDED over 0x00..0x3B */
} shbt_closure_summary_cl17_t;

typedef shbt_closure_summary_cl17_t ShbtClosureSummaryCl17;

/* Unified Primary MMIO Region @ 0x70000000 (1,152 B = 18 cache lines) */
typedef struct __attribute__((aligned(64))) shbt_swarm_mmio_v18_s {
    shbt_swarm_mmio_v17_t         v17;   /* 0x0000..0x043F (1,088 B, CL0..CL16 verbatim) */
    shbt_closure_summary_cl17_t   cl17;  /* 0x0440..0x047F (64 B, v18 physics closure summary) */
} shbt_swarm_mmio_v18_t;

typedef shbt_swarm_mmio_v18_t ShbtSwarmMmioV18;

/* Additive Standalone Physics-Closure & Multi-Domain Arbiter Aperture (0x7000F000, 256 B = 4 CL) */
typedef struct __attribute__((aligned(64))) shbt_physics_closure_aperture_v18_s {
    /* CL0 (+0x00..+0x3F): Dark-BCR Algebra, 10-Limb CRT, BCH Counter-Term & Reactive Floor */
    uint32_t magic;                      /* 0x00: 0x00120001 */
    uint32_t abi_version;                /* 0x04: 0x00120312 */
    uint32_t crt_radix_limbs;            /* 0x08: 1 (lattice) or >=10 (continuous) */
    uint32_t grad_aware_genus_min;       /* 0x0C: >= 6 */
    double   bch_residual_after_ct;      /* 0x10: <= 1e-120 */
    double   virasoro_grad_weight_dh;    /* 0x18: Delta h_grad [nats] */
    double   reactive_kms_power_w;       /* 0x20: >= 26666.20 W at 436.69 Ebps (M=346) */
    double   recoil_momentum_power_w;    /* 0x28: F . v [W] */
    double   abort_ballast_gw_strain;    /* 0x30: <= 1e-120 */
    uint32_t bcr_closure_faults;         /* 0x38 */
    uint32_t cl0_secded_ecc;             /* 0x3C */
    /* CL1 (+0x40..+0x7F): Focused Supervoid Synthesis Closure */
    uint64_t g_hom_allocated;            /* 0x40: >= 38688 */
    double   rho_dm_canonical_kg_m3;     /* 0x48: 2.218542e-27 */
    double   brown_york_1au_flux_w_m2;   /* 0x50: 2.8374e8 W/m^2 */
    double   mdot_d2_stoich_kg_s;        /* 0x58: 3.322707e8 (Hybrid) or 1.931894e8 (Strict) */
    double   compact_kernel_alpha;       /* 0x60: 0.010 */
    double   zoelly_buckling_ratio;      /* 0x68: effective P_grav/P_cr after Domain 2 counter-g */
    double   cv_thermal_shock_dt_k;      /* 0x70: <= 2.802e-14 K (56Fe L=20) */
    uint32_t void_closure_flags;         /* 0x78 */
    uint32_t cl1_secded_ecc;             /* 0x7C */
    /* CL2 (+0x80..+0xBF): Dark-Warp & Courier Closure */
    double   kappa_ghy_coupling;         /* 0x80: 2.871544e11 (B2) or 2.986758e11 (B1) */
    double   kappa_wh_true_s_inv;        /* 0x88: 1.609772e5 s^-1 (true white horizon) */
    double   kp_zk_bcr_damping_s_inv;    /* 0x90: >= 2.9394e15 s^-1 */
    double   origin_tidal_rcap_max_m;    /* 0x98: 1.9173e-11 (KdV) or 4.4144 (Super-KdV p=4) */
    uint64_t active_nhom_fibers;         /* 0xA0: 1 or 1000 */
    double   v_pec_host_kms;             /* 0xA8: [0.0, 3000.0] km/s */
    double   dai_freed_eta_residual;     /* 0xB0: 0.0 */
    uint32_t warp_closure_flags;         /* 0xB8 */
    uint32_t cl2_secded_ecc;             /* 0xBC */
    /* CL3 (+0xC0..+0xFF): Unified Co-Inductive Multi-Domain Genus Arbiter */
    uint64_t g_domain1_matterfold;       /* 0xC0 */
    uint64_t g_domain2_ghostgrav;        /* 0xC8 */
    uint64_t g_domain3_warpsoliton;      /* 0xD0 */
    uint64_t g_domain4_crosslapse_void;  /* 0xD8 */
    uint64_t g_domain5_quine_comm;       /* 0xE0 */
    uint64_t crt_bank_high_watermark;    /* 0xE8: ceil(g_tot / 2901360) */
    double   additive_framing_defect;    /* 0xF0: 0.0 */
    uint32_t arbiter_status_flags;       /* 0xF8 */
    uint32_t cl3_secded_ecc;             /* 0xFC */
} shbt_physics_closure_aperture_v18_t;

typedef shbt_physics_closure_aperture_v18_t ShbtPhysicsClosureApertureV18;

_Static_assert(sizeof(shbt_swarm_mmio_v17_t) == 1088U, "v17 base must remain 1,088 B");
_Static_assert(sizeof(shbt_closure_summary_cl17_t) == 64U, "CL17 must be exactly 64 bytes");
_Static_assert(alignof(shbt_closure_summary_cl17_t) == 64U, "CL17 must be 64-byte aligned");
_Static_assert(offsetof(shbt_closure_summary_cl17_t, secded_ecc_crc32) == 0x3CU, "CL17 ECC offset mismatch");
_Static_assert(sizeof(shbt_swarm_mmio_v18_t) == 1152U, "MMIO v18.0 must be 1,152 B (18 CL)");
_Static_assert(alignof(shbt_swarm_mmio_v18_t) == 64U, "MMIO v18.0 must be 64-byte aligned");
_Static_assert(offsetof(shbt_swarm_mmio_v18_t, cl17) == 0x0440U, "CL17 offset mismatch");
_Static_assert(sizeof(shbt_physics_closure_aperture_v18_t) == 256U, "Aperture 0x7000F000 must be 256 bytes");
_Static_assert(alignof(shbt_physics_closure_aperture_v18_t) == 64U, "Aperture 0x7000F000 must be 64-byte aligned");
_Static_assert(offsetof(shbt_physics_closure_aperture_v18_t, cl0_secded_ecc) == 0x3CU, "CL0 ECC offset");
_Static_assert(offsetof(shbt_physics_closure_aperture_v18_t, cl1_secded_ecc) == 0x7CU, "CL1 ECC offset");
_Static_assert(offsetof(shbt_physics_closure_aperture_v18_t, cl2_secded_ecc) == 0xBCU, "CL2 ECC offset");
_Static_assert(offsetof(shbt_physics_closure_aperture_v18_t, cl3_secded_ecc) == 0xFCU, "CL3 ECC offset");
_Static_assert(
    (SHBT_HYPERFRAME_SRAM_ADDR - (SHBT_CLOSURE_APERTURE_ADDR + sizeof(shbt_physics_closure_aperture_v18_t))) == 69376UL,
    "Guard gap before 0x70020000 must be exactly 69,376 bytes"
);

/* Encode 32-bit Castagnoli CRC-32C SECDED word at byte offsets [60..63] of a 64-byte cache line. */
void shbt_v18_cl_crc32c_secded_encode(uint8_t line[64]);

/* Scrub a 64-byte cache line via CRC-32C SECDED (d_min >= 6 over 512 bits):
 * returns 0=clean, 1=single-bit corrected, 2=multi-bit fault detected. */
int shbt_v18_cl_crc32c_secded_scrub(uint8_t line[64], int *corrected_bit);

/* Validate ABI v18.0 CL17 summary block integrity & closure bounds; returns fault bitmask (0 = clean). */
uint32_t shbt_v18_validate_cl17(const shbt_closure_summary_cl17_t *cl17);

/* Validate ABI v18.0 Physics-Closure & Multi-Domain Arbiter aperture; returns fault bitmask (0 = clean). */
uint32_t shbt_v18_validate_closure_aperture(const shbt_physics_closure_aperture_v18_t *ap);

#ifdef __cplusplus
}
#endif

#endif /* SHBT_SWARM_ABI_V18_H */
