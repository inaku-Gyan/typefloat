use core::ops::{Add, BitAnd, BitXor, Neg, Shl, Sub};
use typenum::{
    And, B0, B1, Bit, Cmp, Compare, Diff, Equal, GrEq, Greater, IsGreaterOrEqual, IsLess, Le, Less,
    Negate, Shleft, Sum, U2, Xor,
};

use super::{
    Decode, Decoded, Finite, Infinity, NaN, Special, ToUnsigned, UnsignedOf, Zero, round::RoundPack,
};
use crate::float::{Fields, Float, Format};

impl<Fmt, LS, LE, LF, RS, RE, RF> Add<Float<Fmt, RS, RE, RF>> for Float<Fmt, LS, LE, LF>
where
    Fmt: Format,
    Self: Decode,
    Float<Fmt, RS, RE, RF>: Decode,
    (Decoded<Self>, Decoded<Float<Fmt, RS, RE, RF>>): AddDecoded<Fmt>,
{
    type Output = <(Decoded<Self>, Decoded<Float<Fmt, RS, RE, RF>>) as AddDecoded<Fmt>>::Output;

    fn add(self, _: Float<Fmt, RS, RE, RF>) -> Self::Output {
        Self::Output::default()
    }
}

impl<Fmt, LS, LE, LF, RS, RE, RF> Sub<Float<Fmt, RS, RE, RF>> for Float<Fmt, LS, LE, LF>
where
    Self: Fields + Add<Negate<Float<Fmt, RS, RE, RF>>>,
    Float<Fmt, RS, RE, RF>: Fields + Neg,
{
    type Output = Sum<Self, Negate<Float<Fmt, RS, RE, RF>>>;

    fn sub(self, rhs: Float<Fmt, RS, RE, RF>) -> Self::Output {
        self + -rhs
    }
}

pub trait AddDecoded<Fmt: Format> {
    type Output: Fields + Default;
}

impl<Fmt, L, R, LE, RE, LM, RM> AddDecoded<Fmt> for (Finite<L, LE, LM>, Finite<R, RE, RM>)
where
    Fmt: Format,
    LE: IsLess<RE>,
    Self: OrderExponents<Fmt, Le<LE, RE>>,
{
    type Output = <Self as OrderExponents<Fmt, Le<LE, RE>>>::Output;
}

pub trait OrderExponents<Fmt: Format, LeftIsSmaller> {
    type Output: Fields + Default;
}

impl<Fmt: Format, L, R> OrderExponents<Fmt, B0> for (L, R)
where
    Self: AddOrdered<Fmt>,
{
    type Output = <Self as AddOrdered<Fmt>>::Output;
}

impl<Fmt: Format, L, R> OrderExponents<Fmt, B1> for (L, R)
where
    (R, L): AddOrdered<Fmt>,
{
    type Output = <(R, L) as AddOrdered<Fmt>>::Output;
}

pub trait AddOrdered<Fmt: Format> {
    type Output: Fields + Default;
}

type ExponentGap<LE, RE> = UnsignedOf<Diff<LE, RE>>;
type AlignmentCutoff<Fmt> = Sum<<Fmt as Format>::Precision, U2>;

impl<Fmt, L, R, LE, RE, LM, RM> AddOrdered<Fmt> for (Finite<L, LE, LM>, Finite<R, RE, RM>)
where
    Fmt: Format,
    LE: Sub<RE>,
    Diff<LE, RE>: ToUnsigned,
    Fmt::Precision: Add<U2>,
    ExponentGap<LE, RE>: IsGreaterOrEqual<AlignmentCutoff<Fmt>>,
    Self: Align<Fmt, ExponentGap<LE, RE>, GrEq<ExponentGap<LE, RE>, AlignmentCutoff<Fmt>>>,
{
    type Output = <Self as Align<
        Fmt,
        ExponentGap<LE, RE>,
        GrEq<ExponentGap<LE, RE>, AlignmentCutoff<Fmt>>,
    >>::Output;
}

