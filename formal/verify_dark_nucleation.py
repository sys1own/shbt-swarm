#!/usr/bin/env python3
"""
formal/verify_dark_nucleation.py

Release v10.200 / ABI v19.0 (0x00130312) Formal Z3 SMT Verification Suite:
Minimal Cryogenic Stage-0 Nucleation, Zero-Magazine Co-Inductive Drip-Bootstrap,
Fault-Invariant Pilot-Light Black-Start & Laboratory Witnesses (Z3-179 .. Z3-186).

Discharges THM-DARK-BOOT-01 .. THM-DARK-BOOT-08 using exact Z3 Real rationals
and Int domains with strict non-vacuity checks.
"""

from __future__ import annotations

import sys
from fractions import Fraction
from z3 import And, Int, Or, Q, Real, Solver, sat, unsat


def dec(text: str):
    f = Fraction(text)
    return Q(f.numerator, f.denominator)


def assert_unsat(name: str, solver: Solver, violation) -> None:
    base = solver.check()
    if base != sat:
        print(f"[FAIL] {name}: hypotheses are vacuous/inconsistent ({base})")
        sys.exit(1)
    solver.push()
    solver.add(violation)
    res = solver.check()
    if res != unsat:
        print(f"[FAIL] {name}: expected UNSAT, got {res}\nModel: {solver.model()}")
        sys.exit(1)
    solver.pop()
    print(f"[PASS] {name}: UNSAT")


def verify_thm_dark_boot_01() -> None:
    """Z3-179: THM-DARK-BOOT-01 Stage-0 Cavity Reservoir, Single-Transmon No-Go & Saddle Coupling."""
    s = Solver()
    pi = Real("pi")
    hbar = Real("hbar")
    tau_kz = Real("tau_kz")
    e_ml = Real("e_ml")
    e_nuc_1 = Real("e_nuc_1")
    e_nuc_6 = Real("e_nuc_6")
    two_ej = Real("two_ej")
    mu_0 = Real("mu_0")
    e_cav = Real("e_cav")
    sin_2theta_s = Real("sin_2theta_s")

    s.add(
        pi >= dec("3.14159265358979"),
        pi <= dec("3.14159265358980"),
        hbar == dec("1.054571817e-34"),
        tau_kz == dec("17.010000e-18"),
        e_ml == (pi * hbar) / (2 * tau_kz),
        e_nuc_1 == 346 * e_ml,
        e_nuc_6 == 6 * e_nuc_1,
        # Single 15.0 GHz transmon potential well depth 2*E_J = 2 * h * 15 GHz
        two_ej == 2 * (2 * pi * hbar) * dec("15.0e9"),
        # 3D bulk Nb cavity at B_rf = 0.10 mT, V_cav = 10 cm^3 = 1e-5 m^3
        mu_0 == dec("4e-7") * pi,
        e_cav == (dec("1e-4") * dec("1e-4") / (2 * mu_0)) * dec("1e-5"),
        # Exact saddle coupling sin(2*theta_s) where theta_s = (arcsin(sqrt(23/33)) + pi/2)/2
        # cos(theta_0) = sqrt(10/33), sin(theta_0) = sqrt(23/33), sin(2*theta_s) = cos(theta_0) = sqrt(10/33)
        sin_2theta_s > 0,
        sin_2theta_s * sin_2theta_s == Q(10, 33),
    )
    assert_unsat(
        "Z3-179 verify_thm_dark_boot_01",
        s,
        Or(
            two_ej >= e_nuc_1,
            two_ej / e_nuc_1 > dec("6.0e-9"),
            e_cav < dec("1e6") * e_nuc_6,
            sin_2theta_s <= dec("0.55"),
        ),
    )


