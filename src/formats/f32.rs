use typenum::{B0, Bit, N149, P104, P150, U0, U24, U255, U4194304, U8388608, Unsigned};

use crate::float::{Fields, Float, Format};

use Binary32Format as E8M23Format;

/// Format parameters for IEEE 754 binary32.
pub struct Binary32Format;

impl Format for Binary32Format {
    type MaxExponentField = U255;
    type FractionUnit = U8388608;
    type Precision = U24;
    type ExponentOffset = P150;
    type MinExponent = N149;
    type MaxExponent = P104;

    type Zero<S: Bit> = Float<Self, S, U0, U0>;
    type Infinity<S: Bit> = Float<Self, S, U255, U0>;
    type NaN = Float<Self, B0, U255, U4194304>;
}

/// A type-level IEEE binary32 bit pattern.
///
/// `Sign` is a [`typenum::Bit`]. The biased `Exponent` and trailing `Fraction`
/// are unsigned typenum integers with up to 8 and 23 bits respectively.
/// Use [`F32!`](macro@crate::F32) to construct the type from a constant expression.
///
/// Addition and multiplication round to nearest, ties to even. Overflow
/// produces signed infinity, and NaN results use the fixed encoding `0x7fc0_0000`.
pub type F32<Sign, Exponent, Fraction> = Float<E8M23Format, Sign, Exponent, Fraction>;

/// A binary32 type with valid, canonical fields.
///
/// Exponent and fraction fields must fit the format's bit widths.
///
/// ```compile_fail
/// use typefloat::{F32, F32Ty, typenum::{B0, U0, U256}};
/// let _ = <F32<B0, U256, U0> as F32Ty>::BITS;
/// ```
///
/// Each integer field uses the shortest binary representation, with `U0` for zero.
///
/// ```compile_fail
/// use typefloat::{F32, F32Ty, typenum::{B0, U0, UInt}};
/// let _ = <F32<B0, U0, UInt<U0, B0>> as F32Ty>::BITS;
/// ```
pub trait F32Ty: Fields {
    /// The original IEEE binary32 bit pattern.
    const BITS: u32;
    /// The primitive `f32` with the same bit pattern.
    const VALUE: f32 = f32::from_bits(Self::BITS);
}

impl<S, E, F> F32Ty for F32<S, E, F>
where
    Self: Fields,
{
    const BITS: u32 =
        ((Self::Sign::U8 as u32) << 31) | (Self::Exponent::U32 << 23) | Self::Fraction::U32;
}

/// Constructs a [`F32`](type@crate::F32) type from a concrete constant expression.
///
/// `F32!(value)` uses the bit pattern of an `f32` expression.
/// `F32!(bits value)` takes the original `u32` encoding, including signed zero
/// and NaN payloads.
///
/// ```
/// use typefloat::{F32, F32Ty, typenum::{Prod, assert_type_eq}};
///
/// type Half = F32!(0.5);
/// type Quarter = Prod<Half, Half>;
/// assert_type_eq!(Quarter, F32!(bits 0x3e80_0000));
/// assert_eq!(Quarter::BITS, 0x3e80_0000);
/// assert_eq!(Quarter::VALUE, 0.25);
/// ```
///
/// ```compile_fail
/// use typefloat::{F32, F32Ty};
/// let _ = <F32!(bits 0x1_0000_0000) as F32Ty>::BITS;
/// ```
#[macro_export]
macro_rules! F32 {
    (bits $bits:expr $(,)?) => {
        $crate::__float_bits!(F32, ::core::primitive::u32, $bits;
            31;
            30, 29, 28, 27, 26, 25, 24, 23;
            22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11,
            10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0
        )
    };

    ($value:expr $(,)?) => {
        $crate::F32!(bits {
            let value: ::core::primitive::f32 = $value;
            value.to_bits()
        })
    };
}
