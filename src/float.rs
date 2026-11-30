use core::marker::PhantomData;
use typenum::{
    B0, B1, Bit, Compare, Eq, Equal, Integer, IsEqual, IsLess, IsLessOrEqual, Less, NonZero, U0,
    U1, UInt, Unsigned,
};

pub struct Float<Fmt, S, E, F>(PhantomData<(Fmt, S, E, F)>)
where
    Self: Fields;

impl<Fmt, S, E, F> Float<Fmt, S, E, F>
where
    Self: Fields,
{
    /// Returns the zero-sized value of this floating-point type.
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<Fmt, S, E, F> Default for Float<Fmt, S, E, F>
where
    Self: Fields,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<Fmt, S, E, F> Copy for Float<Fmt, S, E, F> where Self: Fields {}

impl<Fmt, S, E, F> Clone for Float<Fmt, S, E, F>
where
    Self: Fields,
{
    fn clone(&self) -> Self {
        *self
    }
}

pub trait Format {
    type MaxExponentField: Unsigned;
    type TopExponent;
    type FractionUnit: Unsigned;
    type Precision: Unsigned + NonZero;
    // The exponent scales an integer significand, including the implicit bit.
    type ExponentOffset: Integer;
    type MinExponent: Integer;
    type MaxExponent: Integer;

    type Zero<S: Bit>: Fields + Default;
    type MaxFinite<S: Bit>: Fields + Default;
    // Non-saturating result for overflow, an infinite source, or a nonzero
    // finite value divided by zero.
    type Overflow<S: Bit>: Fields + Default;
    type NaN: Fields + Default;
}

pub(crate) const fn assert_format_parameters<Fmt: Format>(fraction_bits: u32) {
    assert!(
        Fmt::FractionUnit::U64 == 1_u64 << fraction_bits,
        "FractionUnit must equal two raised to the fraction width",
    );
    assert!(
        Fmt::Precision::U32 == fraction_bits + 1,
        "Precision must include the implicit bit in addition to the fraction width",
    );

    let max_finite_exponent = <Fmt::MaxFinite<B0> as Fields>::Exponent::I64;
    assert!(
        Fmt::MaxExponent::I64 == max_finite_exponent - Fmt::ExponentOffset::I64,
        "MaxExponent must equal the exponent field of MaxFinite minus ExponentOffset",
    );
}

pub trait Fields {
    type Sign: Bit;
    type Exponent: Unsigned;
    type Fraction: Unsigned;
}

impl<Fmt, S, E, F> Fields for Float<Fmt, S, E, F>
where
    Fmt: Format,
    S: Bit,
    E: CanonicalUnsigned + IsLessOrEqual<Fmt::MaxExponentField, Output = B1>,
    F: CanonicalUnsigned + IsLess<Fmt::FractionUnit, Output = B1>,
{
    type Sign = S;
    type Exponent = E;
    type Fraction = F;
}

trait CanonicalUnsigned: Unsigned {}

impl CanonicalUnsigned for U0 {}
impl CanonicalUnsigned for U1 {}
impl<U, B, L: Bit> CanonicalUnsigned for UInt<UInt<U, B>, L> where UInt<U, B>: CanonicalUnsigned {}

pub struct Zero;
pub struct Subnormal;
pub struct Normal;
pub struct Infinity;
pub struct NaN;

pub type ClassOf<Fmt, E, F> = <(E, F) as ClassifyExponent<
    Compare<E, <Fmt as Format>::MaxExponentField>,
    <Fmt as Format>::TopExponent,
>>::Output;

// Match raw fields so classification also works during operand inference.
pub trait ClassifyExponent<Order, Top> {
    type Output;
}

impl<Top> ClassifyExponent<Less, Top> for (U0, U0) {
    type Output = Zero;
}

impl<Top, U, B> ClassifyExponent<Less, Top> for (U0, UInt<U, B>) {
    type Output = Subnormal;
}

impl<Top, U, B, F> ClassifyExponent<Less, Top> for (UInt<U, B>, F) {
    type Output = Normal;
}

impl<Top: ClassifyTop<F>, E, F> ClassifyExponent<Equal, Top> for (E, F) {
    type Output = Top::Output;
}

pub struct IeeeTopExponent;
pub struct NaNAt<Fraction>(PhantomData<Fraction>);

pub trait ClassifyTop<Fraction> {
    type Output;
}

impl ClassifyTop<U0> for IeeeTopExponent {
    type Output = Infinity;
}

impl<U, B> ClassifyTop<UInt<U, B>> for IeeeTopExponent {
    type Output = NaN;
}

impl<F, Reserved> ClassifyTop<F> for NaNAt<Reserved>
where
    F: IsEqual<Reserved>,
    Eq<F, Reserved>: NormalOrNaN,
{
    type Output = <Eq<F, Reserved> as NormalOrNaN>::Output;
}

pub trait NormalOrNaN {
    type Output;
}

impl NormalOrNaN for B0 {
    type Output = Normal;
}

impl NormalOrNaN for B1 {
    type Output = NaN;
}

pub trait AppendBit<B: Bit> {
    type Output: Unsigned;
}

// Starting at U0 and skipping leading zeros produces a canonical UInt.
impl AppendBit<B0> for U0 {
    type Output = U0;
}

impl AppendBit<B1> for U0 {
    type Output = U1;
}

impl<U: Unsigned, B: Bit, L: Bit> AppendBit<L> for UInt<U, B> {
    type Output = UInt<Self, L>;
}