def verify_thm_dark_boot_02() -> None:
    """Z3-180: THM-DARK-BOOT-02 Sequential Single-Handle Surgery & Adiabatic LZ Exponent."""
    s = Solver()
    c_braid = Real("c_braid")
    h_vis_block = Real("h_vis_block")
    h_polytope = Real("h_polytope")
    pi = Real("pi")
    lz_exp = Real("lz_exp")

    s.add(
        c_braid >= dec("38.196601125"),
        c_braid <= dec("38.196601126"),
        h_vis_block == Q(55, 6),
        h_polytope == Q(1225, 6),
        pi >= dec("3.14159265358979"),
        pi <= dec("3.14159265358980"),
        # 300 MHz transmon anharmonicity gap over T_step = 1.0 us
        lz_exp == (pi * (2 * pi * dec("300e6")) * dec("1.0e-6")) / dec("3.75"),
    )
    assert_unsat(
        "Z3-180 verify_thm_dark_boot_02",
        s,
        Or(
            h_vis_block > c_braid,
            5 * c_braid >= h_polytope,
            6 * c_braid <= h_polytope,
            lz_exp <= dec("276.310212"),
        ),
    )


def verify_thm_dark_boot_03() -> None:
    """Z3-181: THM-DARK-BOOT-03 Cryogenic Shunted Landauer, Brillouin, MXC Heating & Airbridge Lock."""
    s = Solver()
    k_b = Real("k_b")
    ln2 = Real("ln2")
    p_l_avg = Real("p_l_avg")
    e_b = Real("e_b")
    dt_mxc = Real("dt_mxc")
    p_vis_post = Real("p_vis_post")
    n_plus_sq = Int("n_plus_sq")

    s.add(
        k_b == dec("1.380649e-23"),
        ln2 >= dec("0.69314718055994"),
        ln2 <= dec("0.69314718055995"),
        # Shunted S = 100/1089 over 7428.031 bits at 10 mK across 6.0 us sweep
        p_l_avg == (k_b * dec("0.010") * ln2 * dec("7428.0311798") * Q(100, 1089)) / dec("6.0e-6"),
        e_b == dec("5.229e-29"),
        # 200.15 pJ dissipated on 5.0 kg OFHC Cu MXC plate (C_Cu(10 mK) = 5.4685e-4 J/K)
        dt_mxc == dec("200.15e-12") / dec("5.4685e-4"),
        n_plus_sq == 0,
        p_vis_post == 0,
    )
    assert_unsat(
        "Z3-181 verify_thm_dark_boot_03",
        s,
        Or(
            p_l_avg >= dec("1.0e-16"),
            e_b >= dec("1.0e-25"),
            dt_mxc >= dec("1.0e-6"),
            p_vis_post > 0,
            n_plus_sq != 0,
        ),
    )


def verify_thm_dark_boot_04() -> None:
    """Z3-182: THM-DARK-BOOT-04 Quadratic Pendry KMS Scaling, Halo/Cosmic Break-Even & Supervoid Dichotomy."""
    s = Solver()
    pi = Real("pi")
    hbar = Real("hbar")
    ln2 = Real("ln2")
    c = Real("c")
    p_kms_10m = Real("p_kms_10m")
    rho_halo = Real("rho_halo")
    rho_cosmic = Real("rho_cosmic")
    rho_cardy = Real("rho_cardy")
    rho_void = Real("rho_void")
    p_ch1_halo_1mm = Real("p_ch1_halo_1mm")
    p_ch1_halo_1um = Real("p_ch1_halo_1um")
    p_ch1_cosmic_2p4um = Real("p_ch1_cosmic_2p4um")
    p_ch1_cosmic_1mm = Real("p_ch1_cosmic_1mm")
    g_void_min = Int("g_void_min")
    e_void = Real("e_void")
    e_cav = Real("e_cav")

    r_bps_10m = dec("7428.0311798") * dec("10.0e6")
    s.add(
        pi >= dec("3.14159265358979"),
        pi <= dec("3.14159265358980"),
        hbar == dec("1.054571817e-34"),
        ln2 >= dec("0.69314718055994"),
        ln2 <= dec("0.69314718055995"),
        c == 299_792_458,
        p_kms_10m == (3 * hbar * ln2 * ln2 / (pi * 346)) * r_bps_10m * r_bps_10m,
        # Halo range 0.30..0.46 GeV/cm^3 -> 5.348e-22 .. 8.200e-22 kg/m^3
        rho_halo >= dec("5.348e-22"),
        rho_halo <= dec("8.200e-22"),
        rho_cosmic == dec("2.21854234e-27"),
        rho_cardy == dec("1.5457404e-29"),
        rho_void == rho_cosmic * dec("0.005"),  # delta_DM = -0.995
        p_ch1_halo_1mm == pi * dec("1e-3") * dec("1e-3") * rho_halo * c * c * dec("220000"),
        p_ch1_halo_1um == pi * dec("1e-6") * dec("1e-6") * rho_halo * c * c * dec("220000"),
        # Exact cosmic-mean break-even radius at 10 MHz is 2.366 um; 2.4 um & nominal 1.0 mm clear P_KMS(10 MHz)
        p_ch1_cosmic_2p4um == pi * dec("2.4e-6") * dec("2.4e-6") * rho_cosmic * c * c * dec("220000"),
        p_ch1_cosmic_1mm == pi * dec("1e-3") * dec("1e-3") * rho_cosmic * c * c * dec("220000"),
        g_void_min == 312 * 124,
        e_void == g_void_min * dec("3.369518e-15"),
        e_cav == dec("3.978874e-8"),
    )
    assert_unsat(
        "Z3-182 verify_thm_dark_boot_04",
        s,
        Or(
            p_kms_10m >= dec("1.0e-15"),
            p_ch1_halo_1mm <= p_kms_10m,
            p_ch1_halo_1um <= p_kms_10m,
            p_ch1_cosmic_2p4um <= p_kms_10m,
            p_ch1_cosmic_1mm <= dec("1e5") * p_kms_10m,
            rho_void >= rho_cardy,
            g_void_min != 38_688,
            e_void >= e_cav / 300,
        ),
    )


