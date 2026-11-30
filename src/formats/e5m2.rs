//! Type-level OFP8 E5M2 numbers.

#[doc(inline)]
pub use crate::E5M2;
pub use encoding::{E5M2, E5M2Ty};

pub(crate) mod encoding {
    use typenum::{B0, Bit, N16, P13, P17, U0, U2, U3, U4, U31, Unsigned};

    use crate::{
        float::{Fields, Float, Format},
        formats::convert::{narrow_f32, widen_e5_to_f32},
    };

    /// Format parameters for OFP8 E5M2.
    pub struct E5M2Format;

    impl Format for E5M2Format {
        type MaxExponentField = U31;
        type FractionUnit = U4;
        type Precision = U3;
        type ExponentOffset = P17;
        type MinExponent = N16;
        type MaxExponent = P13;

        type Zero<S: Bit> = Float<Self, S, U0, U0>;
        type Infinity<S: Bit> = Float<Self, S, U31, U0>;
        type NaN = Float<Self, B0, U31, U2>;
    }

    /// A type-level OFP8 E5M2 bit pattern.
    ///
    /// `Sign` is a [`typenum::Bit`]. The biased `Exponent` and trailing `Fraction`
    /// are unsigned typenum integers with up to 5 and 2 bits respectively. Each
    /// integer uses the shortest binary representation, with `U0` for zero.
    /// Use [`E5M2!`](macro@crate::formats::e5m2::E5M2) to construct the type
    /// from a constant expression.
    ///
    /// The compiler checks these fields in function signatures and struct fields.
    /// A standalone type alias can defer the check until it is used.
    ///
    /// ```compile_fail
    /// use typefloat::formats::e5m2::E5M2;
    /// use typefloat::typenum::{B0, U0, U32};
    /// type Bad = E5M2<B0, U32, U0>;
    /// fn take(_: Bad) {}
    /// ```
    ///
    /// ```compile_fail
    /// use core::marker::PhantomData;
    /// use typefloat::formats::e5m2::E5M2;
    /// use typefloat::typenum::{B0, U0, UInt};
    /// struct Tag(PhantomData<E5M2<B0, U0, UInt<U0, B0>>>);
    /// ```
    ///
    /// Generic signatures can use `E5M2<S, E, F>: E5M2Ty` as a bound.
    ///
    /// Binary arithmetic rounds to nearest, ties to even. Overflow produces signed
    /// infinity, and arithmetic NaNs use the fixed encoding `0x7e`.
    pub type E5M2<Sign, Exponent, Fraction> = Float<E5M2Format, Sign, Exponent, Fraction>;

    /// An E5M2 type with valid, canonical fields.
    pub trait E5M2Ty: Fields {
        /// The original eight-bit encoding.
        const BITS: u8;
        /// The value widened to `f32`, preserving finite values exactly as well as
        /// the sign of zero, infinities, and NaN sign and payload bits.
        const VALUE: f32 = widen_e5_to_f32(Self::BITS as u16, FRACTION_BITS);
    }

    impl<S, E, F> E5M2Ty for E5M2<S, E, F>
    where
        Self: Fields,
    {
        const BITS: u8 =
            (Self::Sign::U8 << 7) | (Self::Exponent::U8 << FRACTION_BITS) | Self::Fraction::U8;
    }

    /// Constructs an [`E5M2`](type@crate::formats::e5m2::E5M2) type from a concrete
    /// constant expression.
    ///
    /// `E5M2!(value)` rounds an `f32` expression to nearest, ties to even, with
    /// signed infinity on overflow and `0x7e` for NaN.
    /// `E5M2!(bits value)` takes the original `u8` encoding, including signed zero
    /// and NaN payloads.
    ///
    /// ```
    /// use typefloat::formats::e5m2::{E5M2, E5M2Ty};
    /// use typefloat::typenum::{Prod, assert_type_eq};
    ///
    /// type Half = E5M2!(0.5);
    /// type Quarter = Prod<Half, Half>;
    /// assert_type_eq!(Quarter, E5M2!(bits 0x34));
    /// assert_eq!(Quarter::BITS, 0x34);
    /// assert_eq!(Quarter::VALUE, 0.25);
    /// ```
    ///
    /// ```compile_fail
    /// use typefloat::formats::e5m2::{E5M2, E5M2Ty};
    /// let _ = <E5M2!(bits 0x100) as E5M2Ty>::BITS;
    /// ```
    #[macro_export]
    macro_rules! E5M2 {
    (bits $bits:expr $(,)?) => {
        $crate::__float_bits!(e5m2::E5M2, ::core::primitive::u8, $bits;
            7;
            6, 5, 4, 3, 2;
            1, 0
        )
    };

    ($value:expr $(,)?) => {
        $crate::E5M2!(bits $crate::__private::e5m2_bits_from_f32($value))
    };
}

    const FRACTION_BITS: u32 = 2;
    const NAN_BITS: u8 = <<E5M2Format as Format>::NaN as E5M2Ty>::BITS;

    // `E5M2!(value)` expands to a call through `$crate::__private` in downstream
    // crates, so this function needs public visibility.
    pub const fn e5m2_bits_from_f32(value: f32) -> u8 {
        narrow_f32(value, 5, FRACTION_BITS, NAN_BITS as u16) as u8
    }
}
