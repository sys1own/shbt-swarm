/* File: include/shbt_zpe_warp_abi.h
 * Architecture: SHBT-COURIER-312Z / Phase 6.2 (Dark-ZPE Warp Soliton Information Transport)
 * Standard: ISO/IEC 9899:2011 (C11) Freestanding Microkernel ABI v16.0
 * Base Physical Address: 0x70000000 (960 B, 15 Cache Lines) & Aperture 0x7000C000 (128 B, 2 Cache Lines)
 * Backward Compatibility: Preserves shbt_swarm_mmio_v15_t (832 B, CL 0..12) byte-identically.
 */
#ifndef SHBT_ZPE_WARP_ABI_H
#define SHBT_ZPE_WARP_ABI_H

#include <stdint.h>
#include <stddef.h>
#include <stdalign.h>
#include "shbt_swarm_mmio.h" /* Preserves shbt_swarm_mmio_v15_t (832 B, CL 0..12) byte-identically */

#define SHBT_SWARM_ABI_V16_MAGIC          0x00100312U /* Release v9.000 / ABI v16.0 */
#define SHBT_ZPE_WARP_APERTURE_PHYS_ADDR  0x7000C000ULL
#define SHBT_ZPE_WARP_APERTURE_MAGIC      0x00100001U
#define SHBT_SWARM_V16_HIL_GATES_COUNT    436U
#define SHBT_SWARM_V16_FORMAL_PROOFS      148U
#define SHBT_SWARM_V16_MMIO_TOTAL_SIZE    960U
#define SHBT_SWARM_V16_MMIO_CL_COUNT      15U

/* Courier Fault Latch Bitmask (Cache Line 14, offset 0x03A8 / aperture 0x0068) */
#define SHBT_COURIER_FAULT_BLUE_SHEET     (1U << 0)
#define SHBT_COURIER_FAULT_BOG_WZW        (1U << 1)
#define SHBT_COURIER_FAULT_FRAMING_GENUS  (1U << 2)
#define SHBT_COURIER_FAULT_CFL_CCZ4       (1U << 3)
#define SHBT_COURIER_FAULT_KMS_FR         (1U << 4)
#define SHBT_COURIER_FAULT_BEK_PENDRY     (1U << 5)
#define SHBT_COURIER_FAULT_X1_CORRIDOR    (1U << 6)
#define SHBT_COURIER_FAULT_CH1_DROPOUT    (1U << 7)
#define SHBT_COURIER_FAULT_SHEAF_CTC      (1U << 8)
#define SHBT_COURIER_FAULT_ALL_MASK       0x000001FFU

/* Courier Power Modes (cl13.courier_mode_state) */
#define SHBT_COURIER_MODE_DARK_LEDGER_PARK    0U
#define SHBT_COURIER_MODE_VOID_LOITER_188MW   1U
#define SHBT_COURIER_MODE_AUTONOMOUS_RAMJET_A 2U
#define SHBT_COURIER_MODE_CRT_NATIVE_D1       3U
#define SHBT_COURIER_MODE_REGIME_III_APEX_D2  4U
#define SHBT_COURIER_MODE_DARK_OMEGA_LEGACY_C 5U
#define SHBT_COURIER_MODE_MAR312X_FALLBACK    6U
#define SHBT_COURIER_MODE_HOLONOMY_QUENCH     7U

#define SHBT_COURIER_BOG_12BAND_MASK          0x00000FFFU
#define SHBT_COURIER_MAX_CRT_BANKS            255U
#define SHBT_COURIER_DET_G_ERR_ATTO_MAX       1000000U
#define SHBT_COURIER_ADM_WAKE_ATTO_MAX        1000000U

