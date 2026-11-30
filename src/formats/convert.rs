const F32_FRACTION_BITS: u32 = 23;
const F32_EXPONENT_BIAS: i32 = 127;
const F32_FRACTION_MASK: u32 = (1 << F32_FRACTION_BITS) - 1;

// Narrow to an IEEE-style binary encoding with at most 16 total bits and an
// exponent no wider than f32's. The caller supplies the fixed NaN bit pattern.
pub(super) const fn narrow_f32(
    value: f32,
    exponent_bits: u32,
    fraction_bits: u32,
    nan: u16,
) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 31) as u16) << (exponent_bits + fraction_bits);
    let exponent_field = (bits >> F32_FRACTION_BITS) & 0xff;
    let fraction = bits & F32_FRACTION_MASK;
    let max_exponent_field = (1u16 << exponent_bits) - 1;
    let infinity = max_exponent_field << fraction_bits;

    if exponent_field == 0xff {
        return if fraction == 0 { sign | infinity } else { nan };
    }

    let (significand, exponent) = if exponent_field == 0 {
        (fraction, 1 - F32_EXPONENT_BIAS)
    } else {
        (
            (1 << F32_FRACTION_BITS) | fraction,
            exponent_field as i32 - F32_EXPONENT_BIAS,
        )
    };
    let bias = (max_exponent_field >> 1) as i32;
    if exponent > bias {
        return sign | infinity;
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

    // Adding the rounded significand accounts for the hidden bit and any
    // carry into the next exponent, including into the infinity encoding.
    sign | (exponent_before_hidden_bit + rounded as u16)
}

pub(super) const fn widen_e5_to_f32(bits: u16, fraction_bits: u32) -> f32 {
    const EXPONENT_BIAS: i32 = 15;
    const MAX_EXPONENT_FIELD: u16 = 0x1f;

    let sign = ((bits >> (5 + fraction_bits)) as u32) << 31;
    let exponent = (bits >> fraction_bits) & MAX_EXPONENT_FIELD;
    let fraction = (bits & ((1 << fraction_bits) - 1)) as u32;
    let wide_fraction = fraction << (F32_FRACTION_BITS - fraction_bits);

    let magnitude = match exponent {
        0 => {
            // Each subnormal is an exact multiple of 2^(1 - bias - fraction_bits).
            let unit_exponent = (F32_EXPONENT_BIAS + 1 - EXPONENT_BIAS) as u32 - fraction_bits;
            let unit = f32::from_bits(unit_exponent << F32_FRACTION_BITS);
            (fraction as f32 * unit).to_bits()
        }
        MAX_EXPONENT_FIELD => f32::INFINITY.to_bits() | wide_fraction,
        _ => {
            let wide_exponent = exponent as i32 - EXPONENT_BIAS + F32_EXPONENT_BIAS;
            ((wide_exponent as u32) << F32_FRACTION_BITS) | wide_fraction
        }
    };
    f32::from_bits(sign | magnitude)
}
