use core::ops::{Add, BitXor, Mul};
use typenum::{Bit, Prod, Sum, Xor};

use super::{
    Decode, Decoded, EncodeSpecial, Finite, Infinity, NaN, Special, Zero, round::RoundPack,
};
use crate::float::{Fields, Float, Format};

impl<Fmt, LS, LE, LF, RS, RE, RF> Mul<Float<Fmt, RS, RE, RF>> for Float<Fmt, LS, LE, LF>
where
    Fmt: Format,
    Self: Decode,
    Float<Fmt, RS, RE, RF>: Decode,
    LS: BitXor<RS>,
    Xor<LS, RS>: Bit,
    (Decoded<Self>, Decoded<Float<Fmt, RS, RE, RF>>): Multiply<Fmt, Xor<LS, RS>>,
{
    type Output =
        <(Decoded<Self>, Decoded<Float<Fmt, RS, RE, RF>>) as Multiply<Fmt, Xor<LS, RS>>>::Output;

    fn mul(self, _: Float<Fmt, RS, RE, RF>) -> Self::Output {
        Self::Output::default()
    }
}

pub trait Multiply<Fmt: Format, Sign: Bit> {
    type Output: Fields + Default;
}

impl<Fmt, S, L, R, LE, RE, LM, RM> Multiply<Fmt, S> for (Finite<L, LE, LM>, Finite<R, RE, RM>)
where
    Fmt: Format,
    S: Bit,
    LE: Add<RE>,
    LM: Mul<RM>,
    Prod<LM, RM>: RoundPack<Fmt, S, Sum<LE, RE>>,
{
    type Output = <Prod<LM, RM> as RoundPack<Fmt, S, Sum<LE, RE>>>::Output;
}

impl<Fmt, S, L, R, E, M, K> Multiply<Fmt, S> for (Finite<L, E, M>, Special<K, R>)
where
    Fmt: Format,
    S: Bit,
    K: EncodeSpecial<Fmt, S>,
{
    type Output = <K as EncodeSpecial<Fmt, S>>::Output;
}

impl<Fmt, S, L, R, E, M, K> Multiply<Fmt, S> for (Special<K, L>, Finite<R, E, M>)
where
    Fmt: Format,
    S: Bit,
    K: EncodeSpecial<Fmt, S>,
{
    type Output = <K as EncodeSpecial<Fmt, S>>::Output;
}

impl<Fmt, S, L, R, LK, RK> Multiply<Fmt, S> for (Special<LK, L>, Special<RK, R>)
where
    Fmt: Format,
    S: Bit,
    LK: ProductKind<RK>,
    <LK as ProductKind<RK>>::Output: EncodeSpecial<Fmt, S>,
{
    type Output = <<LK as ProductKind<RK>>::Output as EncodeSpecial<Fmt, S>>::Output;
}

pub trait ProductKind<Rhs> {
    type Output;
}

macro_rules! special_products {
    ($(($left:ty, $right:ty) => $output:ty),+ $(,)?) => {
        $(impl ProductKind<$right> for $left {
            type Output = $output;
        })+
    };
}

special_products! {
    (Zero, Zero) => Zero,
    (Zero, Infinity) => NaN,
    (Zero, NaN) => NaN,
    (Infinity, Zero) => NaN,
    (Infinity, Infinity) => Infinity,
    (Infinity, NaN) => NaN,
    (NaN, Zero) => NaN,
    (NaN, Infinity) => NaN,
    (NaN, NaN) => NaN,
}