#ifdef __cplusplus
extern "C" {
#endif

/* Cache Line 13: Soliton Kinematics, Horizon Stability & Genus Governor (64 B, 0x0340..0x037F) */
typedef struct __attribute__((aligned(64))) {
    uint32_t zpe_warp_abi_magic;          /* +0x00 (0x0340): 0x00100312 (MMIO) / 0x00100001 (Aperture) */
    uint32_t courier_mode_state;          /* +0x04 (0x0344): CourierPowerMode enum (0..7) */
    uint64_t focused_power_pw_u64;        /* +0x08 (0x0348): Focused power in PW (max 34,726,000,000) */
    uint64_t soliton_vs_c_uq48_16;        /* +0x10 (0x0350): Velocity v_s/c in UQ48.16 (max 2.81e14 c) */
    uint64_t wall_delta_um_u64;           /* +0x18 (0x0358): Soliton wall Delta_wall in micrometers */
    uint64_t kappa_h_mhz_u64;             /* +0x20 (0x0360): Front surface gravity kappa_H in MHz */
    uint64_t active_genus_g_u64;          /* +0x28 (0x0368): Active co-inductive genus g (1..738,732,805) */
    uint32_t crt_bank_depth_u32;          /* +0x30 (0x0370): Stacked N_prim CRT banks (1..255) */
    uint32_t bogoliubov_band_mask_u32;    /* +0x34 (0x0374): Active 12-band so(10)_312 mask (0x0FFF) */
    uint32_t cl13_secded_ecc_u32;         /* +0x38 (0x0378): Hamming(72,64) SECDED parity syndrome */
    uint32_t cl13_crc32c_u32;             /* +0x3C (0x037C): Castagnoli CRC-32C over +0x00..+0x3B */
} shbt_zpe_warp_courier_cl13_t;

/* Cache Line 14: Dark-ZPE Channel Telemetry, Sheaf Lock & Integrity Latches (64 B, 0x0380..0x03BF) */
typedef struct __attribute__((aligned(64))) {
    uint64_t ch1_homology_pw_u64;         /* +0x00 (0x0380): Ch1 DM homology yield in PW (max 25e9) */
    uint64_t ch2_casimir_tw_u64;          /* +0x08 (0x0388): Ch2 Virasoro Casimir yield in TW (max 1.306e12) */
    uint64_t ch3_ergotropy_pw_u64;        /* +0x10 (0x0390): Ch3 cross-lapse ergotropy in PW (max 8.42e9) */
    uint64_t sugawara_dh_milli_nats_u64;  /* +0x18 (0x0398): Visible Sugawara shift Delta_h_vis (milli-nats) */
    uint64_t pendry_rate_ebps_u64;        /* +0x20 (0x03A0): Pendry ceiling in exabits/s (max 8.4718e11) */
    uint32_t courier_fault_latch_u32;     /* +0x28 (0x03A8): Bitfield SHBT_COURIER_FAULT_* (0 = nominal) */
    uint16_t fracton_shunt_layers_u16;    /* +0x2C (0x03AC): 0=PureDark TT zero-heat, 12/16/20/24 layers */
    uint16_t relay_sheaf_h1_zero_u16;     /* +0x2E (0x03AE): 0x0000 = H^1(P,F)=0 valid; nonzero = CTC veto */
    uint32_t det_g_err_atto_u32;          /* +0x30 (0x03B0): |det(g)+1| * 1e18 (must be <= 1,000,000) */
    uint32_t adm_wake_err_atto_u32;       /* +0x34 (0x03B4): |mu_comp - mu_0| * 1e18 (must be <= 1,000,000) */
    uint32_t cl14_secded_ecc_u32;         /* +0x38 (0x03B8): Hamming(72,64) SECDED parity syndrome */
    uint32_t cl14_crc32c_u32;             /* +0x3C (0x03BC): Castagnoli CRC-32C over +0x00..+0x3B */
} shbt_zpe_warp_courier_cl14_t;

/* Master ABI v16.0 Register Block (960 B / 15 Cache Lines @ 0x70000000) */
typedef struct __attribute__((aligned(64))) {
    shbt_swarm_mmio_v15_t        v15_base; /* 0x0000..0x033F (832 B, CL 0..12 unchanged) */
    shbt_zpe_warp_courier_cl13_t cl13;     /* 0x0340..0x037F (64 B) */
    shbt_zpe_warp_courier_cl14_t cl14;     /* 0x0380..0x03BF (64 B) */
} shbt_swarm_mmio_v16_t;

/* Dedicated Standalone Courier Aperture (128 B / 2 Cache Lines @ 0x7000C000) */
typedef struct __attribute__((aligned(64))) {
    shbt_zpe_warp_courier_cl13_t cl13;     /* 0x0000..0x003F (64 B) */
    shbt_zpe_warp_courier_cl14_t cl14;     /* 0x0040..0x007F (64 B) */
} shbt_zpe_warp_aperture_t;

/* Freestanding Castagnoli CRC-32C (polynomial 0x82F63B78 reflected) over +0x00..+0x3B */
static inline uint32_t shbt_crc32c_castagnoli(const uint8_t *data, size_t len) {
    uint32_t crc = 0xFFFFFFFFU;
    for (size_t i = 0U; i < len; i++) {
        crc ^= (uint32_t)data[i];
        for (uint32_t bit = 0U; bit < 8U; bit++) {
            uint32_t mask = (uint32_t)(-(int32_t)(crc & 1U));
            crc = (crc >> 1U) ^ (0x82F63B78U & mask);
        }
    }
    return ~crc;
}

/* UQ48.16 fixed-point velocity helpers (max = 2.8147e14 c, resolution = 1/65536 c) */
static inline uint64_t shbt_uq48_16_from_c_int(uint64_t vs_c_int) {
    return vs_c_int << 16U;
}

static inline uint64_t shbt_uq48_16_to_c_int(uint64_t raw_uq48_16) {
    return raw_uq48_16 >> 16U;
}

/* Kernel aperture integrity validator (checks magic, CRC-32C, H^1=0, det(g), ADM wake) */
uint32_t shbt_zpe_warp_validate_aperture(const shbt_zpe_warp_aperture_t *ap);

#ifdef __cplusplus
}
#endif

