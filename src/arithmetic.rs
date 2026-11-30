use core::{
    marker::PhantomData,
    ops::{Add, Sub},
};
use typenum::{Bit, Cmp, Compare, Diff, NonZero, PInt, Sum, U0, Unsigned, Z0};

use crate::float::{
    ClassOf, ClassifyExponent, Fields, Float, Format, Infinity, NaN, Normal, Subnormal, Zero,
};

mod add;
mod cast;
mod div;
mod mul;
mod round;
mod sign;

pub struct Finite<Original, Exponent, Significand>(PhantomData<(Original, Exponent, Significand)>);
pub struct Special<Kind, Original>(PhantomData<(Kind, Original)>);

pub trait EncodeSpecial<Fmt: Format, S: Bit, Overflow = <Fmt as Format>::Overflow<S>> {
    type Output: Fields + Default;
}

impl<Fmt: Format, S: Bit, Overflow> EncodeSpecial<Fmt, S, Overflow> for Zero {
    type Output = Fmt::Zero<S>;
}

impl<Fmt: Format, S: Bit, Overflow: Fields + Default> EncodeSpecial<Fmt, S, Overflow> for Infinity {
    type Output = Overflow;
}

impl<Fmt: Format, S: Bit, Overflow> EncodeSpecial<Fmt, S, Overflow> for NaN {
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
    (E, F): ClassifyExponent<Compare<E, Fmt::MaxExponentField>, Fmt::TopExponent>
        + DecodeFields<Fmt, Self, ClassOf<Fmt, E, F>>,
{
    type Output = <(E, F) as DecodeFields<Fmt, Self, ClassOf<Fmt, E, F>>>::Output;
}

pub trait DecodeFields<Fmt, Original, Class> {
    type Output;
}

impl<Fmt, Original, E, F> DecodeFields<Fmt, Original, Zero> for (E, F) {
    type Output = Special<Zero, Original>;
}

impl<Fmt: Format, Original, E, F> DecodeFields<Fmt, Original, Subnormal> for (E, F) {
    type Output = Finite<Original, Fmt::MinExponent, F>;
}

impl<Fmt, Original, E, F> DecodeFields<Fmt, Original, Normal> for (E, F)
where
    Fmt: Format,
    E: Unsigned + NonZero,
    PInt<E>: Sub<Fmt::ExponentOffset>,
    Fmt::FractionUnit: Add<F>,
{
    type Output = Finite<Original, Diff<PInt<E>, Fmt::ExponentOffset>, Sum<Fmt::FractionUnit, F>>;
}

impl<Fmt, Original, E, F> DecodeFields<Fmt, Original, Infinity> for (E, F) {
    type Output = Special<Infinity, Original>;
}

impl<Fmt, Original, E, F> DecodeFields<Fmt, Original, NaN> for (E, F) {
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
