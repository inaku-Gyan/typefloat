use core::{
    marker::PhantomData,
    ops::{Add, Sub},
};
use typenum::{Bit, Cmp, Compare, Diff, Equal, Less, NonZero, PInt, Sum, U0, UInt, Unsigned, Z0};

use crate::float::{Fields, Float, Format};

mod add;
#[cfg(test)]
mod e5m2;
mod mul;
mod round;

pub struct Finite<Original, Exponent, Significand>(PhantomData<(Original, Exponent, Significand)>);
pub struct Special<Kind, Original>(PhantomData<(Kind, Original)>);
pub struct Zero;
pub struct Infinity;
pub struct NaN;

pub trait Decode {
    type Output;
}

pub type Decoded<T> = <T as Decode>::Output;

impl<Fmt, S, E, F> Decode for Float<Fmt, S, E, F>
where
    Fmt: Format,
    Self: Fields + DecodeExponent<Compare<E, Fmt::MaxExponentField>>,
    E: Cmp<Fmt::MaxExponentField>,
{
    type Output = <Self as DecodeExponent<Compare<E, Fmt::MaxExponentField>>>::Output;
}

pub trait DecodeExponent<Order> {
    type Output;
}

impl<Fmt, S> DecodeExponent<Less> for Float<Fmt, S, U0, U0> {
    type Output = Special<Zero, Self>;
}

impl<Fmt: Format, S, U, B> DecodeExponent<Less> for Float<Fmt, S, U0, UInt<U, B>> {
    type Output = Finite<Self, Fmt::MinExponent, UInt<U, B>>;
}

impl<Fmt, S, U, B, F> DecodeExponent<Less> for Float<Fmt, S, UInt<U, B>, F>
where
    Fmt: Format,
    U: Unsigned,
    B: Bit,
    PInt<UInt<U, B>>: Sub<Fmt::ExponentOffset>,
    Fmt::FractionUnit: Add<F>,
{
    type Output =
        Finite<Self, Diff<PInt<UInt<U, B>>, Fmt::ExponentOffset>, Sum<Fmt::FractionUnit, F>>;
}

impl<Fmt, S, E> DecodeExponent<Equal> for Float<Fmt, S, E, U0> {
    type Output = Special<Infinity, Self>;
}

impl<Fmt, S, E, U, B> DecodeExponent<Equal> for Float<Fmt, S, E, UInt<U, B>> {
    type Output = Special<NaN, Self>;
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
