use core::ops::{Add, BitXor, Div, Shl, Sub};
use typenum::{
    B0, B1, Bit, Cmp, Compare, Diff, Equal, Greater, Len, Length, Less, NonZero, PInt, Shleft, Sum,
    U0, U1, UInt, Unsigned, Xor,
};

use super::{
    Decode, Decoded, EncodeSpecial, Finite, Infinity, NaN, Special, Zero, round::RoundPack,
};
use crate::float::{AppendBit, Fields, Float, Format};

impl<Fmt, LS, LE, LF, RS, RE, RF> Div<Float<Fmt, RS, RE, RF>> for Float<Fmt, LS, LE, LF>
where
    Fmt: Format,
    Self: Decode,
    Float<Fmt, RS, RE, RF>: Decode,
    LS: BitXor<RS>,
    Xor<LS, RS>: Bit,
    (Decoded<Self>, Decoded<Float<Fmt, RS, RE, RF>>): Divide<Fmt, Xor<LS, RS>>,
{
    type Output =
        <(Decoded<Self>, Decoded<Float<Fmt, RS, RE, RF>>) as Divide<Fmt, Xor<LS, RS>>>::Output;

    fn div(self, _: Float<Fmt, RS, RE, RF>) -> Self::Output {
        Self::Output::default()
    }
}

pub trait Divide<Fmt: Format, S: Bit> {
    type Output: Fields + Default;
}

impl<Fmt, S, L, R, LE, RE, LM, RM> Divide<Fmt, S> for (Finite<L, LE, LM>, Finite<R, RE, RM>)
where
    Fmt: Format,
    S: Bit,
    Finite<L, LE, LM>: Normalize<Fmt::Precision>,
    Finite<R, RE, RM>: Normalize<Fmt::Precision>,
    (
        Normalized<Finite<L, LE, LM>, Fmt::Precision>,
        Normalized<Finite<R, RE, RM>, Fmt::Precision>,
    ): DivideNormalized<Fmt, S>,
{
    type Output = <(
        Normalized<Finite<L, LE, LM>, Fmt::Precision>,
        Normalized<Finite<R, RE, RM>, Fmt::Precision>,
    ) as DivideNormalized<Fmt, S>>::Output;
}

pub trait Normalize<Precision> {
    type Output;
}

type Normalized<T, P> = <T as Normalize<P>>::Output;
type ShiftToPrecision<M, P> = Diff<P, Length<M>>;

impl<P, T, E, M> Normalize<P> for Finite<T, E, M>
where
    P: Sub<Length<M>>,
    M: Len + Shl<ShiftToPrecision<M, P>>,
    Length<M>: Unsigned + NonZero,
    E: Add<PInt<Length<M>>>,
{
    // Interpret the shifted significand with P fractional bits, so its
    // exponent is E + Length<M>. The common scaling cancels in the ratio.
    type Output = (Shleft<M, ShiftToPrecision<M, P>>, Sum<E, PInt<Length<M>>>);
}

pub trait DivideNormalized<Fmt: Format, S: Bit> {
    type Output: Fields + Default;
}

type QuotientFractionBits<Fmt> = Sum<<Fmt as Format>::Precision, U1>;
type QuotientExponent<Fmt, LE, RE> = Diff<Diff<LE, RE>, PInt<QuotientFractionBits<Fmt>>>;
type QuotientParts<L, R, Fmt> = <L as ScaledDivide<R, QuotientFractionBits<Fmt>>>::Output;

impl<Fmt, S, LM, RM, LE, RE> DivideNormalized<Fmt, S> for ((LM, LE), (RM, RE))
where
    Fmt: Format,
    S: Bit,
    Fmt::Precision: Add<U1>,
    QuotientFractionBits<Fmt>: Unsigned + NonZero,
    LE: Sub<RE>,
    Diff<LE, RE>: Sub<PInt<QuotientFractionBits<Fmt>>>,
    LM: ScaledDivide<RM, QuotientFractionBits<Fmt>>,
    QuotientParts<LM, RM, Fmt>: RoundPack<Fmt, S, QuotientExponent<Fmt, LE, RE>>,
{
    // The ratio is between 1/2 and 2. Scaling by 2^(P+1) always leaves at
    // least one bit to discard at rounding, where the remainder contributes.
    type Output =
        <QuotientParts<LM, RM, Fmt> as RoundPack<Fmt, S, QuotientExponent<Fmt, LE, RE>>>::Output;
}

pub trait ScaledDivide<Divisor, FractionBits> {
    type Output;
}

type QuotientWithBit<Q, N, D> = <Compare<N, D> as AppendQuotientBit<Q, N, D>>::Output;

impl<L, R, Bits> ScaledDivide<R, Bits> for L
where
    L: Cmp<R>,
    Compare<L, R>: AppendQuotientBit<U0, L, R>,
    QuotientWithBit<U0, L, R>: ExtendQuotient<R, Bits>,
{
    // Equal-width significands make the integer quotient a single bit.
    type Output = Extended<QuotientWithBit<U0, L, R>, R, Bits>;
}