pub trait Align<Fmt: Format, Gap, DiscardSmaller> {
    type Output: Fields + Default;
}

// At a gap of p + 2 the smaller operand is strictly below a quarter of
// the larger operand's unit. That is the nearest rounding boundary even
// on the denser side of a power of two.
impl<Fmt: Format, L, R, LE, RE, LM, RM, Gap> Align<Fmt, Gap, B1>
    for (Finite<L, LE, LM>, Finite<R, RE, RM>)
where
    L: Fields + Default,
{
    type Output = L;
}

type Sign<T> = <T as Fields>::Sign;
type OppositeSigns<L, R> = Xor<Sign<L>, Sign<R>>;

pub trait AlignmentShift<M> {
    type Output;
}

// The widest format, E11M52, needs shifts up to p + 1 = 54. Selecting a
// concrete distance lets rustc defer the shift while inferring the other operand.
macro_rules! alignment_shifts {
    ($($distance:ident),+ $(,)?) => {
        $(impl<M: Shl<typenum::$distance>> AlignmentShift<M> for typenum::$distance {
            type Output = Shleft<M, typenum::$distance>;
        })+
    };
}

alignment_shifts!(
    U0, U1, U2, U3, U4, U5, U6, U7, U8, U9, U10, U11, U12, U13, U14, U15, U16, U17, U18, U19, U20,
    U21, U22, U23, U24, U25, U26, U27, U28, U29, U30, U31, U32, U33, U34, U35, U36, U37, U38, U39,
    U40, U41, U42, U43, U44, U45, U46, U47, U48, U49, U50, U51, U52, U53, U54,
);

type Aligned<M, Gap> = <Gap as AlignmentShift<M>>::Output;

impl<Fmt, L, R, LE, RE, LM, RM, Gap> Align<Fmt, Gap, B0> for (Finite<L, LE, LM>, Finite<R, RE, RM>)
where
    Fmt: Format,
    L: Fields,
    R: Fields,
    Gap: AlignmentShift<LM>,
    Sign<L>: BitXor<Sign<R>>,
    (Aligned<LM, Gap>, RM): AddAligned<Fmt, Sign<L>, Sign<R>, RE, OppositeSigns<L, R>>,
{
    type Output = <(Aligned<LM, Gap>, RM) as AddAligned<
        Fmt,
        Sign<L>,
        Sign<R>,
        RE,
        OppositeSigns<L, R>,
    >>::Output;
}

pub trait AddAligned<Fmt: Format, LS: Bit, RS: Bit, E, OppositeSigns> {
    type Output: Fields + Default;
}

impl<Fmt, LS, RS, E, L, R> AddAligned<Fmt, LS, RS, E, B0> for (L, R)
where
    Fmt: Format,
    LS: Bit,
    RS: Bit,
    L: Add<R>,
    Sum<L, R>: RoundPack<Fmt, LS, E>,
{
    type Output = <Sum<L, R> as RoundPack<Fmt, LS, E>>::Output;
}

impl<Fmt, LS, RS, E, L, R> AddAligned<Fmt, LS, RS, E, B1> for (L, R)
where
    Fmt: Format,
    LS: Bit,
    RS: Bit,
    L: Cmp<R>,
    Self: SubtractAligned<Fmt, LS, RS, E, Compare<L, R>>,
{
    type Output = <Self as SubtractAligned<Fmt, LS, RS, E, Compare<L, R>>>::Output;
}

pub trait SubtractAligned<Fmt: Format, LS: Bit, RS: Bit, E, Order> {
    type Output: Fields + Default;
}

impl<Fmt, LS, RS, E, L, R> SubtractAligned<Fmt, LS, RS, E, Greater> for (L, R)
where
    Fmt: Format,
    LS: Bit,
    RS: Bit,
    L: Sub<R>,
    Diff<L, R>: RoundPack<Fmt, LS, E>,
{
    type Output = <Diff<L, R> as RoundPack<Fmt, LS, E>>::Output;
}

