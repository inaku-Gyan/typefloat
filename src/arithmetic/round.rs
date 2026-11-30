use core::ops::{Add, BitAnd, BitOr, Shl, Shr, Sub};
use typenum::{
    And, B0, B1, Bit, Diff, Gr, GrEq, IsGreater, IsGreaterOrEqual, IsLess, Le, Len, Length, Max,
    Maximum, NInt, NonZero, Or, P1, PInt, Shleft, Shright, Sub1, Sum, U0, U1, UInt, Unsigned, Z0,
    uint::GetBit,
};

use super::{ToUnsigned, UnsignedOf};
use crate::float::{Fields, Float, Format};

// The exact input is Significand * 2^Exponent. Choose the final unit before
// discarding any bits, including when that unit is the subnormal quantum.
pub trait RoundPack<Fmt: Format, Sign: Bit, Exponent> {
    type Output: Fields + Default;
}

impl<Fmt: Format, S: Bit, E> RoundPack<Fmt, S, E> for U0 {
    type Output = Fmt::Zero<S>;
}

type PrecisionShift<M, Fmt> = Diff<PInt<Length<M>>, PInt<<Fmt as Format>::Precision>>;
type SubnormalShift<Fmt, E> = Diff<<Fmt as Format>::MinExponent, E>;
type Shift<M, Fmt, E> = Maximum<PrecisionShift<M, Fmt>, SubnormalShift<Fmt, E>>;

impl<Fmt, S, E, U, B> RoundPack<Fmt, S, E> for UInt<U, B>
where
    Fmt: Format,
    S: Bit,
    Self: Len,
    Length<Self>: Unsigned + NonZero,
    PInt<Length<Self>>: Sub<PInt<Fmt::Precision>>,
    Fmt::MinExponent: Sub<E>,
    PrecisionShift<Self, Fmt>: Max<SubnormalShift<Fmt, E>>,
    Self: RoundAt<Fmt, S, E, Shift<Self, Fmt, E>>,
{
    type Output = <Self as RoundAt<Fmt, S, E, Shift<Self, Fmt, E>>>::Output;
}

pub trait RoundAt<Fmt: Format, S: Bit, E, Shift> {
    type Output: Fields + Default;
}

impl<Fmt, S, E, M> RoundAt<Fmt, S, E, Z0> for M
where
    Fmt: Format,
    S: Bit,
    M: Encode<Fmt, S, E>,
{
    type Output = <M as Encode<Fmt, S, E>>::Output;
}

impl<Fmt, S, E, M, K> RoundAt<Fmt, S, E, NInt<K>> for M
where
    Fmt: Format,
    S: Bit,
    K: Unsigned + NonZero,
    M: Shl<K>,
    E: Add<NInt<K>>,
    Shleft<M, K>: Encode<Fmt, S, Sum<E, NInt<K>>>,
{
    type Output = <Shleft<M, K> as Encode<Fmt, S, Sum<E, NInt<K>>>>::Output;
}

impl<Fmt, S, E, M, K> RoundAt<Fmt, S, E, PInt<K>> for M
where
    Fmt: Format,
    S: Bit,
    K: Unsigned + NonZero,
    M: RoundRight<K, B0>,
    E: Add<PInt<K>>,
    <M as RoundRight<K, B0>>::Output: Encode<Fmt, S, Sum<E, PInt<K>>>,
{
    type Output = <<M as RoundRight<K, B0>>::Output as Encode<Fmt, S, Sum<E, PInt<K>>>>::Output;
}

// Drop low bits until the last discarded bit. A high guard bit rounds up if
// any previous discarded bit was set, or if the kept significand is odd.
pub trait RoundRight<K, Sticky> {
    type Output: Unsigned;
}

impl<K, Sticky> RoundRight<K, Sticky> for U0 {
    type Output = U0;
}

type Increment<M, Guard, Sticky> = And<Guard, Or<Sticky, <M as GetBit<U0>>::Output>>;

impl<M, Guard, Sticky> RoundRight<U1, Sticky> for UInt<M, Guard>
where
    M: GetBit<U0>,
    Sticky: BitOr<<M as GetBit<U0>>::Output>,
    Guard: BitAnd<Or<Sticky, <M as GetBit<U0>>::Output>>,
    M: Add<Increment<M, Guard, Sticky>>,
    Sum<M, Increment<M, Guard, Sticky>>: Unsigned,
{
    type Output = Sum<M, Increment<M, Guard, Sticky>>;
}

type LongShift<U, B, L> = UInt<UInt<U, B>, L>;

