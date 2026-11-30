use core::{
    marker::PhantomData,
    ops::{Add, Sub},
};
use typenum::{Bit, Cmp, Compare, Diff, Equal, Less, NonZero, PInt, Sum, U0, UInt, Unsigned, Z0};

use crate::float::{Fields, Float, Format};

mod add;
mod div;
mod mul;
mod round;
mod sign;

pub struct Finite<Original, Exponent, Significand>(PhantomData<(Original, Exponent, Significand)>);
pub struct Special<Kind, Original>(PhantomData<(Kind, Original)>);
pub struct Zero;
pub struct Infinity;
pub struct NaN;

pub trait EncodeSpecial<Fmt: Format, S: Bit> {
    type Output: Fields + Default;
}

impl<Fmt: Format, S: Bit> EncodeSpecial<Fmt, S> for Zero {
    type Output = Fmt::Zero<S>;
}

impl<Fmt: Format, S: Bit> EncodeSpecial<Fmt, S> for Infinity {
    type Output = Fmt::Infinity<S>;
}

impl<Fmt: Format, S: Bit> EncodeSpecial<Fmt, S> for NaN {
    type Output = Fmt::NaN;
}

pub trait Decode: Fields {
    type Output;
}

pub type Decoded<T> = <T as Decode>::Output;

impl<Fmt, S, E, F> Decode for Float<Fmt, S, E, F>
where
    Fmt: Format,
    Self: Fields,
    E: Cmp<Fmt::MaxExponentField>,
    (E, F): DecodeExponent<Fmt, Self, Compare<E, Fmt::MaxExponentField>>,
{
    type Output = <(E, F) as DecodeExponent<Fmt, Self, Compare<E, Fmt::MaxExponentField>>>::Output;
}

// Matching the fields keeps the classifier independent of the Float bounds,
// which can recurse while the compiler infers arithmetic operands.
pub trait DecodeExponent<Fmt, Original, Order> {
    type Output;
}

impl<Fmt, Original> DecodeExponent<Fmt, Original, Less> for (U0, U0) {
    type Output = Special<Zero, Original>;
}

impl<Fmt: Format, Original, U, B> DecodeExponent<Fmt, Original, Less> for (U0, UInt<U, B>) {
    type Output = Finite<Original, Fmt::MinExponent, UInt<U, B>>;
}

impl<Fmt, Original, U, B, F> DecodeExponent<Fmt, Original, Less> for (UInt<U, B>, F)
where
    Fmt: Format,
    U: Unsigned,
    B: Bit,
    PInt<UInt<U, B>>: Sub<Fmt::ExponentOffset>,
    Fmt::FractionUnit: Add<F>,
{
    type Output =
        Finite<Original, Diff<PInt<UInt<U, B>>, Fmt::ExponentOffset>, Sum<Fmt::FractionUnit, F>>;
}

impl<Fmt, Original, E> DecodeExponent<Fmt, Original, Equal> for (E, U0) {
    type Output = Special<Infinity, Original>;
}

impl<Fmt, Original, E, U, B> DecodeExponent<Fmt, Original, Equal> for (E, UInt<U, B>) {
    type Output = Special<NaN, Original>;
}

pub trait ToUnsigned {
    type Output: Unsigned;
}

impl ToUnsigned for Z0 {
    type Output = U0;
}

impl<U: Unsigned + NonZero> ToUnsigned for PInt<U> {
    type Output = U;
}

pub type UnsignedOf<T> = <T as ToUnsigned>::Output;
