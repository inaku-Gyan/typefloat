//! Type-level IEEE 754 binary32 numbers.

#[doc(inline)]
pub use crate::E8M23;
pub use encoding::{E8M23, E8M23Ty};

pub(crate) mod encoding {
    use typenum::{B0, Bit, N149, P104, P150, U0, U24, U255, U4194304, U8388608, Unsigned};

    use crate::float::{Fields, Float, Format};

    /// Format parameters for IEEE 754 binary32.
    pub struct E8M23Format;

    impl Format for E8M23Format {
        type MaxExponentField = U255;
        type FractionUnit = U8388608;
        type Precision = U24;
        type ExponentOffset = P150;
        type MinExponent = N149;
        type MaxExponent = P104;

        type Zero<S: Bit> = Float<Self, S, U0, U0>;
        type Infinity<S: Bit> = Float<Self, S, U255, U0>;
        type NaN = Float<Self, B0, U255, U4194304>;
    }

    /// A type-level IEEE binary32 bit pattern.
    ///
    /// `Sign` is a [`typenum::Bit`]. The biased `Exponent` and trailing `Fraction`
    /// are unsigned typenum integers with up to 8 and 23 bits respectively. Each
    /// integer uses the shortest binary representation, with `U0` for zero.
    /// Use [`E8M23!`](macro@crate::formats::e8m23::E8M23) to construct the type
    /// from a constant expression.
    ///
    /// The compiler checks these fields in function signatures and struct fields.
    /// A standalone type alias can defer the check until it is used.
    ///
    /// ```compile_fail
    /// use typefloat::formats::e8m23::E8M23;
    /// use typefloat::typenum::{B0, U0, U256};
    /// type Bad = E8M23<B0, U256, U0>;
    /// fn take(_: Bad) {}
    /// ```
    ///
    /// ```compile_fail
    /// use core::marker::PhantomData;
    /// use typefloat::formats::e8m23::E8M23;
    /// use typefloat::typenum::{B0, U0, UInt};
    /// struct Tag(PhantomData<E8M23<B0, U0, UInt<U0, B0>>>);
    /// ```
    ///
    /// Generic signatures can use `E8M23<S, E, F>: E8M23Ty` as a bound.
    ///
    /// Binary arithmetic rounds to nearest, ties to even. Overflow produces signed
    /// infinity, and arithmetic NaNs use the fixed encoding `0x7fc0_0000`.
    pub type E8M23<Sign, Exponent, Fraction> = Float<E8M23Format, Sign, Exponent, Fraction>;

    /// An E8M23 type with valid, canonical fields.
    pub trait E8M23Ty: Fields {
        /// The original IEEE binary32 bit pattern.
        const BITS: u32;
        /// The primitive `f32` with the same bit pattern.
        const VALUE: f32 = f32::from_bits(Self::BITS);
    }

    impl<S, E, F> E8M23Ty for E8M23<S, E, F>
    where
        Self: Fields,
    {
        const BITS: u32 =
            ((Self::Sign::U8 as u32) << 31) | (Self::Exponent::U32 << 23) | Self::Fraction::U32;
    }

    /// Constructs an [`E8M23`](type@crate::formats::e8m23::E8M23) type from a
    /// concrete constant expression.
    ///
    /// `E8M23!(value)` uses the bit pattern of an `f32` expression.
    /// `E8M23!(bits value)` takes the original `u32` encoding, including signed zero
    /// and NaN payloads.
    ///
    /// ```
    /// use typefloat::formats::e8m23::{E8M23, E8M23Ty};
    /// use typefloat::typenum::{Prod, assert_type_eq};
    ///
    /// type Half = E8M23!(0.5);
    /// type Quarter = Prod<Half, Half>;
    /// assert_type_eq!(Quarter, E8M23!(bits 0x3e80_0000));
    /// assert_eq!(Quarter::BITS, 0x3e80_0000);
    /// assert_eq!(Quarter::VALUE, 0.25);
    /// ```
    ///
    /// ```compile_fail
    /// use typefloat::formats::e8m23::{E8M23, E8M23Ty};
    /// let _ = <E8M23!(bits 0x1_0000_0000) as E8M23Ty>::BITS;
    /// ```
    #[macro_export]
    macro_rules! E8M23 {
    (bits $bits:expr $(,)?) => {
        $crate::__float_bits!(e8m23::E8M23, ::core::primitive::u32, $bits;
            31;
            30, 29, 28, 27, 26, 25, 24, 23;
            22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11,
            10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0
        )
    };

    ($value:expr $(,)?) => {
        $crate::E8M23!(bits {
            let value: ::core::primitive::f32 = $value;
            value.to_bits()
        })
    };
}
}