impl<Fmt, LS, RS, E, L, R> SubtractAligned<Fmt, LS, RS, E, Less> for (L, R)
where
    Fmt: Format,
    LS: Bit,
    RS: Bit,
    R: Sub<L>,
    Diff<R, L>: RoundPack<Fmt, RS, E>,
{
    type Output = <Diff<R, L> as RoundPack<Fmt, RS, E>>::Output;
}

impl<Fmt: Format, LS: Bit, RS: Bit, E, L, R> SubtractAligned<Fmt, LS, RS, E, Equal> for (L, R) {
    type Output = Fmt::Zero<B0>;
}

impl<Fmt, L, R, E, M, K> AddDecoded<Fmt> for (Finite<L, E, M>, Special<K, R>)
where
    Fmt: Format,
    Special<K, R>: AddToFinite<Fmt, L>,
{
    type Output = <Special<K, R> as AddToFinite<Fmt, L>>::Output;
}

impl<Fmt, L, R, E, M, K> AddDecoded<Fmt> for (Special<K, L>, Finite<R, E, M>)
where
    Fmt: Format,
    Special<K, L>: AddToFinite<Fmt, R>,
{
    type Output = <Special<K, L> as AddToFinite<Fmt, R>>::Output;
}

pub trait AddToFinite<Fmt: Format, Finite> {
    type Output: Fields + Default;
}

impl<Fmt: Format, S, F: Fields + Default> AddToFinite<Fmt, F> for Special<Zero, S> {
    type Output = F;
}

impl<Fmt: Format, S: Fields + Default, F> AddToFinite<Fmt, F> for Special<Infinity, S> {
    type Output = S;
}

impl<Fmt: Format, S, F> AddToFinite<Fmt, F> for Special<NaN, S> {
    type Output = Fmt::NaN;
}

impl<Fmt: Format, L, R, K> AddDecoded<Fmt> for (Special<NaN, L>, Special<K, R>) {
    type Output = Fmt::NaN;
}

impl<Fmt: Format, L, R> AddDecoded<Fmt> for (Special<Zero, L>, Special<NaN, R>) {
    type Output = Fmt::NaN;
}

impl<Fmt: Format, L, R> AddDecoded<Fmt> for (Special<Infinity, L>, Special<NaN, R>) {
    type Output = Fmt::NaN;
}

impl<Fmt: Format, L, R: Fields + Default> AddDecoded<Fmt>
    for (Special<Zero, L>, Special<Infinity, R>)
{
    type Output = R;
}

impl<Fmt: Format, L: Fields + Default, R> AddDecoded<Fmt>
    for (Special<Infinity, L>, Special<Zero, R>)
{
    type Output = L;
}

impl<Fmt, L, R> AddDecoded<Fmt> for (Special<Zero, L>, Special<Zero, R>)
where
    Fmt: Format,
    L: Fields,
    R: Fields,
    Sign<L>: BitAnd<Sign<R>>,
    And<Sign<L>, Sign<R>>: Bit,
{
    type Output = Fmt::Zero<And<Sign<L>, Sign<R>>>;
}

impl<Fmt, L, R> AddDecoded<Fmt> for (Special<Infinity, L>, Special<Infinity, R>)
where
    Fmt: Format,
    L: Fields,
    R: Fields,
    Sign<L>: BitXor<Sign<R>>,
    OppositeSigns<L, R>: AddInfinities<Fmt, L>,
{
    type Output = <OppositeSigns<L, R> as AddInfinities<Fmt, L>>::Output;
}

pub trait AddInfinities<Fmt: Format, L> {
    type Output: Fields + Default;
}

impl<Fmt: Format, L: Fields + Default> AddInfinities<Fmt, L> for B0 {
    type Output = L;
}

impl<Fmt: Format, L> AddInfinities<Fmt, L> for B1 {
    type Output = Fmt::NaN;
}