_Static_assert(sizeof(shbt_zpe_warp_courier_cl13_t) == 64U,  "CL13 must be exactly 64 B");
_Static_assert(alignof(shbt_zpe_warp_courier_cl13_t) == 64U, "CL13 must be 64 B aligned");
_Static_assert(sizeof(shbt_zpe_warp_courier_cl14_t) == 64U,  "CL14 must be exactly 64 B");
_Static_assert(alignof(shbt_zpe_warp_courier_cl14_t) == 64U, "CL14 must be 64 B aligned");
_Static_assert(sizeof(shbt_zpe_warp_aperture_t)     == 128U, "Courier aperture must be 128 B");
_Static_assert(alignof(shbt_zpe_warp_aperture_t)     == 64U,  "Courier aperture must be 64 B aligned");
_Static_assert(sizeof(shbt_swarm_mmio_v16_t)        == 960U, "ABI v16.0 MMIO must be 960 B");
_Static_assert(alignof(shbt_swarm_mmio_v16_t)        == 64U,  "ABI v16.0 MMIO must be 64 B aligned");
_Static_assert(offsetof(shbt_swarm_mmio_v16_t, v15_base) == 0x0000U, "v15_base offset mismatch");
_Static_assert(offsetof(shbt_swarm_mmio_v16_t, cl13) == 0x0340U, "CL13 offset mismatch");
_Static_assert(offsetof(shbt_swarm_mmio_v16_t, cl14) == 0x0380U, "CL14 offset mismatch");
_Static_assert(offsetof(shbt_zpe_warp_courier_cl13_t, soliton_vs_c_uq48_16) == 0x10U, "CL13 vs_c offset");
_Static_assert(offsetof(shbt_zpe_warp_courier_cl13_t, active_genus_g_u64)   == 0x28U, "CL13 genus offset");
_Static_assert(offsetof(shbt_zpe_warp_courier_cl13_t, cl13_secded_ecc_u32)  == 0x38U, "CL13 ECC offset");
_Static_assert(offsetof(shbt_zpe_warp_courier_cl13_t, cl13_crc32c_u32)      == 0x3CU, "CL13 CRC32C offset");
_Static_assert(offsetof(shbt_zpe_warp_courier_cl14_t, courier_fault_latch_u32) == 0x28U, "CL14 fault offset");
_Static_assert(offsetof(shbt_zpe_warp_courier_cl14_t, relay_sheaf_h1_zero_u16) == 0x2EU, "CL14 sheaf offset");
_Static_assert(offsetof(shbt_zpe_warp_courier_cl14_t, cl14_secded_ecc_u32)     == 0x38U, "CL14 ECC offset");
_Static_assert(offsetof(shbt_zpe_warp_courier_cl14_t, cl14_crc32c_u32)         == 0x3CU, "CL14 CRC32C offset");

#endif /* SHBT_ZPE_WARP_ABI_H */
