#[doc(hidden)]
pub mod __private {
    use typenum::{B0, B1, Bit, U0, U1, UInt, Unsigned};

    pub struct ConstBit<const SET: bool>;

    pub trait ToBit {
        type Output: Bit;
    }

    impl ToBit for ConstBit<false> {
        type Output = B0;
    }

    impl ToBit for ConstBit<true> {
        type Output = B1;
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
}

/// Constructs a [`F32`](type@crate::F32) type from a concrete constant expression.
///
/// `F32!(value)` accepts an `f32` expression. `F32!(bits value)` accepts the
/// original bit pattern as a `u32`, including signed zero and NaN payloads.
///
/// ```
/// use typefloat::{F32, F32Ty};
///
/// type NegativeZero = F32!(-0.0);
/// type Nan = F32!(bits 0x7fc0_0001);
/// assert_eq!(NegativeZero::BITS, 0x8000_0000);
/// assert_eq!(Nan::VALUE.to_bits(), 0x7fc0_0001);
/// ```
#[macro_export]
macro_rules! F32 {
    (bits $bits:expr $(,)?) => {
        $crate::F32<
            $crate::F32!(@bit $bits; 31),
            $crate::F32!(@fold $bits; $crate::typenum::U0; 30, 29, 28, 27, 26, 25, 24, 23),
            $crate::F32!(@fold $bits; $crate::typenum::U0;
                22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11,
                10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0
            ),
        >
    };

    ($value:expr $(,)?) => {
        $crate::F32!(bits {
            let value: ::core::primitive::f32 = $value;
            value.to_bits()
        })
    };

    (@bit $bits:expr; $shift:literal) => {
        <$crate::__private::ConstBit<{
            let bits: ::core::primitive::u32 = $bits;
            (bits & (1u32 << $shift)) != 0
        }> as $crate::__private::ToBit>::Output
    };

    (@fold $bits:expr; $acc:ty;) => { $acc };

    (@fold $bits:expr; $acc:ty; $head:literal $(, $tail:literal)*) => {
        $crate::F32!(@fold $bits;
            <$acc as $crate::__private::AppendBit<$crate::F32!(@bit $bits; $head)>>::Output;
            $($tail),*
        )
    };
}
