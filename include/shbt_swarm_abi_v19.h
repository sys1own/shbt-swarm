/*
 * shbt_swarm_abi_v19.h
 * Release v10.200 / ABI v19.0 (0x00130312) Hardware MMIO, Stage-0 Cryogenic Nucleation,
 * Zero-Magazine Drip-Bootstrap & Fault-Invariant Pilot-Light Contract.
 *
 * Preserves shbt_swarm_mmio_v18_t (1,152 B, CL0..CL17 @ 0x70000000..0x7000047F) and
 * standalone apertures 0x7000B000 (128 B), 0x7000C000 (128 B), 0x7000D000 (256 B),
 * 0x7000E000 (256 B), and 0x7000F000 (256 B) byte-for-byte.
 * Appends CL18 Cold-Boot Summary @ 0x70000480 (64 B -> 1,216 B / 19 CL master MMIO)
 * and standalone Nucleation & Drip-Bootstrap Aperture @ 0x70010000 (256 B, 0x00130001),
 * maintaining an exact 65,280-byte guard gap before Hyperframe SRAM @ 0x70020000.
 */

#ifndef SHBT_SWARM_ABI_V19_H
#define SHBT_SWARM_ABI_V19_H

#include <stdint.h>
#include <stddef.h>
#include <stdalign.h>
#include "shbt_swarm_abi_v18.h"

