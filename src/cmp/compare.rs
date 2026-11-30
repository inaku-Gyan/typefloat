use typenum::{
    B0, B1, Bit, Cmp, Compare, Equal, Greater, IsEqual, IsGreater, IsGreaterOrEqual, IsLess,
    IsLessOrEqual, IsNotEqual, Less, U0,
};

use super::{PartialCmp, PartialCompare, Unordered};
use crate::float::{
    ClassOf, ClassifyExponent, Fields, Float, Format, Infinity, NaN, Normal, Subnormal, Zero,
};

impl<Fmt, LS, LE, LF, RS, RE, RF> PartialCmp<Float<Fmt, RS, RE, RF>> for Float<Fmt, LS, LE, LF>
where
    Fmt: Format,
    Self: Fields,
    Float<Fmt, RS, RE, RF>: Fields,
    (LS, LE, LF): ComparisonKey<Fmt>,
    (RS, RE, RF): ComparisonKey<Fmt>,
    Key<Fmt, LS, LE, LF>: CompareKeys<Key<Fmt, RS, RE, RF>>,
{
    type Output = <Key<Fmt, LS, LE, LF> as CompareKeys<Key<Fmt, RS, RE, RF>>>::Output;
}

type Key<Fmt, S, E, F> = <(S, E, F) as ComparisonKey<Fmt>>::Output;

pub trait ComparisonKey<Fmt> {
    type Output;
}

impl<Fmt, S, E, F> ComparisonKey<Fmt> for (S, E, F)
where
    Fmt: Format,
    E: Cmp<Fmt::MaxExponentField>,
    (E, F): ClassifyExponent<Compare<E, Fmt::MaxExponentField>, Fmt::TopExponent>,
    ClassOf<Fmt, E, F>: KeyForClass<S, E, F>,
{
    type Output = <ClassOf<Fmt, E, F> as KeyForClass<S, E, F>>::Output;
}

pub trait KeyForClass<S, E, F> {
    type Output;
}

impl<S, E, F> KeyForClass<S, E, F> for NaN {
    type Output = Unordered;
}

impl<S, E, F> KeyForClass<S, E, F> for Zero {
    // Both zero encodings have the same numerical comparison key.
    type Output = (B0, U0, U0);
}

impl<S, E, F> KeyForClass<S, E, F> for Subnormal {
    type Output = (S, E, F);
}

impl<S, E, F> KeyForClass<S, E, F> for Normal {
    type Output = (S, E, F);
}

impl<S, E, F> KeyForClass<S, E, F> for Infinity {
    type Output = (S, E, F);
}

pub trait CompareKeys<Rhs> {
    type Output;
}

impl<Rhs> CompareKeys<Rhs> for Unordered {
    type Output = Unordered;
}

impl<S, E, F> CompareKeys<Unordered> for (S, E, F) {
    type Output = Unordered;
}

impl<LE, LF, RE, RF> CompareKeys<(B0, RE, RF)> for (B1, LE, LF) {
    type Output = Less;
}

impl<LE, LF, RE, RF> CompareKeys<(B1, RE, RF)> for (B0, LE, LF) {
    type Output = Greater;
}

// Within a format, magnitude increases with the biased exponent and then
// the fraction. This also orders subnormals and infinity at the boundaries.
impl<LE, LF, RE, RF> CompareKeys<(B0, RE, RF)> for (B0, LE, LF)
where
    LE: Cmp<RE>,
    Compare<LE, RE>: CompareFraction<LF, RF>,
{
    type Output = <Compare<LE, RE> as CompareFraction<LF, RF>>::Output;
}

impl<LE, LF, RE, RF> CompareKeys<(B1, RE, RF)> for (B1, LE, LF)
where
    RE: Cmp<LE>,
    Compare<RE, LE>: CompareFraction<RF, LF>,
{
    type Output = <Compare<RE, LE> as CompareFraction<RF, LF>>::Output;
}

pub trait CompareFraction<L, R> {
    type Output;
}

impl<L, R> CompareFraction<L, R> for Less {
    type Output = Less;
}

impl<L: Cmp<R>, R> CompareFraction<L, R> for Equal {
    type Output = Compare<L, R>;
}

impl<L, R> CompareFraction<L, R> for Greater {
    type Output = Greater;
}

pub trait ComparisonPredicates {
    type IsLess: Bit;
    type IsLessOrEqual: Bit;
    type IsGreater: Bit;
    type IsGreaterOrEqual: Bit;
    type IsEqual: Bit;
    type IsNotEqual: Bit;
}

macro_rules! comparison_predicates {
    ($($order:ty => ($lt:ty, $le:ty, $gt:ty, $ge:ty, $eq:ty, $ne:ty)),+ $(,)?) => {
        $(impl ComparisonPredicates for $order {
            type IsLess = $lt;
            type IsLessOrEqual = $le;
            type IsGreater = $gt;
            type IsGreaterOrEqual = $ge;
            type IsEqual = $eq;
            type IsNotEqual = $ne;
        })+
    };
}

comparison_predicates! {
    //            <   <=  >   >=  ==  !=
    Less      => (B1, B1, B0, B0, B0, B1),
    Equal     => (B0, B1, B0, B1, B1, B0),
    Greater   => (B0, B0, B1, B1, B0, B1),
    Unordered => (B0, B0, B0, B0, B0, B1),
}

macro_rules! impl_predicates {
    ($($predicate:ident::$method:ident),+ $(,)?) => {
        $(impl<Fmt, LS, LE, LF, RS, RE, RF> $predicate<Float<Fmt, RS, RE, RF>>
            for Float<Fmt, LS, LE, LF>
        where
            Self: Fields + PartialCmp<Float<Fmt, RS, RE, RF>>,
            Float<Fmt, RS, RE, RF>: Fields,
            PartialCompare<Self, Float<Fmt, RS, RE, RF>>: ComparisonPredicates,
        {
            type Output =
                <PartialCompare<Self, Float<Fmt, RS, RE, RF>> as ComparisonPredicates>::$predicate;

            fn $method(self, _: Float<Fmt, RS, RE, RF>) -> <Self as $predicate<Float<Fmt, RS, RE, RF>>>::Output {
                Default::default()
            }
        })+
    };
}

impl_predicates! {
    IsLess::is_less,
    IsLessOrEqual::is_less_or_equal,
    IsGreater::is_greater,
    IsGreaterOrEqual::is_greater_or_equal,
    IsEqual::is_equal,
    IsNotEqual::is_not_equal,
}