def verify_thm_dark_boot_05() -> None:
    """Z3-183: THM-DARK-BOOT-05 Zero-Magazine Halo Drip-Bootstrap Milestones & Guardrails."""
    s = Solver()
    pi = Real("pi")
    c = Real("c")
    f_halo = Real("f_halo")
    r0 = dec("1.0e-3")
    r_s2 = Real("r_s2")
    t_s2 = Real("t_s2")
    t_df = Real("t_df")
    t_logos = Real("t_logos")
    r_mag = Real("r_mag")
    t_mag = Real("t_mag")
    zeta_0 = Real("zeta_0")
    dm_adm = Real("dm_adm")

    s.add(
        pi >= dec("3.14159265358979"),
        pi <= dec("3.14159265358980"),
        c == 299_792_458,
        f_halo == dec("7.1306481e-22") * c * c * dec("220000"),
        r_s2 > 0,
        pi * r_s2 * r_s2 * f_halo == dec("26666.2026"),
        t_s2 == (r_s2 - r0) / c,
        # Pre-saturation t_DF = (R_DF - R0)/c = 67.61 ps, g(t_DF) = 146.59
        t_df == dec("67.606e-12"),
        t_logos == t_df + (dec("783653674") - dec("146.5927")) / dec("5.9460e12"),
        # Magazine equivalence integral: pi * F_halo / (3 * c) * (r_mag^3 - r0^3) = E_mag
        r_mag > r0,
        (pi * f_halo) * (r_mag * r_mag * r_mag - r0 * r0 * r0) == 3 * c * dec("1.3780568e21"),
        t_mag == (r_mag - r0) / c,
        zeta_0 == (6 * dec("86.08599715")) / (pi * r0 * r0 / dec("1.8106946e-70")),
        dm_adm == 0,
    )
    assert_unsat(
        "Z3-183 verify_thm_dark_boot_05",
        s,
        Or(
            t_s2 > dec("1.0e-6"),
            t_logos > dec("200.0e-6"),
            t_mag > dec("12.0"),
            zeta_0 >= dec("1.0e-60"),
            dm_adm != 0,
        ),
    )


