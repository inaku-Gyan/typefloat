use core::ops::{Add, BitAnd, BitOr, Shl, Shr, Sub};
use typenum::{
    And, B0, B1, Bit, Cmp, Compare, Diff, Equal, Gr, GrEq, Greater, IsGreater, IsGreaterOrEqual,
    IsLess, IsNotEqual, Le, Len, Length, Less, Max, Maximum, NInt, NonZero, NotEq, Or, P1, PInt,
    Shleft, Shright, Sub1, Sum, U0, U1, UInt, Unsigned, Z0, uint::GetBit,
};

use super::{ToUnsigned, UnsignedOf};
use crate::float::{Fields, Float, Format};

// The significand is scaled by 2^Exponent. For division, the remainder
// contributes a fraction below the low quotient bit. Choose the final unit
// before discarding any bits, including for subnormal results.
pub trait RoundPack<Fmt: Format, Sign: Bit, Exponent, Overflow = <Fmt as Format>::Overflow<Sign>> {
    type Output: Fields + Default;
}

impl<Fmt: Format, S: Bit, E, Overflow> RoundPack<Fmt, S, E, Overflow> for U0 {
    type Output = Fmt::Zero<S>;
}

type PrecisionShift<M, Fmt> = Diff<PInt<Length<M>>, PInt<<Fmt as Format>::Precision>>;
type SubnormalShift<Fmt, E> = Diff<<Fmt as Format>::MinExponent, E>;
type Shift<M, Fmt, E> = Maximum<PrecisionShift<M, Fmt>, SubnormalShift<Fmt, E>>;

impl<Fmt: Format, S: Bit, E, Overflow, U, B> RoundPack<Fmt, S, E, Overflow> for UInt<U, B>
where
    (Self, U0): RoundPack<Fmt, S, E, Overflow>,
{
    type Output = <(Self, U0) as RoundPack<Fmt, S, E, Overflow>>::Output;
}

impl<Fmt, S, E, Overflow, M, R> RoundPack<Fmt, S, E, Overflow> for (M, R)
where
    Fmt: Format,
    S: Bit,
    M: Len,
    Length<M>: Unsigned + NonZero,
    PInt<Length<M>>: Sub<PInt<Fmt::Precision>>,
    Fmt::MinExponent: Sub<E>,
    PrecisionShift<M, Fmt>: Max<SubnormalShift<Fmt, E>>,
    Self: RoundAt<Fmt, S, E, Shift<M, Fmt, E>, Overflow>,
{
    type Output = <Self as RoundAt<Fmt, S, E, Shift<M, Fmt, E>, Overflow>>::Output;
}

pub trait RoundAt<Fmt: Format, S: Bit, E, Shift, Overflow> {
    type Output: Fields + Default;
}

impl<Fmt, S, E, Overflow, M> RoundAt<Fmt, S, E, Z0, Overflow> for (M, U0)
where
    Fmt: Format,
    S: Bit,
    M: Encode<Fmt, S, E, Overflow>,
{
    type Output = <M as Encode<Fmt, S, E, Overflow>>::Output;
}

impl<Fmt, S, E, Overflow, M, K> RoundAt<Fmt, S, E, NInt<K>, Overflow> for (M, U0)
where
    Fmt: Format,
    S: Bit,
    K: Unsigned + NonZero,
    M: Shl<K>,
    E: Add<NInt<K>>,
    Shleft<M, K>: Encode<Fmt, S, Sum<E, NInt<K>>, Overflow>,
{
    type Output = <Shleft<M, K> as Encode<Fmt, S, Sum<E, NInt<K>>, Overflow>>::Output;
}

type RoundedRight<M, K, R> = <M as RoundRight<K, NotEq<R, U0>>>::Output;

