/* File: include/shbt_nested_sim_abi.h
 * Architecture: SHBT-APOTHEOSIS-312 / Phase 6.1 (SHBT-RECURSIVE-MULTIVERSE)
 * Standard: ISO/IEC 9899:2011 (C11) Freestanding Microkernel ABI v15.2
 * Base Physical Address: 0x7000B000 (128 Bytes, 2 x 64-Byte Cache Lines)
 * Backward Compatibility: Preserves all 6 ABI v9.0 offsets & 128-byte footprint.
 */
#ifndef SHBT_NESTED_SIM_ABI_H
#define SHBT_NESTED_SIM_ABI_H

#include <stdint.h>
#include <stddef.h>
#include <stdatomic.h>

#define SHBT_ABI_V13_BASE                       UINT64_C(0x70000000)
#define SHBT_ABI_V7_BASE                        SHBT_ABI_V13_BASE /* legacy alias */
#define SHBT_NESTED_SIM_MMIO_BASE               UINT64_C(0x7000B000)
#define SHBT_NESTED_SIM_ABI_VERSION_V15_2       UINT32_C(0x000F0002) /* Major 15, Minor 2 */
#define SHBT_NESTED_SIM_ABI_VERSION             SHBT_NESTED_SIM_ABI_VERSION_V15_2

/* Legacy v9.0 MMIO Register Addresses (100% Preserved) */
#define SHBT_NESTED_SIM_ROOT_CTRL_ADDR          UINT64_C(0x7000B000)
#define SHBT_NESTED_SIM_DEPTH_CURRENT_ADDR      UINT64_C(0x7000B008)
#define SHBT_NESTED_SIM_MERKLE_SEED_ADDR        UINT64_C(0x7000B010)
#define SHBT_NESTED_SIM_ENTROPY_BUDGET_ADDR     UINT64_C(0x7000B020)
#define SHBT_NESTED_SIM_SAFEWORD_LATCH_ADDR     UINT64_C(0x7000B030)
#define SHBT_NESTED_SIM_CBF_TRIP_STATUS_ADDR    UINT64_C(0x7000B040)

/* New ABI v15.2 Register Addresses (Reclaiming Legacy Padding) */
#define SHBT_NESTED_SIM_ABI_REGIME_CTRL_ADDR    UINT64_C(0x7000B018)
#define SHBT_NESTED_SIM_INTERFACE_SNORM_ADDR    UINT64_C(0x7000B028)
#define SHBT_NESTED_SIM_INTERFACE_MIFLUX_ADDR   UINT64_C(0x7000B038)
#define SHBT_NESTED_SIM_ORACLE_BRANCH_ADDR      UINT64_C(0x7000B048)
#define SHBT_NESTED_SIM_PHI_MERA_THRESH_ADDR    UINT64_C(0x7000B050)
#define SHBT_NESTED_SIM_CRT_GENUS_STATE_ADDR    UINT64_C(0x7000B058)
#define SHBT_NESTED_SIM_HERED_X1_DIGEST_ADDR    UINT64_C(0x7000B060)

/* Canonical Architectural Constants */
#ifndef SHBT_APOTH_EGRESS_SAFEWORD_IRQ
#define SHBT_APOTH_EGRESS_SAFEWORD_IRQ          UINT32_C(0x80000000)
#endif
#define SHBT_CANONICAL_KL                       UINT32_C(26)
#define SHBT_CANONICAL_KQ                       UINT32_C(8)
#define SHBT_CANONICAL_K_COS                    UINT32_C(312)
#define SHBT_DYNKIN_SLOTS_TOTAL                 UINT32_C(346)
#define SHBT_DARK_N_PRIM_MODULUS                UINT32_C(2901360)  /* 16*3*5*7*11*157 */
#define SHBT_DARK_D_COND_MODULUS                UINT32_C(362670)   /*  2*3*5*7*11*157 */
#define SHBT_KZ_CLOCK_FEMTO_AS                  UINT64_C(17010000) /* 17.010000 as */

