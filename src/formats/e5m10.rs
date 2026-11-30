//! Type-level IEEE 754 binary16 numbers.

use typenum::{B0, B1, Bit, N24, P5, P25, U0, U11, U30, U31, U512, U1023, U1024, Unsigned};

use crate::{
    float::{Fields, Float, Format, IeeeTopExponent, assert_format_parameters},
    formats::convert::{narrow_f32, widen_to_f32},
};

/// Format parameters for IEEE 754 binary16.
pub struct E5M10Format;

impl Format for E5M10Format {
    type MaxExponentField = U31;
    type TopExponent = IeeeTopExponent;
    type FractionUnit = U1024;
    type Precision = U11;
    type ExponentOffset = P25;
    type MinExponent = N24;
    type MaxExponent = P5;

    type Zero<S: Bit> = Float<Self, S, U0, U0>;
    type MaxFinite<S: Bit> = Float<Self, S, U30, U1023>;
    type Overflow<S: Bit> = Float<Self, S, U31, U0>;
    type NaN = Float<Self, B0, U31, U512>;
}

const _: () = assert_format_parameters::<E5M10Format>(FRACTION_BITS);

/// A type-level IEEE binary16 bit pattern, also available as [`F16`](type@crate::F16).
///
/// `Sign` is a [`typenum::Bit`]. The biased `Exponent` and trailing `Fraction`
/// are unsigned typenum integers with up to 5 and 10 bits respectively. Each
/// integer uses the shortest binary representation, with `U0` for zero.
/// Use [`E5M10!`](macro@crate::formats::E5M10) to construct the type from
/// a constant expression.
///
/// The compiler checks these fields in function signatures and struct fields.
/// A standalone type alias can defer the check until it is used.
///
/// ```compile_fail
/// use typefloat::formats::E5M10;
/// use typefloat::typenum::{B0, U0, U32};
/// type Bad = E5M10<B0, U32, U0>;
/// fn take(_: Bad) {}
/// ```
///
/// ```compile_fail
/// use core::marker::PhantomData;
/// use typefloat::formats::E5M10;
/// use typefloat::typenum::{B0, U0, UInt};
/// struct Tag(PhantomData<E5M10<B0, U0, UInt<U0, B0>>>);
/// ```
///
/// Generic signatures can use `E5M10<S, E, F>: E5M10Ty` as a bound.
/// Binary arithmetic rounds to nearest, ties to even. Overflow produces signed
/// infinity, and arithmetic NaNs use the fixed encoding `0x7e00`.
pub type E5M10<Sign, Exponent, Fraction> = Float<E5M10Format, Sign, Exponent, Fraction>;

/// An E5M10 type with valid, canonical fields.
pub trait E5M10Ty: Fields {
    /// The original IEEE binary16 bit pattern.
    const BITS: u16;
    /// The value widened to `f32`, preserving finite values exactly as well as
    /// the sign of zero, infinities, and NaN sign and payload bits.
    const VALUE: f32 = widen_to_f32(Self::BITS, EXPONENT_BITS, FRACTION_BITS, MAX_BITS);
}

impl<S, E, F> E5M10Ty for E5M10<S, E, F>
where
    Self: Fields,
{
    const BITS: u16 = ((Self::Sign::U8 as u16) << 15)
        | (Self::Exponent::U16 << FRACTION_BITS)
        | Self::Fraction::U16;
}

/// Constructs an [`E5M10`](type@crate::formats::E5M10) type from a concrete
/// constant expression.
///
/// `E5M10!(value)` rounds an `f32` expression to nearest, ties to even, with
/// signed infinity on overflow and `0x7e00` for NaN.
/// `E5M10!(bits, value)` takes the original `u16` encoding, including signed zero
/// and NaN payloads. [`F16!`](macro@crate::F16) is an alias for this macro.
///
/// ```
/// use typefloat::formats::{E5M10, E5M10Ty};
/// use typefloat::typenum::{Prod, assert_type_eq};
///
/// type Half = E5M10!(0.5);
/// type Quarter = Prod<Half, Half>;
/// assert_type_eq!(Quarter, E5M10!(bits, 0x3400));
/// assert_eq!(Quarter::BITS, 0x3400);
/// assert_eq!(Quarter::VALUE, 0.25);
/// ```
///
/// ```compile_fail
/// use typefloat::formats::{E5M10, E5M10Ty};
/// let _ = <E5M10!(bits, 0x1_0000) as E5M10Ty>::BITS;
/// ```
#[macro_export]
macro_rules! E5M10 {
    (bits, $bits:expr $(,)?) => {
        $crate::__float_bits!(E5M10, ::core::primitive::u16, $bits;
            15;
            14, 13, 12, 11, 10;
            9, 8, 7, 6, 5, 4, 3, 2, 1, 0
        )
    };

    ($value:expr $(,)?) => {
        $crate::E5M10!(bits, $crate::__private::e5m10_bits_from_f32($value))
    };
}

const EXPONENT_BITS: u32 = 5;
const FRACTION_BITS: u32 = 10;
const MAX_BITS: u16 = <<E5M10Format as Format>::MaxFinite<B0> as E5M10Ty>::BITS;
const NAN_BITS: u16 = <<E5M10Format as Format>::NaN as E5M10Ty>::BITS;
const OVERFLOW_BITS: [u16; 2] = [
    <<E5M10Format as Format>::Overflow<B0> as E5M10Ty>::BITS,
    <<E5M10Format as Format>::Overflow<B1> as E5M10Ty>::BITS,
];

// Downstream expansion of `E5M10!(value)` calls this through `$crate::__private`.
pub const fn e5m10_bits_from_f32(value: f32) -> u16 {
    narrow_f32(
        value,
        EXPONENT_BITS,
        FRACTION_BITS,
        MAX_BITS,
        NAN_BITS,
        OVERFLOW_BITS,
    )
}
