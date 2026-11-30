//! Type-level OFP8 E4M3 numbers.

use typenum::{B0, B1, Bit, N9, P5, P10, U0, U4, U6, U7, U8, U15, Unsigned};

use crate::{
    float::{Fields, Float, Format, NaNAt, assert_format_parameters},
    formats::convert::{narrow_f32, widen_to_f32},
};

/// Format parameters for OFP8 E4M3.
pub struct E4M3Format;

impl Format for E4M3Format {
    type MaxExponentField = U15;
    // The highest exponent still encodes normal values through fraction 6.
    type TopExponent = NaNAt<U7>;
    type FractionUnit = U8;
    type Precision = U4;
    type ExponentOffset = P10;
    type MinExponent = N9;
    type MaxExponent = P5;

    type Zero<S: Bit> = Float<Self, S, U0, U0>;
    type MaxFinite<S: Bit> = Float<Self, S, U15, U6>;
    type Overflow<S: Bit> = Self::NaN;
    type NaN = Float<Self, B0, U15, U7>;
}

const _: () = assert_format_parameters::<E4M3Format>(FRACTION_BITS);

/// A type-level OFP8 E4M3 bit pattern, known as E4M3FN in ONNX.
///
/// `Sign` is a [`typenum::Bit`]. The biased `Exponent` and trailing `Fraction`
/// are unsigned typenum integers with up to 4 and 3 bits respectively. Each
/// integer uses the shortest binary representation, with `U0` for zero.
/// Use [`E4M3!`](macro@crate::formats::E4M3) to construct the type from
/// a constant expression.
///
/// The compiler checks these fields in function signatures and struct fields.
/// A standalone type alias can defer the check until it is used.
///
/// ```compile_fail
/// use typefloat::formats::E4M3;
/// use typefloat::typenum::{B0, U0, U16};
/// type Bad = E4M3<B0, U16, U0>;
/// fn take(_: Bad) {}
/// ```
///
/// ```compile_fail
/// use core::marker::PhantomData;
/// use typefloat::formats::E4M3;
/// use typefloat::typenum::{B0, U0, UInt};
/// struct Tag(PhantomData<E4M3<B0, U0, UInt<U0, B0>>>);
/// ```
///
/// Generic signatures can use `E4M3<S, E, F>: E4M3Ty` as a bound.
/// Binary arithmetic rounds to nearest, ties to even. Overflow after rounding,
/// division by zero, and arithmetic on a NaN produce the canonical NaN `0x7f`.
pub type E4M3<Sign, Exponent, Fraction> = Float<E4M3Format, Sign, Exponent, Fraction>;

/// An E4M3 type with valid, canonical fields.
pub trait E4M3Ty: Fields {
    /// The original eight-bit encoding.
    const BITS: u8;
    /// The value widened to `f32`, preserving finite values and the sign of
    /// zeros and NaNs.
    const VALUE: f32 = widen_to_f32(Self::BITS as u16, EXPONENT_BITS, FRACTION_BITS, MAX_BITS);
}

impl<S, E, F> E4M3Ty for E4M3<S, E, F>
where
    Self: Fields,
{
    const BITS: u8 =
        (Self::Sign::U8 << 7) | (Self::Exponent::U8 << FRACTION_BITS) | Self::Fraction::U8;
}

/// Constructs an [`E4M3`](type@crate::formats::E4M3) type from a concrete
/// constant expression.
///
/// `E4M3!(value)` rounds an `f32` expression to nearest, ties to even.
/// NaNs, infinities, and values beyond the finite range after rounding
/// produce the canonical NaN `0x7f`.
/// `E4M3!(saturating, value)` uses the same rounding and clamps infinities
/// and magnitudes beyond the finite range to the signed finite endpoints.
/// `E4M3!(bits, value)` takes the original `u8` encoding, including signed
/// zeros and both NaN encodings.
///
/// ```
/// use typefloat::formats::{E4M3, E4M3Ty};
/// use typefloat::typenum::{Sum, assert_type_eq};
///
/// type Max = E4M3!(bits, 0x7e);
/// assert_type_eq!(E4M3!(464.0), Max);
/// assert_type_eq!(Sum<Max, E4M3!(16.0)>, Max);
/// assert_eq!(Max::VALUE, 448.0);
/// ```
///
/// ```compile_fail
/// use typefloat::formats::{E4M3, E4M3Ty};
/// let _ = <E4M3!(bits, 0x100) as E4M3Ty>::BITS;
/// ```
#[macro_export]
macro_rules! E4M3 {
    (bits, $bits:expr $(,)?) => {
        $crate::__float_bits!(E4M3, ::core::primitive::u8, $bits;
            7;
            6, 5, 4, 3;
            2, 1, 0
        )
    };

    (saturating, $value:expr $(,)?) => {
        $crate::E4M3!(bits, $crate::__private::e4m3_bits_from_f32($value, true))
    };

    ($value:expr $(,)?) => {
        $crate::E4M3!(bits, $crate::__private::e4m3_bits_from_f32($value, false))
    };
}

const EXPONENT_BITS: u32 = 4;
const FRACTION_BITS: u32 = 3;
const MAX_BITS: u16 = <<E4M3Format as Format>::MaxFinite<B0> as E4M3Ty>::BITS as u16;
const NAN_BITS: u16 = <<E4M3Format as Format>::NaN as E4M3Ty>::BITS as u16;
const OVERFLOW_BITS: [u16; 2] = [
    <<E4M3Format as Format>::Overflow<B0> as E4M3Ty>::BITS as u16,
    <<E4M3Format as Format>::Overflow<B1> as E4M3Ty>::BITS as u16,
];

// `E4M3!` calls this helper through `$crate::__private` in downstream crates.
pub const fn e4m3_bits_from_f32(value: f32, saturating: bool) -> u8 {
    let overflow = if saturating {
        [
            MAX_BITS,
            <<E4M3Format as Format>::MaxFinite<B1> as E4M3Ty>::BITS as u16,
        ]
    } else {
        OVERFLOW_BITS
    };
    narrow_f32(
        value,
        EXPONENT_BITS,
        FRACTION_BITS,
        MAX_BITS,
        NAN_BITS,
        overflow,
    ) as u8
}
