//! Type-level IEEE 754 binary64 numbers.

#[doc(inline)]
pub use crate::E11M52;
pub use encoding::{E11M52, E11M52Ty};

pub(crate) mod encoding {
    use typenum::{
        B0, Bit, NInt, P971, PInt, Sum, U0, U51, U52, U53, U1023, U2047, U2251799813685248,
        U4503599627370496, Unsigned,
    };

    use crate::float::{Fields, Float, Format};

    /// Format parameters for IEEE 754 binary64.
    pub struct E11M52Format;

    impl Format for E11M52Format {
        type MaxExponentField = U2047;
        type FractionUnit = U4503599627370496;
        type Precision = U53;
        type ExponentOffset = PInt<Sum<U1023, U52>>;
        type MinExponent = NInt<Sum<U1023, U51>>;
        type MaxExponent = P971;

        type Zero<S: Bit> = Float<Self, S, U0, U0>;
        type Infinity<S: Bit> = Float<Self, S, U2047, U0>;
        type NaN = Float<Self, B0, U2047, U2251799813685248>;
    }

    /// A type-level IEEE binary64 bit pattern, also available as [`F64`](type@crate::F64).
    ///
    /// `Sign` is a [`typenum::Bit`]. The biased `Exponent` and trailing `Fraction`
    /// are unsigned typenum integers with up to 11 and 52 bits respectively. Each
    /// integer uses the shortest binary representation, with `U0` for zero.
    /// Use [`E11M52!`](macro@crate::formats::e11m52::E11M52) to construct the type
    /// from a constant expression.
    ///
    /// The compiler checks these fields in function signatures and struct fields.
    /// A standalone type alias can defer the check until it is used.
    ///
    /// ```compile_fail
    /// use typefloat::formats::e11m52::E11M52;
    /// use typefloat::typenum::{B0, U0, U2048};
    /// type Bad = E11M52<B0, U2048, U0>;
    /// fn take(_: Bad) {}
    /// ```
    ///
    /// ```compile_fail
    /// use core::marker::PhantomData;
    /// use typefloat::formats::e11m52::E11M52;
    /// use typefloat::typenum::{B0, U0, UInt};
    /// struct Tag(PhantomData<E11M52<B0, U0, UInt<U0, B0>>>);
    /// ```
    ///
    /// Generic signatures can use `E11M52<S, E, F>: E11M52Ty` as a bound.
    /// Binary arithmetic rounds to nearest, ties to even. Overflow produces signed
    /// infinity, and arithmetic NaNs use the fixed encoding `0x7ff8_0000_0000_0000`.
    pub type E11M52<Sign, Exponent, Fraction> = Float<E11M52Format, Sign, Exponent, Fraction>;

    /// An E11M52 type with valid, canonical fields.
    pub trait E11M52Ty: Fields {
        /// The original IEEE binary64 bit pattern.
        const BITS: u64;
        /// The primitive `f64` with the same bit pattern.
        const VALUE: f64 = f64::from_bits(Self::BITS);
    }

    impl<S, E, F> E11M52Ty for E11M52<S, E, F>
    where
        Self: Fields,
    {
        const BITS: u64 =
            ((Self::Sign::U8 as u64) << 63) | (Self::Exponent::U64 << 52) | Self::Fraction::U64;
    }

    /// Constructs an [`E11M52`](type@crate::formats::e11m52::E11M52) type from a
    /// concrete constant expression.
    ///
    /// `E11M52!(value)` uses the bit pattern of an `f64` expression.
    /// `E11M52!(bits value)` takes the original `u64` encoding, including signed zero
    /// and NaN payloads. [`F64!`](macro@crate::F64) is an alias for this macro.
    ///
    /// ```
    /// use typefloat::formats::e11m52::{E11M52, E11M52Ty};
    /// use typefloat::typenum::{Quot, assert_type_eq};
    ///
    /// type Third = Quot<E11M52!(1.0), E11M52!(3.0)>;
    /// assert_type_eq!(Third, E11M52!(1.0 / 3.0));
    /// assert_eq!(Third::VALUE, 1.0 / 3.0);
    /// ```
    ///
    /// ```compile_fail
    /// use typefloat::formats::e11m52::{E11M52, E11M52Ty};
    /// let _ = <E11M52!(bits 0x1_0000_0000_0000_0000) as E11M52Ty>::BITS;
    /// ```
    #[macro_export]
    macro_rules! E11M52 {
        (bits $bits:expr $(,)?) => {
            $crate::__float_bits!(e11m52::E11M52, ::core::primitive::u64, $bits;
                63;
                62, 61, 60, 59, 58, 57, 56, 55, 54, 53, 52;
                51, 50, 49, 48, 47, 46, 45, 44, 43, 42, 41, 40, 39,
                38, 37, 36, 35, 34, 33, 32, 31, 30, 29, 28, 27, 26,
                25, 24, 23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13,
                12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0
            )
        };

        ($value:expr $(,)?) => {
            $crate::E11M52!(bits {
                let value: ::core::primitive::f64 = $value;
                value.to_bits()
            })
        };
    }
}
