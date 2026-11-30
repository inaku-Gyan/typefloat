const F32_FRACTION_BITS: u32 = 23;
const F32_EXPONENT_BIAS: i32 = 127;
const F32_FRACTION_MASK: u32 = (1 << F32_FRACTION_BITS) - 1;

// The destination has at most 16 bits and a bias derived from its exponent
// width. The caller supplies its positive finite limit and overflow results.
pub(super) const fn narrow_f32(
    value: f32,
    exponent_bits: u32,
    fraction_bits: u32,
    max_finite: u16,
    nan: u16,
    overflow: [u16; 2],
) -> u16 {
    let bits = value.to_bits();
    let sign_bit = (bits >> 31) as usize;
    let sign = (sign_bit as u16) << (exponent_bits + fraction_bits);
    let exponent_field = (bits >> F32_FRACTION_BITS) & 0xff;
    let fraction = bits & F32_FRACTION_MASK;
    let overflow = overflow[sign_bit];

    if exponent_field == 0xff {
        return if fraction == 0 { overflow } else { nan };
    }

    let (significand, exponent) = if exponent_field == 0 {
        (fraction, 1 - F32_EXPONENT_BIAS)
    } else {
        (
            (1 << F32_FRACTION_BITS) | fraction,
            exponent_field as i32 - F32_EXPONENT_BIAS,
        )
    };
    let bias = (1 << (exponent_bits - 1)) - 1;
    let max_normal_exponent = (max_finite >> fraction_bits) as i32 - bias;
    if exponent > max_normal_exponent {
        return overflow;
    }

    let min_normal_exponent = 1 - bias;
    let precision_shift = F32_FRACTION_BITS - fraction_bits;
    let (shift, exponent_before_hidden_bit) = if exponent < min_normal_exponent {
        (precision_shift + (min_normal_exponent - exponent) as u32, 0)
    } else {
        (
            precision_shift,
            ((exponent + bias - 1) as u16) << fraction_bits,
        )
    };
    // No 24-bit significand reaches a midpoint at a shift greater than 24.
    if shift > F32_FRACTION_BITS + 1 {
        return sign;
    }

    let retained = significand >> shift;
    let discarded = significand & ((1 << shift) - 1);
    let midpoint = 1 << (shift - 1);
    let increment = discarded > midpoint || (discarded == midpoint && retained & 1 != 0);
    let rounded = retained + increment as u32;

    let magnitude = exponent_before_hidden_bit + rounded as u16;
    if magnitude > max_finite {
        overflow
    } else {
        sign | magnitude
    }
}

// Even the smallest source subnormal must be normal in f32. Encodings above
// the positive finite limit carry an infinity or a NaN payload.
pub(super) const fn widen_to_f32(
    bits: u16,
    exponent_bits: u32,
    fraction_bits: u32,
    max_finite: u16,
) -> f32 {
    let sign_shift = exponent_bits + fraction_bits;
    let sign = ((bits >> sign_shift) as u32) << 31;
    let magnitude = bits & ((1 << sign_shift) - 1);
    let exponent = magnitude >> fraction_bits;
    let fraction = (magnitude & ((1 << fraction_bits) - 1)) as u32;
    let wide_fraction = fraction << (F32_FRACTION_BITS - fraction_bits);
    let bias = (1 << (exponent_bits - 1)) - 1;

    let wide_magnitude = if magnitude > max_finite {
        f32::INFINITY.to_bits() | wide_fraction
    } else if exponent == 0 {
        // Each subnormal is an exact multiple of 2^(1 - bias - fraction_bits).
        let unit_exponent = (F32_EXPONENT_BIAS + 1 - bias) as u32 - fraction_bits;
        let unit = f32::from_bits(unit_exponent << F32_FRACTION_BITS);
        (fraction as f32 * unit).to_bits()
    } else {
        let wide_exponent = exponent as i32 - bias + F32_EXPONENT_BIAS;
        ((wide_exponent as u32) << F32_FRACTION_BITS) | wide_fraction
    };
    f32::from_bits(sign | wide_magnitude)
}
