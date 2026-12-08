//! `crates/shbt-swarm-courier/src/math.rs`
//! Pure `#![no_std]` mathematical primitives (no external `libm` dependency).

#![forbid(unsafe_code)]

#[inline(always)]
pub const fn abs_f64(x: f64) -> f64 {
    if x < 0.0 {
        -x
    } else {
        x
    }
}

#[inline]
pub fn sqrt_f64(x: f64) -> f64 {
    if x <= 0.0 || !x.is_finite() {
        return if x == 0.0 { 0.0 } else { f64::NAN };
    }
    let bits = x.to_bits();
    let exp_biased = ((bits >> 52) & 0x7FF) as i32 - 1023;
    let half_exp = exp_biased / 2;
    let seed_exp = ((half_exp + 1023) as u64) << 52;
    let mant_mask = (1u64 << 52) - 1;
    let seed_bits = seed_exp | ((bits & mant_mask) >> 1);
    let mut y = f64::from_bits(seed_bits);
    let mut i = 0;
    while i < 8 {
        y = 0.5 * (y + x / y);
        i += 1;
    }
    y
}

#[inline]
pub fn exp_f64(x: f64) -> f64 {
    if !x.is_finite() {
        return if x.is_nan() {
            f64::NAN
        } else if x > 0.0 {
            f64::INFINITY
        } else {
            0.0
        };
    }
    if x < -745.0 {
        return 0.0;
    }
    if x > 709.78 {
        return f64::INFINITY;
    }
    let ln2 = core::f64::consts::LN_2;
    let k_real = x / ln2;
    let k = if k_real >= 0.0 {
        (k_real + 0.5) as i32
    } else {
        (k_real - 0.5) as i32
    };
    let r = x - (k as f64) * ln2;

    // 18-term Taylor series for exp(r) on |r| <= ln(2)/2.
    let mut sum = 1.0;
    let mut term = 1.0;
    let mut n = 1;
    while n <= 18 {
        term *= r / (n as f64);
        sum += term;
        n += 1;
    }

    // Scale by 2^k safely across arbitrary exponent ranges.
    if k >= 1023 {
        sum * f64::from_bits(((1022 + 1023) as u64) << 52) * f64::from_bits((((k - 1022) + 1023) as u64) << 52)
    } else if k <= -1022 {
        let shift = (-1000i32).max(k);
        let rem = k - shift;
        let p1 = f64::from_bits(((shift + 1023) as u64) << 52);
        let p2 = f64::from_bits(((rem + 1023) as u64) << 52);
        (sum * p1) * p2
    } else {
        sum * f64::from_bits((((k + 1023) as i64) as u64) << 52)
    }
}

#[inline]
pub fn ln_f64(x: f64) -> f64 {
    if x <= 0.0 || !x.is_finite() {
        return if x == 0.0 {
            f64::NEG_INFINITY
        } else if x.is_infinite() && x > 0.0 {
            f64::INFINITY
        } else {
            f64::NAN
        };
    }
    let bits = x.to_bits();
    let exp_unbiased = (((bits >> 52) & 0x7FF) as i32) - 1023;
    let m = f64::from_bits((bits & ((1u64 << 52) - 1)) | (1023u64 << 52));
    // Rebalance m into [sqrt(0.5), sqrt(2)] for rapid series convergence.
    let (m_adj, k_adj) = if m > core::f64::consts::SQRT_2 {
        (m * 0.5, exp_unbiased + 1)
    } else {
        (m, exp_unbiased)
    };
    let u = (m_adj - 1.0) / (m_adj + 1.0);
    let u2 = u * u;
    let mut term = u;
    let mut sum = 0.0;
    let mut denom = 1.0;
    let mut i = 0;
    while i < 16 {
        sum += term / denom;
        term *= u2;
        denom += 2.0;
        i += 1;
    }
    2.0 * sum + (k_adj as f64) * core::f64::consts::LN_2
}

#[inline]
pub fn cosh_f64(x: f64) -> f64 {
    let ax = abs_f64(x);
    if ax > 709.0 {
        return f64::INFINITY;
    }
    let e_pos = exp_f64(ax);
    0.5 * (e_pos + 1.0 / e_pos)
}

#[inline]
pub fn sech2_f64(x: f64) -> f64 {
    let ax = abs_f64(x);
    if ax > 360.0 {
        return 0.0;
    }
    let c = cosh_f64(ax);
    1.0 / (c * c)
}

#[inline]
pub fn ceil_u64(x: f64) -> u64 {
    if x <= 0.0 || !x.is_finite() {
        return 0;
    }
    let f = x as u64;
    if (f as f64) < x {
        f.saturating_add(1)
    } else {
        f
    }
}

#[inline]
pub fn powf_pos(base: f64, exp: f64) -> f64 {
    if base <= 0.0 || !base.is_finite() || !exp.is_finite() {
        return if base == 0.0 && exp > 0.0 { 0.0 } else { f64::NAN };
    }
    exp_f64(exp * ln_f64(base))
}

#[inline]
pub fn acosh_f64(x: f64) -> f64 {
    if x < 1.0 || !x.is_finite() {
        return f64::NAN;
    }
    ln_f64(x + sqrt_f64(x * x - 1.0))
}