pub trait ExtendQuotient<Divisor, Bits> {
    type Output;
}

type Extended<Parts, D, K> = <Parts as ExtendQuotient<D, K>>::Output;
type TwiceExtended<Parts, D, K> = Extended<Extended<Parts, D, K>, D, K>;

impl<Parts: NextQuotientBit<D>, D> ExtendQuotient<D, U1> for Parts {
    type Output = <Parts as NextQuotientBit<D>>::Output;
}

// Generate the requested bits in two balanced halves. This keeps the
// recursion over the bit count shallow for binary64 as well as smaller formats.
impl<Parts, D, U, B> ExtendQuotient<D, UInt<UInt<U, B>, B0>> for Parts
where
    Parts: ExtendQuotient<D, UInt<U, B>>,
    Extended<Parts, D, UInt<U, B>>: ExtendQuotient<D, UInt<U, B>>,
{
    type Output = TwiceExtended<Parts, D, UInt<U, B>>;
}

impl<Parts, D, U, B> ExtendQuotient<D, UInt<UInt<U, B>, B1>> for Parts
where
    Parts: ExtendQuotient<D, UInt<U, B>>,
    Extended<Parts, D, UInt<U, B>>: ExtendQuotient<D, UInt<U, B>>,
    TwiceExtended<Parts, D, UInt<U, B>>: NextQuotientBit<D>,
{
    type Output = <TwiceExtended<Parts, D, UInt<U, B>> as NextQuotientBit<D>>::Output;
}

pub trait NextQuotientBit<D> {
    type Output;
}

type Doubled<R> = Shleft<R, B1>;

impl<Q, R, D> NextQuotientBit<D> for (Q, R)
where
    R: Shl<B1>,
    Doubled<R>: Cmp<D>,
    Compare<Doubled<R>, D>: AppendQuotientBit<Q, Doubled<R>, D>,
{
    // The remainder is less than D. Doubling it produces a numerator
    // below 2D, so one comparison determines the next bit and remainder.
    type Output = QuotientWithBit<Q, Doubled<R>, D>;
}

pub trait AppendQuotientBit<Q, N, D> {
    type Output;
}

impl<Q: AppendBit<B0>, N, D> AppendQuotientBit<Q, N, D> for Less {
    type Output = (<Q as AppendBit<B0>>::Output, N);
}

impl<Q: AppendBit<B1>, N, D> AppendQuotientBit<Q, N, D> for Equal {
    type Output = (<Q as AppendBit<B1>>::Output, U0);
}

impl<Q: AppendBit<B1>, N: Sub<D>, D> AppendQuotientBit<Q, N, D> for Greater {
    type Output = (<Q as AppendBit<B1>>::Output, Diff<N, D>);
}

impl<Fmt: Format, S: Bit, L, R, E, M> Divide<Fmt, S> for (Finite<L, E, M>, Special<Zero, R>) {
    type Output = Fmt::Infinity<S>;
}

impl<Fmt: Format, S: Bit, L, R, E, M> Divide<Fmt, S> for (Finite<L, E, M>, Special<Infinity, R>) {
    type Output = Fmt::Zero<S>;
}

impl<Fmt: Format, S: Bit, L, R, E, M> Divide<Fmt, S> for (Finite<L, E, M>, Special<NaN, R>) {
    type Output = Fmt::NaN;
}

impl<Fmt, S, L, R, E, M, K> Divide<Fmt, S> for (Special<K, L>, Finite<R, E, M>)
where
    Fmt: Format,
    S: Bit,
    K: EncodeSpecial<Fmt, S>,
{
    type Output = <K as EncodeSpecial<Fmt, S>>::Output;
}

impl<Fmt, S, L, R, LK, RK> Divide<Fmt, S> for (Special<LK, L>, Special<RK, R>)
where
    Fmt: Format,
    S: Bit,
    LK: QuotientKind<RK>,
    <LK as QuotientKind<RK>>::Output: EncodeSpecial<Fmt, S>,
{
    type Output = <<LK as QuotientKind<RK>>::Output as EncodeSpecial<Fmt, S>>::Output;
}

pub trait QuotientKind<Rhs> {
    type Output;
}

macro_rules! special_quotients {
    ($(($left:ty, $right:ty) => $output:ty),+ $(,)?) => {
        $(impl QuotientKind<$right> for $left {
            type Output = $output;
        })+
    };
}

special_quotients! {
    (Zero, Zero) => NaN,
    (Zero, Infinity) => Zero,
    (Zero, NaN) => NaN,
    (Infinity, Zero) => Infinity,
    (Infinity, Infinity) => NaN,
    (Infinity, NaN) => NaN,
    (NaN, Zero) => NaN,
    (NaN, Infinity) => NaN,
    (NaN, NaN) => NaN,
}