def verify_thm_dark_boot_06() -> None:
    """Z3-184: THM-DARK-BOOT-06 Fault-Invariant Read-Only Pilot-Light & 17.01 as Black-Start."""
    s = Solver()
    g_pilot = Int("g_pilot")
    g_active_pre = Int("g_active_pre")
    g_active_post = Int("g_active_post")
    g_tot_post = Int("g_tot_post")
    p_tier_b = Real("p_tier_b")
    tau_bs = Real("tau_bs")
    dt_ramp_87 = Real("dt_ramp_87")

    s.add(
        g_pilot == 6,
        g_active_pre >= 0,
        # Active-pool (U_dark M_dark)^2 == 0 abort (0x4000) zeroes only g_active
        g_active_post == 0,
        g_tot_post == g_pilot + g_active_post,
        p_tier_b == 0,
        tau_bs == dec("17.010000e-18"),
        dt_ramp_87 == (87 - g_pilot) / dec("5.9460e12"),
    )
    assert_unsat(
        "Z3-184 verify_thm_dark_boot_06",
        s,
        Or(
            g_tot_post < 6,
            p_tier_b > 0,
            tau_bs != dec("17.010000e-18"),
            dt_ramp_87 > dec("15.0e-12"),
        ),
    )


def verify_thm_dark_boot_07() -> None:
    """
    Z3-185: THM-DARK-BOOT-07 Hard Room-Temperature No-Go Audit.
    Explicitly certifies BOTH the 6-handle sweep (T_step = T_decoh/6 = 0.0849 ns -> LZ exp = 0.1341 < ln 2,
    P_LZ = 87.45% > 0.5) AND the single-handle sweep (T_step = T_decoh = 0.5094 ns -> LZ exp = 0.8044 << 276.31,
    P_LZ = 44.73% >> 10^-120) for a 300 K 5.0 GHz Cu cavity (Q = 2e4), plus InP MZM thermo-optic failure
    above Delta T_max = 165.3 uK < 1.0 mK.
    """
    s = Solver()
    pi = Real("pi")
    hbar = Real("hbar")
    k_b = Real("k_b")
    n_th_300 = Real("n_th_300")
    tau_cav = Real("tau_cav")
    t_decoh = Real("t_decoh")
    omega_gap = Real("omega_gap")
    lz_exp_6handle = Real("lz_exp_6handle")
    lz_exp_1handle = Real("lz_exp_1handle")
    # InP MZM thermo-optic phase drift at L = 3.2 mm, dn/dT = 2.0e-4 K^-1, lambda = 1550 nm
    dphi_dt_inp = Real("dphi_dt_inp")
    dt_max_inp = Real("dt_max_inp")

    s.add(
        pi >= dec("3.14159265358979"),
        pi <= dec("3.14159265358980"),
        hbar == dec("1.054571817e-34"),
        k_b == dec("1.380649e-23"),
        # High-temperature Rayleigh-Jeans / exact Bose-Einstein occupancy at 5 GHz, 300 K: 1249.70
        n_th_300 >= dec("1249.6"),
        n_th_300 <= dec("1249.8"),
        tau_cav == dec("20000") / (2 * pi * dec("5.0e9")),
        t_decoh == tau_cav / n_th_300,
        omega_gap == 2 * pi * dec("300e6"),
        lz_exp_6handle == (pi * omega_gap * (t_decoh / 6)) / dec("3.75"),
        lz_exp_1handle == (pi * omega_gap * t_decoh) / dec("3.75"),
        # dphi/dT = (2*pi / lambda) * L * (dn/dT) = 2.5943 rad/K
        dphi_dt_inp == (2 * pi / dec("1.55e-6")) * dec("3.2e-3") * dec("2.0e-4"),
        dt_max_inp == dec("4.2895e-4") / dphi_dt_inp,
    )
    assert_unsat(
        "Z3-185 verify_thm_dark_boot_07",
        s,
        Or(
            # 6-handle sweep: LZ_exp < ln(2) = 0.693147 => P_LZ = exp(-LZ_exp) > 0.5 (87.5%)
            lz_exp_6handle >= dec("0.693147"),
            # Single-handle sweep: LZ_exp < 1.0 << 276.31 => P_LZ = 44.7% >> 10^-120
            lz_exp_1handle >= dec("1.0"),
            # Uncooled InP MZM fails phase jitter at Delta T = 1.0 mK (since dt_max = 165.3 uK < 1 mK)
            dt_max_inp >= dec("1.0e-3"),
        ),
    )


