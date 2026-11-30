use typenum::{B0, Bit, N149, P104, P150, U0, U24, U255, U4194304, U8388608, Unsigned};

use crate::float::{Fields, Float, Format};

/// The format parameters for IEEE 754 single precision.
pub struct Binary32;

impl Format for Binary32 {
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
/// The sign is a [`typenum::Bit`]. The biased exponent and trailing fraction
/// are unsigned typenum integers, limited to 8 and 23 bits respectively.
/// [`F32!`](macro@crate::F32) constructs the fields from a constant expression.
pub type F32<Sign, Exponent, Fraction> = Float<Binary32, Sign, Exponent, Fraction>;

/// A binary32 type with valid, canonical fields.
///
/// Out-of-range fields are rejected.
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
/// `F32!(value)` accepts an `f32` expression. `F32!(bits value)` accepts the
/// original bit pattern as a `u32`, including signed zero and NaN payloads.
///
/// ```
/// use typefloat::{F32, F32Ty};
///
/// type NegativeZero = F32!(-0.0);
/// type Nan = F32!(bits 0x7fc0_0001);
/// assert_eq!(NegativeZero::BITS, 0x8000_0000);
/// assert_eq!(Nan::VALUE.to_bits(), 0x7fc0_0001);
/// ```
#[macro_export]
macro_rules! F32 {
    (bits $bits:expr $(,)?) => {
        $crate::F32<
            $crate::__float_bits!(bit $bits; 31),
            $crate::__float_bits!(uint $bits; 30, 29, 28, 27, 26, 25, 24, 23),
            $crate::__float_bits!(uint $bits;
                22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11,
                10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0
            ),
        >
    };

    ($value:expr $(,)?) => {
        $crate::F32!(bits {
            let value: ::core::primitive::f32 = $value;
            value.to_bits()
        })
    };
}
