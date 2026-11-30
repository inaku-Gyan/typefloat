//! Type-level OFP8 E5M2 numbers.

#[doc(inline)]
pub use crate::{E5M2, E5M2Ty};

pub(crate) mod encoding {
    use typenum::{B0, Bit, N16, P13, P17, U0, U2, U3, U4, U31, Unsigned};

    use crate::float::{Fields, Float, Format};

    /// Format parameters for OFP8 E5M2.
    pub struct E5M2Format;

    impl Format for E5M2Format {
        type MaxExponentField = U31;
        type FractionUnit = U4;
        type Precision = U3;
        type ExponentOffset = P17;
        type MinExponent = N16;
        type MaxExponent = P13;

        type Zero<S: Bit> = Float<Self, S, U0, U0>;
        type Infinity<S: Bit> = Float<Self, S, U31, U0>;
        type NaN = Float<Self, B0, U31, U2>;
    }

    /// A type-level OFP8 E5M2 bit pattern.
    ///
    /// `Sign` is a [`typenum::Bit`]. The biased `Exponent` and trailing `Fraction`
    /// are unsigned typenum integers with up to 5 and 2 bits respectively. Each
    /// integer uses the shortest binary representation, with `U0` for zero.
    /// Use [`E5M2!`](macro@crate::E5M2) to construct the type from a constant expression.
    ///
    /// The compiler checks these fields in function signatures and struct fields.
    /// A standalone type alias can defer the check until it is used.
    ///
    /// ```compile_fail
    /// use typefloat::{E5M2, typenum::{B0, U0, U32}};
    /// type Bad = E5M2<B0, U32, U0>;
    /// fn take(_: Bad) {}
    /// ```
    ///
    /// ```compile_fail
    /// use core::marker::PhantomData;
    /// use typefloat::{E5M2, typenum::{B0, U0, UInt}};
    /// struct Tag(PhantomData<E5M2<B0, U0, UInt<U0, B0>>>);
    /// ```
    ///
    /// Generic signatures can use `E5M2<S, E, F>: E5M2Ty` as a bound.
    ///
    /// Binary arithmetic rounds to nearest, ties to even. Overflow produces signed
    /// infinity, and arithmetic NaNs use the fixed encoding `0x7e`.
    pub type E5M2<Sign, Exponent, Fraction> = Float<E5M2Format, Sign, Exponent, Fraction>;

    /// An E5M2 type with valid, canonical fields.
    pub trait E5M2Ty: Fields {
        /// The original eight-bit encoding.
        const BITS: u8;
        /// The value widened to `f32`, preserving finite values exactly as well as
        /// the sign of zero, infinities, and NaN sign and payload bits.
        const VALUE: f32 = f32_from_e5m2_bits(Self::BITS);
    }

    impl<S, E, F> E5M2Ty for E5M2<S, E, F>
    where
        Self: Fields,
    {
        const BITS: u8 =
            (Self::Sign::U8 << 7) | (Self::Exponent::U8 << FRACTION_BITS) | Self::Fraction::U8;
    }

    /// Constructs an [`E5M2`](type@crate::E5M2) type from a concrete constant expression.
    ///
    /// `E5M2!(value)` rounds an `f32` expression to nearest, ties to even, with
    /// signed infinity on overflow and `0x7e` for NaN.
    /// `E5M2!(bits value)` takes the original `u8` encoding, including signed zero
    /// and NaN payloads.
    ///
    /// ```
    /// use typefloat::formats::e5m2::{E5M2, E5M2Ty};
    /// use typefloat::typenum::{Prod, assert_type_eq};
    ///
    /// type Half = E5M2!(0.5);
    /// type Quarter = Prod<Half, Half>;
    /// assert_type_eq!(Quarter, E5M2!(bits 0x34));
    /// assert_eq!(Quarter::BITS, 0x34);
    /// assert_eq!(Quarter::VALUE, 0.25);
    /// ```
    ///
    /// ```compile_fail
    /// use typefloat::{E5M2, E5M2Ty};
    /// let _ = <E5M2!(bits 0x100) as E5M2Ty>::BITS;
    /// ```
    #[macro_export]
    macro_rules! E5M2 {
    (bits $bits:expr $(,)?) => {
        $crate::__float_bits!(E5M2, ::core::primitive::u8, $bits;
            7;
            6, 5, 4, 3, 2;
            1, 0
        )
    };

    ($value:expr $(,)?) => {
        $crate::E5M2!(bits $crate::__private::e5m2_bits_from_f32($value))
    };
}