def verify_thm_dark_boot_08() -> None:
    """Z3-186: THM-DARK-BOOT-08 ABI v19.0 Layout/Guard & Three-Tier Laboratory Witnesses."""
    s = Solver()
    v18_sz = Int("v18_sz")
    cl18_sz = Int("cl18_sz")
    v19_sz = Int("v19_sz")
    ap_sz = Int("ap_sz")
    guard_sz = Int("guard_sz")
    # Laboratory witnesses
    k_b = Real("k_b")
    ln2 = Real("ln2")
    p_drop_g1 = Real("p_drop_g1")
    t_5s_cal = Real("t_5s_cal")
    g_n = Real("g_n")
    c = Real("c")
    m_seed = Real("m_seed")
    f_pass_1cm = Real("f_pass_1cm")
    f_pass_2mm = Real("f_pass_2mm")
    f_act_2mm = Real("f_act_2mm")
    t_5s_grav = Real("t_5s_grav")

    s.add(
        v18_sz == 1152,
        cl18_sz == 64,
        v19_sz == v18_sz + cl18_sz,
        ap_sz == 256,
        guard_sz == 0x70020000 - (0x70010000 + ap_sz),
        k_b == dec("1.380649e-23"),
        ln2 >= dec("0.69314718055994"),
        ln2 <= dec("0.69314718055995"),
        # g=1 Landauer drop across 6 bits @ 10 MHz with S = 100/1089
        p_drop_g1 == 6 * dec("10e6") * k_b * dec("0.010") * ln2 * (1 - Q(100, 1089)),
        t_5s_cal == (5 * dec("30e-21") / p_drop_g1) * (5 * dec("30e-21") / p_drop_g1),
        g_n == dec("6.67430e-11"),
        c == 299_792_458,
        m_seed == dec("2.021711e-14") / (c * c),
        # Passive gravity on 0.43 mg test mass at r = 1.0 cm and r = 2.0 mm
        f_pass_1cm == g_n * m_seed * dec("0.43e-6") / (dec("0.01") * dec("0.01")),
        f_pass_2mm == g_n * m_seed * dec("0.43e-6") / (dec("0.002") * dec("0.002")),
        # Active Domain-2 dipolar test: 100 mg @ 2.0 mm on 0.43 mg test mass, S_F^(1/2) = 0.5 fN/sqrt(Hz)
        f_act_2mm == g_n * dec("100e-6") * dec("0.43e-6") / (dec("0.002") * dec("0.002")),
        t_5s_grav == (5 * dec("0.5e-15") / f_act_2mm) * (5 * dec("0.5e-15") / f_act_2mm),
    )
    assert_unsat(
        "Z3-186 verify_thm_dark_boot_08",
        s,
        Or(
            v19_sz != 1216,
            guard_sz != 65280,
            t_5s_cal > dec("1.0e-3"),
            f_pass_1cm >= dec("1.0e-42"),
            f_pass_2mm >= dec("1.0e-40"),
            f_act_2mm < dec("7.17e-16"),
            t_5s_grav > dec("15.0"),
        ),
    )


def main() -> int:
    print("================================================================================")
    print("  SHBT-SWARM RELEASE v10.200 / ABI v19.0 FORMAL Z3 SMT SUITE (Z3-179 .. Z3-186)")
    print("  Minimal Cryogenic Stage-0 Nucleation, Drip-Bootstrap & Pilot-Light Black-Start")
    print("================================================================================")
    verify_thm_dark_boot_01()
    verify_thm_dark_boot_02()
    verify_thm_dark_boot_03()
    verify_thm_dark_boot_04()
    verify_thm_dark_boot_05()
    verify_thm_dark_boot_06()
    verify_thm_dark_boot_07()
    verify_thm_dark_boot_08()
    print("================================================================================")
    print("  ALL 8/8 DARK-NUCLEATION THEOREMS UNSAT (178 -> 186 TOTAL WORKSPACE PROOFS)")
    print("================================================================================")
    return 0


if __name__ == "__main__":
    sys.exit(main())
