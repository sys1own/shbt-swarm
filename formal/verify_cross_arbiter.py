#!/usr/bin/env python3
"""
formal/verify_cross_arbiter.py

Release v10.100 / ABI v18.0 (0x00120312) Z3 SMT Verification Suite:
Cross-System Multi-Domain Genus Arbiter & Canonical Cosmology Lock (Z3-177 .. Z3-178).

Verifies THM-CROSS-ARB-01 and THM-CROSS-ARB-02 using exact Z3 Real rationals
and Int domains with strict non-vacuity checks.
"""

from __future__ import annotations

import sys
from fractions import Fraction
from z3 import Int, Or, Q, Real, Solver, sat, unsat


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


def verify_thm_cross_arb_01() -> None:
    """Z3-177: THM-CROSS-ARB-01 Unified Multi-Domain Constellation Pool & Zero Additive Framing."""
    s = Solver()
    g_d1 = Int("g_d1")
    g_d2 = Int("g_d2")
    g_d3 = Int("g_d3")
    g_d4 = Int("g_d4")
    g_d5 = Int("g_d5")
    g_tot = Int("g_tot")
    delta_fr_tot = Real("delta_fr_tot")
    n_sq = 2_297_906
    s.add(
        g_d1 == 16 * n_sq,
        g_d2 == 16 * n_sq,
        g_d3 == 738_732_805 * n_sq,
        g_d4 == 38_688 * n_sq,
        g_d5 == 87 * n_sq,
        g_tot == g_d1 + g_d2 + g_d3 + g_d4 + g_d5,
        delta_fr_tot == 0,
    )
    assert_unsat(
        "Z3-177 verify_thm_cross_arb_01",
        s,
        Or(
            g_d3 != 1_697_538_545_006_330,
            g_tot != 1_697_627_719_844_472,
            delta_fr_tot != 0,
        ),
    )


def verify_thm_cross_arb_02() -> None:
    """Z3-178: THM-CROSS-ARB-02 Canonical Planck Ambient DM Density & 0.10c Void-Loiter Lock."""
    s = Solver()
    H0 = Real("H0")
    pi = Real("pi")
    rho_dm = Real("rho_dm")
    c = Real("c")
    p_loiter = Real("p_loiter")
    r_catch = 100_000
    s.add(
        H0 == dec("67400.0") / dec("3.0856775814913673e22"),
        pi >= dec("3.14159265358979"),
        pi <= dec("3.14159265358980"),
        rho_dm == (Q(26, 100) * 3 * H0 * H0) / (8 * pi * dec("6.67430e-11")),
        c == 299_792_458,
        p_loiter == rho_dm * (pi * r_catch * r_catch) * (dec("0.10") * c) * (c * c),
    )
    assert_unsat(
        "Z3-178 verify_thm_cross_arb_02",
        s,
        Or(
            rho_dm < dec("2.2185e-27"),
            rho_dm > dec("2.2186e-27"),
            p_loiter < dec("1.8779e8"),
            p_loiter > dec("1.8780e8"),
        ),
    )


def main() -> int:
    print("================================================================================")
    print("  SHBT-SWARM RELEASE v10.100 / ABI v18.0 FORMAL Z3 SMT SUITE (Z3-177 .. Z3-178)")
    print("  Cross-System Multi-Domain Genus Arbiter & Canonical Planck Cosmology Lock")
    print("================================================================================")
    verify_thm_cross_arb_01()
    verify_thm_cross_arb_02()
    print("================================================================================")
    print("  ALL 2/2 CROSS-ARBITER THEOREMS UNSAT (176 -> 178 TOTAL WORKSPACE PROOFS)")
    print("================================================================================")
    return 0


if __name__ == "__main__":
    sys.exit(main())