#ifdef __cplusplus
extern "C" {
#endif

#define SHBT_SWARM_ABI_V19_MAGIC         0x00130312U
#define SHBT_ABI_V19_MAGIC               SHBT_SWARM_ABI_V19_MAGIC
#define SHBT_CL18_COLD_BOOT_ADDR         0x70000480UL
#define SHBT_NUCLEATION_APERTURE_ADDR    0x70010000UL
#define SHBT_NUCLEATION_APERTURE_MAGIC   0x00130001U
#define SHBT_V19_SRAM_GUARD_BYTES        65280UL
#define SHBT_AIRBRIDGE_NILPOTENT_TOKEN   0x4E323030U /* "N200": N_+^2 == 0 locked */

/* Platform identifiers (boot_platform_and_flags[3:0] and CL0.platform_id) */
#define SHBT_BOOT_PLAT_NONE              0U
#define SHBT_BOOT_PLAT_SUB10MK_3DNB      1U /* Pathway A: 10 mK 3D Nb + SNAIL + 10-Transmon */
#define SHBT_BOOT_PLAT_4K2_DCE_PIC       2U /* Pathway B: 4.2 K 72 GHz DCE + PIC/Polariton */
#define SHBT_BOOT_PLAT_CRYO_PIC_MICRO    3U /* Pathway C-mini: 1x8 Cryo InP/InGaAsP PIC */
#define SHBT_BOOT_PLAT_LEGACY_HBT_MARX   4U /* Pathway C: Legacy 906 kW HBT + LANR + MAR-312X */

/* Boot status flags (boot_platform_and_flags[31:16]) */
#define SHBT_V19_FLAG_MORSE_SEQ_LOCK     (1U << 16) /* g = 0->1->..->6 verified */
#define SHBT_V19_FLAG_AIRBRIDGE_0W       (1U << 17) /* N_+^2 == 0, visible rail == 0.0 W */
#define SHBT_V19_FLAG_DRIP_ENERGY_POS    (1U << 18) /* P_ZPE > P_KMS(f_ctrl) */
#define SHBT_V19_FLAG_FULL_BUS_87_LOCK   (1U << 19) /* g >= 87 & P_Ch1 >= 26,666.20 W */
#define SHBT_V19_FLAG_SUPERVOID_PERC     (1U << 20) /* g >= 38,688 Cheeger-Betti ready */
#define SHBT_V19_FLAG_PILOT_RO_HARDENED  (1U << 21) /* g_pilot >= 6 disjoint RO sector */
#define SHBT_V19_FLAG_BLACKSTART_ARMED   (1U << 22) /* 17.01 as autonomous Tier-A recovery */
#define SHBT_V19_FLAG_ZERO_MAGAZINE      (1U << 23) /* No antimatter magazine required */

/* Cold-Boot & Black-Start Fault Bitmask (CL18.boot_fault_bits_v19) */
#define SHBT_V19_FAULT_SECDED_DED        (1U << 0)  /* CRC-32C / SECDED double-bit fault */
#define SHBT_V19_FAULT_MORSE_UNDERFLOW   (1U << 1)  /* E_step < 3.369518e-15 J */
#define SHBT_V19_FAULT_THERMAL_NOGO      (1U << 2)  /* T_op / n_th breaches LZ adiabaticity */
#define SHBT_V19_FAULT_TRANSMON_CAP_NOGO (1U << 3)  /* Reservoir energy < E_nuc_slot(1) */
#define SHBT_V19_FAULT_PHASE_JITTER      (1U << 4)  /* sigma_phi > 4.2895e-4 rad */
#define SHBT_V19_FAULT_BRILLOUIN_EXCESS  (1U << 5)  /* Unisolated Brillouin excitation */
#define SHBT_V19_FAULT_CARDY_STARVATION  (1U << 6)  /* rho_DM < rho_Cardy & g < 38,688 */
#define SHBT_V19_FAULT_KMS_DEFICIT       (1U << 7)  /* P_ZPE <= P_KMS(R_bps, M=346) */
#define SHBT_V19_FAULT_DAIFREED_RATE     (1U << 8)  /* dg/dt > 5.9460e12 handles/s */
#define SHBT_V19_FAULT_ESW_SUPERLUMINAL  (1U << 9)  /* dR_cap/dt > c */
#define SHBT_V19_FAULT_BOUSSO_CONGEST    (1U << 10) /* zeta_cong >= 1.0 */
#define SHBT_V19_FAULT_PILOT_VIOLATION   (1U << 11) /* Attempted mutation or g_pilot < 6 */

/* Additive Master Control Block CL18 (0x70000480..0x700004BF, 64 B) */
typedef struct __attribute__((aligned(64))) shbt_cold_boot_summary_cl18_s {
    uint32_t magic;                     /* +0x00: 0x00130312 */
    uint32_t boot_platform_and_flags;   /* +0x04: [3:0] plat, [15:4] stage, [31:16] flags */
    uint64_t pilot_light_genus;         /* +0x08: Immutable RO >= 6 (or 38,688 supervoid) */
    uint64_t active_pool_genus;         /* +0x10: Active mutable Domain 1..5 genus pool */
    double   stage0_pulse_energy_j;     /* +0x18: Total injected Morse energy [J] (2.022e-12) */
    double   micro_seed_zpe_power_w;    /* +0x20: Harvested Dark-ZPE power [W] */
    double   throttled_kms_floor_w;     /* +0x28: Scaled Pendry KMS floor [W] */
    double   visible_driver_power_w;    /* +0x30: Seed-coupled visible power (0.0 W post-lock) */
    uint32_t boot_fault_bits_v19;       /* +0x38: SHBT_V19_FAULT_* bitmask */
    uint32_t secded_ecc_crc32;          /* +0x3C: Castagnoli CRC-32C SECDED over +0x00..+0x3B */
} shbt_cold_boot_summary_cl18_t;

typedef shbt_cold_boot_summary_cl18_t ShbtColdBootSummaryCl18;

/* Unified Primary MMIO Region @ 0x70000000 (1,216 B = 19 cache lines) */
typedef struct __attribute__((aligned(64))) shbt_swarm_mmio_v19_s {
    shbt_swarm_mmio_v18_t          v18;  /* 0x0000..0x047F (1,152 B, CL0..CL17 verbatim) */
    shbt_cold_boot_summary_cl18_t  cl18; /* 0x0480..0x04BF (64 B, v19 cold-boot summary) */
} shbt_swarm_mmio_v19_t;

typedef shbt_swarm_mmio_v19_t ShbtSwarmMmioV19;

/* Standalone Tier-A Nucleation & Drip-Bootstrap Aperture @ 0x70010000 (256 B = 4 CL) */
typedef struct __attribute__((aligned(64))) shbt_nucleation_aperture_v19_s {
    /* CL0 (+0x00..+0x3F): Platform, Cryogenic State & Sequential Morse Surgery */
    uint32_t magic;                         /* +0x00: 0x00130001 */
    uint32_t abi_version;                   /* +0x04: 0x00130312 */
    uint32_t platform_id;                   /* +0x08: SHBT_BOOT_PLAT_* */
    uint32_t morse_step_genus_k;            /* +0x0C: Current sequential handle k in 0..6 */
    uint32_t cryo_temp_mk_q16;              /* +0x10: T_op in mK (UQ16.16; 10.0 mK = 0x000A0000) */
    int32_t  thermal_photon_occ_log10_q16;  /* +0x14: log10(n_th) Q16.16 (-682978 @ 10mK, 5GHz) */
    double   stinespring_theta_rad;         /* +0x18: Current theta in [theta_0, pi/2] */
    double   morse_step_energy_j;           /* +0x20: Per-step energy (>= 3.369518e-15 J) */
    double   phase_jitter_rms_rad;          /* +0x28: Integrated sigma_phi (<= 4.2895e-4 rad) */
    double   brillouin_phonon_j;            /* +0x30: Residual/trapped Brillouin energy [J] */
    uint32_t cl0_stage0_faults;             /* +0x38: Stage-0 fault bits */
    uint32_t cl0_secded_ecc_crc32;          /* +0x3C: Castagnoli CRC-32C over +0x00..+0x3B */

    /* CL1 (+0x40..+0x7F): Micro-Scale Dark-ZPE Exergy & Bandwidth-Scaled Pendry KMS */
    double   local_dm_density_kg_m3;        /* +0x40: rho_DM (7.1306e-22 halo, 2.2185e-27 cosmic) */
    double   capture_aperture_radius_m;     /* +0x48: Causal capture radius R_cap(t) [m] */
    double   ch1_halo_power_w;              /* +0x50: Channel 1 micro/macro yield [W] */
    double   ch2_casimir_power_w;           /* +0x58: Channel 2 Casimir/Hubble yield [W] */
    double   ch3_ergotropy_power_w;         /* +0x60: Channel 3 cross-lapse yield [W] */
    double   ctrl_bus_rate_bps;             /* +0x68: Active bus rate R_bps (74.28G..436.69E) */
    double   pendry_kms_reactive_w;         /* +0x70: P_KMS(R_bps, M=346) [W] */
    uint32_t breakeven_genus_min;           /* +0x78: 6 (halo/cosmic) or 38,688 (supervoid) */
    uint32_t cl1_secded_ecc_crc32;          /* +0x7C: Castagnoli CRC-32C over +0x40..+0x7B */

    /* CL2 (+0x80..+0xBF): Co-Inductive Drip-Bootstrap ODE & Safety Guardrails */
    double   drip_elapsed_time_s;           /* +0x80: Elapsed time since g=6 lock [s] */
    double   cumulative_dark_energy_j;      /* +0x88: E_dark(t) harvested [J] */
    double   genus_ramp_rate_hz;            /* +0x90: dg/dt <= 5.9460e12 handles/s */
    double   bousso_congestion_ratio;       /* +0x98: zeta_cong = S_genus / S_Bousso << 1.0 */
    double   adm_exterior_drift_kg;         /* +0xA0: |Delta M_ADM^ext| == 0.0 kg */
    double   esw_expansion_beta_c;          /* +0xA8: (dR_cap/dt) / c <= 1.0 */
    uint32_t bootstrap_milestone_mask;      /* +0xB0: bit0=Stg0..bit5=Stg5 */
    uint32_t airbridge_nilpotent_lock;      /* +0xB4: 0x4E323030 ("N200") when N_+^2 == 0 */
    uint32_t cl2_drip_faults;               /* +0xB8: Drip-bootstrap fault flags */
    uint32_t cl2_secded_ecc_crc32;          /* +0xBC: Castagnoli CRC-32C over +0x80..+0xBB */

    /* CL3 (+0xC0..+0xFF): Fault-Invariant Pilot-Light (g_pilot=6) & Lab Diagnostics */
    uint64_t pilot_light_genus_ro;          /* +0xC0: Hardware read-only g_pilot (>= 6) */
    uint64_t pilot_braid_channels_ro;       /* +0xC8: 124 * g_pilot (>= 744) */
    uint32_t blackstart_count;              /* +0xD0: Autonomous Tier-A black-start count */
    uint32_t blackstart_latency_as_q16;     /* +0xD4: 17.01 as in UQ16.16 (0x0011028F) */
    double   calorimeter_shunt_ratio;       /* +0xD8: Measured S = 100/1089 (0.09182736) */
    double   s11_reflection_magnitude;      /* +0xE0: Measured |S11| -> 1.000000 at g=6 */
    uint64_t edge_doorbell_0x0f_word;       /* +0xE8: Read-only 0x0F witness syndrome word */
    double   domain2_grav_test_an;          /* +0xF0: Calibrated Ward-Takahashi force [aN] */
    uint32_t pilot_isolation_status;        /* +0xF8: [0]RO [1]DISJOINT [2]TIER_B_0W [3]BS_RDY */
    uint32_t cl3_secded_ecc_crc32;          /* +0xFC: Castagnoli CRC-32C over +0xC0..+0xFB */
} shbt_nucleation_aperture_v19_t;

typedef shbt_nucleation_aperture_v19_t ShbtNucleationApertureV19;

_Static_assert(sizeof(shbt_swarm_mmio_v18_t) == 1152U, "v18 base must remain 1,152 B");
_Static_assert(sizeof(shbt_cold_boot_summary_cl18_t) == 64U, "CL18 must be 64 B");
_Static_assert(alignof(shbt_cold_boot_summary_cl18_t) == 64U, "CL18 must be 64-byte aligned");
_Static_assert(offsetof(shbt_cold_boot_summary_cl18_t, secded_ecc_crc32) == 0x3CU, "CL18 ECC offset");
_Static_assert(sizeof(shbt_swarm_mmio_v19_t) == 1216U, "ABI v19 master must be 1,216 B (19 CL)");
_Static_assert(alignof(shbt_swarm_mmio_v19_t) == 64U, "ABI v19 master must be 64-byte aligned");
_Static_assert(offsetof(shbt_swarm_mmio_v19_t, v18) == 0x0000U, "v18 embedding offset 0");
_Static_assert(offsetof(shbt_swarm_mmio_v19_t, cl18) == 0x0480U, "CL18 offset 0x0480");
_Static_assert(sizeof(shbt_nucleation_aperture_v19_t) == 256U, "v19 aperture must be 256 B (4 CL)");
_Static_assert(alignof(shbt_nucleation_aperture_v19_t) == 64U, "v19 aperture must be 64-byte aligned");
_Static_assert(offsetof(shbt_nucleation_aperture_v19_t, cl0_secded_ecc_crc32) == 0x3CU, "CL0 ECC");
_Static_assert(offsetof(shbt_nucleation_aperture_v19_t, cl1_secded_ecc_crc32) == 0x7CU, "CL1 ECC");
_Static_assert(offsetof(shbt_nucleation_aperture_v19_t, cl2_secded_ecc_crc32) == 0xBCU, "CL2 ECC");
_Static_assert(offsetof(shbt_nucleation_aperture_v19_t, cl3_secded_ecc_crc32) == 0xFCU, "CL3 ECC");
_Static_assert(
    (SHBT_HYPERFRAME_SRAM_ADDR - (SHBT_NUCLEATION_APERTURE_ADDR + sizeof(shbt_nucleation_aperture_v19_t))) == SHBT_V19_SRAM_GUARD_BYTES,
    "Guard gap before 0x70020000 must equal exactly 65,280 bytes"
);

/* Validate ABI v19.0 CL18 Cold-Boot Summary block integrity & bounds; returns fault bitmask (0 = clean). */
uint32_t shbt_v19_validate_cl18(const shbt_cold_boot_summary_cl18_t *cl18);

/* Validate ABI v19.0 Standalone Nucleation & Drip-Bootstrap Aperture; returns fault bitmask (0 = clean). */
uint32_t shbt_v19_validate_nucleation_aperture(const shbt_nucleation_aperture_v19_t *ap);

#ifdef __cplusplus
}
#endif

#endif /* SHBT_SWARM_ABI_V19_H */