    const FRACTION_BITS: u32 = 2;
    const FRACTION_MASK: u8 = (1 << FRACTION_BITS) - 1;
    const MAX_EXPONENT_FIELD: u8 = 0x1f;
    const EXPONENT_BIAS: i32 = 15;
    const MIN_NORMAL_EXPONENT: i32 = 1 - EXPONENT_BIAS;
    const MAX_NORMAL_EXPONENT: i32 = MAX_EXPONENT_FIELD as i32 - 1 - EXPONENT_BIAS;
    const INFINITY_BITS: u8 = MAX_EXPONENT_FIELD << FRACTION_BITS;
    const NAN_BITS: u8 = <<E5M2Format as Format>::NaN as E5M2Ty>::BITS;

    const F32_FRACTION_BITS: u32 = 23;
    const F32_EXPONENT_BIAS: i32 = 127;

    const fn f32_from_e5m2_bits(bits: u8) -> f32 {
        let sign = ((bits >> 7) as u32) << 31;
        let exponent = (bits >> FRACTION_BITS) & MAX_EXPONENT_FIELD;
        let fraction = (bits & FRACTION_MASK) as u32;
        let wide_fraction = fraction << (F32_FRACTION_BITS - FRACTION_BITS);

        let magnitude = match exponent {
            // E5M2 subnormals are integer multiples of 2^-16.
            0 => (fraction as f32 / 65_536.0).to_bits(),
            MAX_EXPONENT_FIELD => f32::INFINITY.to_bits() | wide_fraction,
            _ => {
                let wide_exponent = exponent as i32 - EXPONENT_BIAS + F32_EXPONENT_BIAS;
                ((wide_exponent as u32) << F32_FRACTION_BITS) | wide_fraction
            }
        };
        f32::from_bits(sign | magnitude)
    }

    // `E5M2!(value)` expands to a call through `$crate::__private` in downstream
    // crates, so this function needs public visibility.
    pub const fn e5m2_bits_from_f32(value: f32) -> u8 {
        let bits = value.to_bits();
        let sign = ((bits >> 31) as u8) << 7;
        let exponent_field = (bits >> F32_FRACTION_BITS) & 0xff;
        let fraction = bits & ((1 << F32_FRACTION_BITS) - 1);

        if exponent_field == 0xff {
            return if fraction == 0 {
                sign | INFINITY_BITS
            } else {
                NAN_BITS
            };
        }

        let exponent = exponent_field as i32 - F32_EXPONENT_BIAS;
        // Values below half the smallest E5M2 subnormal round to signed zero.
        if exponent < MIN_NORMAL_EXPONENT - FRACTION_BITS as i32 - 1 {
            return sign;
        }
        if exponent > MAX_NORMAL_EXPONENT {
            return sign | INFINITY_BITS;
        }

        let precision_shift = F32_FRACTION_BITS - FRACTION_BITS;
        let (shift, exponent_bits) = if exponent < MIN_NORMAL_EXPONENT {
            (precision_shift + (MIN_NORMAL_EXPONENT - exponent) as u32, 0)
        } else {
            let exponent_before_hidden_bit = (exponent + EXPONENT_BIAS - 1) as u8;
            (precision_shift, exponent_before_hidden_bit << FRACTION_BITS)
        };

        let significand = (1 << F32_FRACTION_BITS) | fraction;
        let retained = significand >> shift;
        let discarded = significand & ((1 << shift) - 1);
        let midpoint = 1 << (shift - 1);
        let increment = discarded > midpoint || (discarded == midpoint && retained & 1 != 0);
        let rounded = retained + increment as u32;

        // The rounded significand includes the hidden bit and carries into the
        // exponent when it reaches the next binade (or the infinity encoding).
        sign | (exponent_bits + rounded as u8)
    }
}