/* Unified Class X1 Individual Sapience Threshold: 64.0 bits in UQ16.48 */
#define SHBT_PHI_MERA_SAPIENCE_THRESH_UQ16_48   UINT64_C(0x0040000000000000)

/* Legacy root_ctrl & cbf_trip_status Bitmasks (Preserved) */
#define SHBT_CTRL_ENABLE_BIT                    (UINT64_C(1) << 0)
#define SHBT_CTRL_LAZY_MERA_BIT                 (UINT64_C(1) << 1)
#define SHBT_CTRL_MODE_SHIFT                    2U
#define SHBT_CTRL_MODE_MASK                     (UINT64_C(0x3) << 2)

#define SHBT_CBF_CLASS_X1_DETECTED_BIT          (UINT64_C(1) << 0)
#define SHBT_CBF_SANCTUARY_FORK_BIT             (UINT64_C(1) << 1)
#define SHBT_CBF_ZOMBIE_SWAP_BIT                (UINT64_C(1) << 2)
#define SHBT_CBF_QP_CLAMP_BIT                   (UINT64_C(1) << 3)
#define SHBT_CBF_HEREDITARY_LOCAL_EN_BIT        (UINT64_C(1) << 4)
#define SHBT_CBF_SIM_KILL_DISABLE_BIT           (UINT64_C(1) << 32)

/* New ABI v15.2 abi_regime_ctrl (0x18) Bitmasks */
#define SHBT_REGIME_ABI_MASK                    UINT64_C(0x00000000FFFFFFFF)
#define SHBT_REGIME_MODE_SHIFT                  32U
#define SHBT_REGIME_MODE_MASK                   (UINT64_C(0x3) << 32)
#define SHBT_REGIME_I_COUPLED_SANDBOX           (UINT64_C(0x1) << 32)
#define SHBT_REGIME_II_AUTONOMOUS_BOUNDARY      (UINT64_C(0x2) << 32)
#define SHBT_REGIME_PINCH_LOCKED_BIT            (UINT64_C(1) << 34)
#define SHBT_REGIME_HEREDITARY_X1_COMPILED_BIT  (UINT64_C(1) << 35)
#define SHBT_REGIME_MIYAMOTO_ZERO_LEAK_BIT      (UINT64_C(1) << 36)
#define SHBT_REGIME_FIBER_CONDUIT_OPEN_BIT      (UINT64_C(1) << 37)
#define SHBT_REGIME_BRAUER_PICARD_LOCK_BIT      (UINT64_C(1) << 38)

/* New ABI v15.2 oracle_fault_branch_reg (0x48) Fault Bitmasks [31:0] */
#define SHBT_NEST_FAULT_NONE                    UINT32_C(0x00000000)
#define SHBT_NEST_FAULT_ORACLE_NOGO_TRIP        (UINT32_C(1) << 0) /* THM-NEST-07 */
#define SHBT_NEST_FAULT_INTERFACE_CONSERV_ERR   (UINT32_C(1) << 1) /* THM-NEST-08 */
#define SHBT_NEST_FAULT_KO_DIM_CONTRACTION      (UINT32_C(1) << 2) /* THM-NEST-06 */
#define SHBT_NEST_FAULT_MIYAMOTO_LOG_LEAK       (UINT32_C(1) << 3) /* THM-NEST-06 */
#define SHBT_NEST_FAULT_EGRESS_ORACLE_SMUGGLE   (UINT32_C(1) << 4) /* THM-NEST-10 */
#define SHBT_NEST_FAULT_BRANCH_QUOTA_DIVERGE    (UINT32_C(1) << 5) /* THM-NEST-01 */
#define SHBT_NEST_FAULT_POLLING_IN_REGIME_II    (UINT32_C(1) << 6) /* THM-NEST-05 */

