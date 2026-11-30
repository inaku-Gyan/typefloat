use core::ops::{Add, BitOr, BitXor, Div, Rem, Shl, Sub};
use typenum::{
    Bit, Cmp, Compare, Diff, Equal, Greater, Len, Length, Less, Mod, NonZero, Or, PInt, Quot,
    Shleft, Sum, U0, U1, U2, Unsigned, Xor,
};

use super::{
    Decode, Decoded, EncodeSpecial, Finite, Infinity, NaN, Special, Zero, round::RoundPack,
};
use crate::float::{Fields, Float, Format};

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

type InitialParts<L, R> = <Compare<L, R> as InitialQuotient<L, R>>::Output;
type FirstChunk<Bits> = Quot<Bits, U2>;
type SecondChunk<Bits> = Diff<Bits, FirstChunk<Bits>>;
type FirstParts<L, R, Bits> = <InitialParts<L, R> as ExtendQuotient<R, FirstChunk<Bits>>>::Output;

impl<L, R, Bits> ScaledDivide<R, Bits> for L
where
    L: Cmp<R>,
    Compare<L, R>: InitialQuotient<L, R>,
    Bits: Div<U2> + Sub<FirstChunk<Bits>>,
    InitialParts<L, R>: ExtendQuotient<R, FirstChunk<Bits>>,
    FirstParts<L, R, Bits>: ExtendQuotient<R, SecondChunk<Bits>>,
{
    // Divide a shifted remainder in each chunk to keep typenum's integer
    // division within the default recursion limit for binary32.
    type Output = <FirstParts<L, R, Bits> as ExtendQuotient<R, SecondChunk<Bits>>>::Output;
}

// Equal-width significands give an integer quotient of 0 or 1. Computing
// it by comparison lets operand inference settle before dividing chunks.
pub trait InitialQuotient<N, D> {
    type Output;
}

impl<N, D> InitialQuotient<N, D> for Less {
    type Output = (U0, N);
}

impl<N, D> InitialQuotient<N, D> for Equal {
    type Output = (U1, U0);
}

impl<N: Sub<D>, D> InitialQuotient<N, D> for Greater {
    type Output = (U1, Diff<N, D>);
}

pub trait ExtendQuotient<Divisor, Bits> {
    type Output;
}

impl<Q, R, D, K> ExtendQuotient<D, K> for (Q, R)
where
    Q: Shl<K>,
    R: Shl<K>,
    Shleft<R, K>: Div<D> + Rem<D>,
    Shleft<Q, K>: BitOr<Quot<Shleft<R, K>, D>>,
{
    // R < D, so the new quotient digit fits in K bits.
    type Output = (
        Or<Shleft<Q, K>, Quot<Shleft<R, K>, D>>,
        Mod<Shleft<R, K>, D>,
    );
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
