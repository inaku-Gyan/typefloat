//! Type-level bfloat16 numbers.

#[doc(inline)]
pub use crate::E8M7;
pub use encoding::{E8M7, E8M7Ty};

pub(crate) mod encoding {
    use typenum::{B0, Bit, N133, P120, P134, U0, U8, U64, U128, U255, Unsigned};

    use crate::{
        float::{Fields, Float, Format},
        formats::convert::narrow_f32,
    };

    /// Format parameters for bfloat16.
    pub struct E8M7Format;

    impl Format for E8M7Format {
        type MaxExponentField = U255;
        type FractionUnit = U128;
        type Precision = U8;
        type ExponentOffset = P134;
        type MinExponent = N133;
        type MaxExponent = P120;

        type Zero<S: Bit> = Float<Self, S, U0, U0>;
        type Infinity<S: Bit> = Float<Self, S, U255, U0>;
        type NaN = Float<Self, B0, U255, U64>;
    }

    /// A type-level bfloat16 bit pattern, also available as [`BF16`](type@crate::BF16).
    ///
    /// `Sign` is a [`typenum::Bit`]. The biased `Exponent` and trailing `Fraction`
    /// are unsigned typenum integers with up to 8 and 7 bits respectively. Each
    /// integer uses the shortest binary representation, with `U0` for zero.
    /// Use [`E8M7!`](macro@crate::formats::e8m7::E8M7) to construct the type
    /// from a constant expression.
    ///
    /// The compiler checks these fields in function signatures and struct fields.
    /// A standalone type alias can defer the check until it is used.
    ///
    /// ```compile_fail
    /// use typefloat::formats::e8m7::E8M7;
    /// use typefloat::typenum::{B0, U0, U256};
    /// type Bad = E8M7<B0, U256, U0>;
    /// fn take(_: Bad) {}
    /// ```
    ///
    /// ```compile_fail
    /// use core::marker::PhantomData;
    /// use typefloat::formats::e8m7::E8M7;
    /// use typefloat::typenum::{B0, U0, UInt};
    /// struct Tag(PhantomData<E8M7<B0, U0, UInt<U0, B0>>>);
    /// ```
    ///
    /// Generic signatures can use `E8M7<S, E, F>: E8M7Ty` as a bound.
    /// Binary arithmetic rounds to nearest, ties to even. Overflow produces signed
    /// infinity, and arithmetic NaNs use the fixed encoding `0x7fc0`.
    pub type E8M7<Sign, Exponent, Fraction> = Float<E8M7Format, Sign, Exponent, Fraction>;

    /// An E8M7 type with valid, canonical fields.
    pub trait E8M7Ty: Fields {
        /// The original bfloat16 bit pattern.
        const BITS: u16;
        /// The value widened to `f32`, preserving finite values exactly as well as
        /// the sign of zero, infinities, and NaN sign and payload bits.
        const VALUE: f32 = f32::from_bits((Self::BITS as u32) << 16);
    }

    impl<S, E, F> E8M7Ty for E8M7<S, E, F>
    where
        Self: Fields,
    {
        const BITS: u16 = ((Self::Sign::U8 as u16) << 15)
            | (Self::Exponent::U16 << FRACTION_BITS)
            | Self::Fraction::U16;
    }

    /// Constructs an [`E8M7`](type@crate::formats::e8m7::E8M7) type from a concrete
    /// constant expression.
    ///
    /// `E8M7!(value)` rounds an `f32` expression to nearest, ties to even, with
    /// signed infinity on overflow and `0x7fc0` for NaN.
    /// `E8M7!(bits value)` takes the original `u16` encoding, including signed zero
    /// and NaN payloads. [`BF16!`](macro@crate::BF16) is an alias for this macro.
    ///
    /// ```
    /// use typefloat::formats::e8m7::{E8M7, E8M7Ty};
    /// use typefloat::typenum::{Prod, assert_type_eq};
    ///
    /// type Half = E8M7!(0.5);
    /// type Quarter = Prod<Half, Half>;
    /// assert_type_eq!(Quarter, E8M7!(bits 0x3e80));
    /// assert_eq!(Quarter::BITS, 0x3e80);
    /// assert_eq!(Quarter::VALUE, 0.25);
    /// ```
    ///
    /// ```compile_fail
    /// use typefloat::formats::e8m7::{E8M7, E8M7Ty};
    /// let _ = <E8M7!(bits 0x1_0000) as E8M7Ty>::BITS;
    /// ```
    #[macro_export]
    macro_rules! E8M7 {
        (bits $bits:expr $(,)?) => {
            $crate::__float_bits!(e8m7::E8M7, ::core::primitive::u16, $bits;
                15;
                14, 13, 12, 11, 10, 9, 8, 7;
                6, 5, 4, 3, 2, 1, 0
            )
        };

        ($value:expr $(,)?) => {
            $crate::E8M7!(bits $crate::__private::e8m7_bits_from_f32($value))
        };
    }

    const FRACTION_BITS: u32 = 7;
    const NAN_BITS: u16 = <<E8M7Format as Format>::NaN as E8M7Ty>::BITS;

    // Downstream expansion of `E8M7!(value)` calls this through `$crate::__private`.
    pub const fn e8m7_bits_from_f32(value: f32) -> u16 {
        narrow_f32(value, 8, FRACTION_BITS, NAN_BITS)
    }
}
