use core::marker::PhantomData;
use typenum::{B0, B1, Bit, Integer, IsLess, IsLessOrEqual, NonZero, U0, U1, UInt, Unsigned};

pub struct Float<Fmt, S, E, F>(PhantomData<(Fmt, S, E, F)>)
where
    Self: Fields;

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

pub trait AppendBit<B: Bit> {
    type Output: Unsigned;
}

// Starting at U0 and skipping leading zeros produces a canonical UInt.
impl AppendBit<B0> for U0 {
    type Output = U0;
}

impl AppendBit<B1> for U0 {
    type Output = U1;
}

impl<U: Unsigned, B: Bit, L: Bit> AppendBit<L> for UInt<U, B> {
    type Output = UInt<Self, L>;
}