impl<M, Low, Sticky, U, B, L> RoundRight<LongShift<U, B, L>, Sticky> for UInt<M, Low>
where
    LongShift<U, B, L>: Sub<B1>,
    Low: BitOr<Sticky>,
    M: RoundRight<Sub1<LongShift<U, B, L>>, Or<Low, Sticky>>,
{
    type Output = <M as RoundRight<Sub1<LongShift<U, B, L>>, Or<Low, Sticky>>>::Output;
}

pub trait Encode<Fmt: Format, S: Bit, E> {
    type Output: Fields + Default;
}

impl<Fmt: Format, S: Bit, E> Encode<Fmt, S, E> for U0 {
    type Output = Fmt::Zero<S>;
}

type PrecisionLimit<Fmt> = Shleft<<Fmt as Format>::FractionUnit, B1>;

impl<Fmt, S, E, U, B> Encode<Fmt, S, E> for UInt<U, B>
where
    Fmt: Format,
    S: Bit,
    Fmt::FractionUnit: Shl<B1>,
    Self: IsGreaterOrEqual<PrecisionLimit<Fmt>>,
    Self: EncodeCarry<Fmt, S, E, GrEq<Self, PrecisionLimit<Fmt>>>,
{
    type Output = <Self as EncodeCarry<Fmt, S, E, GrEq<Self, PrecisionLimit<Fmt>>>>::Output;
}

pub trait EncodeCarry<Fmt: Format, S: Bit, E, Carry> {
    type Output: Fields + Default;
}

impl<Fmt, S, E, M> EncodeCarry<Fmt, S, E, B0> for M
where
    Fmt: Format,
    S: Bit,
    M: EncodeExponent<Fmt, S, E>,
{
    type Output = <M as EncodeExponent<Fmt, S, E>>::Output;
}

impl<Fmt, S, E, M> EncodeCarry<Fmt, S, E, B1> for M
where
    Fmt: Format,
    S: Bit,
    M: Shr<B1>,
    E: Add<P1>,
    Shright<M, B1>: EncodeExponent<Fmt, S, Sum<E, P1>>,
{
    type Output = <Shright<M, B1> as EncodeExponent<Fmt, S, Sum<E, P1>>>::Output;
}

pub trait EncodeExponent<Fmt: Format, S: Bit, E> {
    type Output: Fields + Default;
}

impl<Fmt, S, E, M> EncodeExponent<Fmt, S, E> for M
where
    Fmt: Format,
    S: Bit,
    E: IsGreater<Fmt::MaxExponent>,
    M: EncodeRange<Fmt, S, E, Gr<E, Fmt::MaxExponent>>,
{
    type Output = <M as EncodeRange<Fmt, S, E, Gr<E, Fmt::MaxExponent>>>::Output;
}

pub trait EncodeRange<Fmt: Format, S: Bit, E, Overflow> {
    type Output: Fields + Default;
}

impl<Fmt: Format, S: Bit, E, M> EncodeRange<Fmt, S, E, B1> for M {
    type Output = Fmt::Infinity<S>;
}

impl<Fmt, S, E, M> EncodeRange<Fmt, S, E, B0> for M
where
    Fmt: Format,
    S: Bit,
    M: IsLess<Fmt::FractionUnit>,
    M: EncodeFraction<Fmt, S, E, Le<M, Fmt::FractionUnit>>,
{
    type Output = <M as EncodeFraction<Fmt, S, E, Le<M, Fmt::FractionUnit>>>::Output;
}

pub trait EncodeFraction<Fmt: Format, S: Bit, E, Subnormal> {
    type Output: Fields + Default;
}

impl<Fmt, S, E, M> EncodeFraction<Fmt, S, E, B1> for M
where
    Fmt: Format,
    S: Bit,
    Float<Fmt, S, U0, M>: Fields + Default,
{
    type Output = Float<Fmt, S, U0, M>;
}

type BiasedExponent<Fmt, E> = UnsignedOf<Sum<E, <Fmt as Format>::ExponentOffset>>;

impl<Fmt, S, E, M> EncodeFraction<Fmt, S, E, B0> for M
where
    Fmt: Format,
    S: Bit,
    E: Add<Fmt::ExponentOffset>,
    Sum<E, Fmt::ExponentOffset>: ToUnsigned,
    M: Sub<Fmt::FractionUnit>,
    Float<Fmt, S, BiasedExponent<Fmt, E>, Diff<M, Fmt::FractionUnit>>: Fields + Default,
{
    type Output = Float<Fmt, S, BiasedExponent<Fmt, E>, Diff<M, Fmt::FractionUnit>>;
}
