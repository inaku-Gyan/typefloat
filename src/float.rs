use core::marker::PhantomData;
use typenum::{
    B0, B1, Bit, Integer, IsLess, IsLessOrEqual, N149, NonZero, P104, P150, U0, U1, U24, U255,
    U4194304, U8388608, UInt, Unsigned,
};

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

pub struct Float<Fmt, S, E, F>(PhantomData<(Fmt, S, E, F)>);

impl<Fmt, S, E, F> Float<Fmt, S, E, F>
where
    Self: Fields,
{
    /// Returns the zero-sized value of this floating-point type.
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<Fmt, S, E, F> Default for Float<Fmt, S, E, F>
where
    Self: Fields,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<Fmt, S, E, F> Copy for Float<Fmt, S, E, F> where Self: Fields {}

impl<Fmt, S, E, F> Clone for Float<Fmt, S, E, F>
where
    Self: Fields,
{
    fn clone(&self) -> Self {
        *self
    }
}

pub struct Binary32;

pub trait Format {
    type MaxExponentField: Unsigned;
    type FractionUnit: Unsigned;
    type Precision: Unsigned + NonZero;
    // The exponent scales an integer significand, including the implicit bit.
    type ExponentOffset: Integer;
    type MinExponent: Integer;
    type MaxExponent: Integer;

    type Zero<S: Bit>: Fields + Default;
    type Infinity<S: Bit>: Fields + Default;
    type NaN: Fields + Default;
}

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

pub trait Fields {
    type Sign: Bit;
    type Exponent: Unsigned;
    type Fraction: Unsigned;
}

impl<Fmt, S, E, F> Fields for Float<Fmt, S, E, F>
where
    Fmt: Format,
    S: Bit,
    E: CanonicalUnsigned + IsLessOrEqual<Fmt::MaxExponentField, Output = B1>,
    F: CanonicalUnsigned + IsLess<Fmt::FractionUnit, Output = B1>,
{
    type Sign = S;
    type Exponent = E;
    type Fraction = F;
}

trait CanonicalUnsigned: Unsigned {}

impl CanonicalUnsigned for U0 {}
impl CanonicalUnsigned for U1 {}
impl<U, B, L: Bit> CanonicalUnsigned for UInt<UInt<U, B>, L> where UInt<U, B>: CanonicalUnsigned {}