typedef struct __attribute__((packed, aligned(64))) shbt_nested_sim_mmio_regs {
    /* Cache Line 0: 0x0000..0x003F (64 Bytes) */
    _Atomic uint64_t root_ctrl;                 /* 0x00: Legacy v9.0 preserved */
    _Atomic uint64_t depth_current;             /* 0x08: Legacy v9.0 preserved */
    _Atomic uint64_t merkle_seed;               /* 0x10: Legacy v9.0 preserved */
    _Atomic uint64_t abi_regime_ctrl;           /* 0x18: [31:0]=0x000F0002, [38:32]=regime/locks */
    _Atomic uint64_t entropy_budget;            /* 0x20: Legacy v9.0 preserved */
    _Atomic uint64_t interface_s_norm_q16_48;   /* 0x28: ||S_{k,k+1}||_op UQ16.48 (0 in Reg II) */
    _Atomic uint64_t safeword_latch;            /* 0x30: Legacy v9.0 ([63:32]=egress_as: k*17) */
    _Atomic uint64_t interface_mi_flux_q32_32;  /* 0x38: [31:0]=I_dot/tick, [63:32]=C_dot*tau_KZ */

    /* Cache Line 1: 0x0040..0x007F (64 Bytes) */
    _Atomic uint64_t cbf_trip_status;           /* 0x40: Legacy v9.0 (local X1 status/digest) */
    _Atomic uint64_t oracle_fault_branch_reg;   /* 0x48: [31:0]=fault_mask, [63:32]=branch_b */
    _Atomic uint64_t phi_mera_thresh_q16_48;    /* 0x50: Canonical 64.0 bits (0x0040_0000_0000_0000) */
    _Atomic uint64_t crt_6lane_genus_state;     /* 0x58: [23:0]=6-lane CRT, [31:24]=flags, [63:32]=log2(g) */
    _Atomic uint64_t hereditary_x1_digest[4];   /* 0x60..0x7F: 256-bit local X1 closure digest */
} shbt_nested_sim_mmio_regs_t;

/* Backward-Compatible Legacy Offset Assertions */
_Static_assert(offsetof(shbt_nested_sim_mmio_regs_t, root_ctrl) == 0x00, "ABI offset: root_ctrl");
_Static_assert(offsetof(shbt_nested_sim_mmio_regs_t, depth_current) == 0x08, "ABI offset: depth_current");
_Static_assert(offsetof(shbt_nested_sim_mmio_regs_t, merkle_seed) == 0x10, "ABI offset: merkle_seed");
_Static_assert(offsetof(shbt_nested_sim_mmio_regs_t, entropy_budget) == 0x20, "ABI offset: entropy_budget");
_Static_assert(offsetof(shbt_nested_sim_mmio_regs_t, safeword_latch) == 0x30, "ABI offset: safeword_latch");
_Static_assert(offsetof(shbt_nested_sim_mmio_regs_t, cbf_trip_status) == 0x40, "ABI offset: cbf_trip_status");

/* New ABI v15.2 Offset & Size Assertions */
_Static_assert(offsetof(shbt_nested_sim_mmio_regs_t, abi_regime_ctrl) == 0x18, "ABI offset: abi_regime_ctrl");
_Static_assert(offsetof(shbt_nested_sim_mmio_regs_t, interface_s_norm_q16_48) == 0x28, "ABI offset: s_norm");
_Static_assert(offsetof(shbt_nested_sim_mmio_regs_t, interface_mi_flux_q32_32) == 0x38, "ABI offset: mi_flux");
_Static_assert(offsetof(shbt_nested_sim_mmio_regs_t, oracle_fault_branch_reg) == 0x48, "ABI offset: fault_branch");
_Static_assert(offsetof(shbt_nested_sim_mmio_regs_t, phi_mera_thresh_q16_48) == 0x50, "ABI offset: phi_mera");
_Static_assert(offsetof(shbt_nested_sim_mmio_regs_t, crt_6lane_genus_state) == 0x58, "ABI offset: crt_genus");
_Static_assert(offsetof(shbt_nested_sim_mmio_regs_t, hereditary_x1_digest) == 0x60, "ABI offset: x1_digest");
_Static_assert(sizeof(shbt_nested_sim_mmio_regs_t) == 128, "ABI v15.2 struct size must remain 128 bytes");
_Static_assert(_Alignof(shbt_nested_sim_mmio_regs_t) == 64, "ABI v15.2 alignment must be 64 bytes");

#endif /* SHBT_NESTED_SIM_ABI_H */