impl<Fmt, S, E, Overflow, M, K, R> RoundAt<Fmt, S, E, PInt<K>, Overflow> for (M, R)
where
    Fmt: Format,
    S: Bit,
    K: Unsigned + NonZero,
    R: IsNotEqual<U0>,
    M: RoundRight<K, NotEq<R, U0>>,
    E: Add<PInt<K>>,
    RoundedRight<M, K, R>: Encode<Fmt, S, Sum<E, PInt<K>>, Overflow>,
{
    type Output = <RoundedRight<M, K, R> as Encode<Fmt, S, Sum<E, PInt<K>>, Overflow>>::Output;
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

pub trait Encode<Fmt: Format, S: Bit, E, Overflow> {
    type Output: Fields + Default;
}

impl<Fmt: Format, S: Bit, E, Overflow> Encode<Fmt, S, E, Overflow> for U0 {
    type Output = Fmt::Zero<S>;
}

type PrecisionLimit<Fmt> = Shleft<<Fmt as Format>::FractionUnit, B1>;

impl<Fmt, S, E, Overflow, U, B> Encode<Fmt, S, E, Overflow> for UInt<U, B>
where
    Fmt: Format,
    S: Bit,
    Fmt::FractionUnit: Shl<B1>,
    Self: IsGreaterOrEqual<PrecisionLimit<Fmt>>,
    Self: EncodeCarry<Fmt, S, E, GrEq<Self, PrecisionLimit<Fmt>>, Overflow>,
{
    type Output =
        <Self as EncodeCarry<Fmt, S, E, GrEq<Self, PrecisionLimit<Fmt>>, Overflow>>::Output;
}

pub trait EncodeCarry<Fmt: Format, S: Bit, E, Carry, Overflow> {
    type Output: Fields + Default;
}

impl<Fmt, S, E, Overflow, M> EncodeCarry<Fmt, S, E, B0, Overflow> for M
where
    Fmt: Format,
    S: Bit,
    M: EncodeExponent<Fmt, S, E, Overflow>,
{
    type Output = <M as EncodeExponent<Fmt, S, E, Overflow>>::Output;
}

impl<Fmt, S, E, Overflow, M> EncodeCarry<Fmt, S, E, B1, Overflow> for M
where
    Fmt: Format,
    S: Bit,
    M: Shr<B1>,
    E: Add<P1>,
    Shright<M, B1>: EncodeExponent<Fmt, S, Sum<E, P1>, Overflow>,
{
    type Output = <Shright<M, B1> as EncodeExponent<Fmt, S, Sum<E, P1>, Overflow>>::Output;
}

pub trait EncodeExponent<Fmt: Format, S: Bit, E, Overflow> {
    type Output: Fields + Default;
}

type Overflows<Fmt, E, M> =
    <Compare<E, <Fmt as Format>::MaxExponent> as CheckRange<Fmt, M>>::Output;

impl<Fmt, S, E, Overflow, M> EncodeExponent<Fmt, S, E, Overflow> for M
where
    Fmt: Format,
    S: Bit,
    E: Cmp<Fmt::MaxExponent>,
    Compare<E, Fmt::MaxExponent>: CheckRange<Fmt, M>,
    M: EncodeRange<Fmt, S, E, Overflows<Fmt, E, M>, Overflow>,
{
    type Output = <M as EncodeRange<Fmt, S, E, Overflows<Fmt, E, M>, Overflow>>::Output;
}

pub trait CheckRange<Fmt: Format, M> {
    type Output: Bit;
}

impl<Fmt: Format, M> CheckRange<Fmt, M> for Less {
    type Output = B0;
}

impl<Fmt: Format, M> CheckRange<Fmt, M> for Greater {
    type Output = B1;
}

type MaxFraction<Fmt> = <<Fmt as Format>::MaxFinite<B0> as Fields>::Fraction;
type MaxSignificand<Fmt> = Sum<<Fmt as Format>::FractionUnit, MaxFraction<Fmt>>;

// E4M3 reserves the highest fraction at the maximum exponent for NaN.
// Check the rounded significand only at that exponent.
impl<Fmt, M> CheckRange<Fmt, M> for Equal
where
    Fmt: Format,
    Fmt::FractionUnit: Add<MaxFraction<Fmt>>,
    M: IsGreater<MaxSignificand<Fmt>>,
{
    type Output = Gr<M, MaxSignificand<Fmt>>;
}

pub trait EncodeRange<Fmt: Format, S: Bit, E, Overflowed, Overflow> {
    type Output: Fields + Default;
}

impl<Fmt: Format, S: Bit, E, Overflow: Fields + Default, M> EncodeRange<Fmt, S, E, B1, Overflow>
    for M
{
    type Output = Overflow;
}

impl<Fmt, S, E, Overflow, M> EncodeRange<Fmt, S, E, B0, Overflow> for M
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
