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

#[doc(hidden)]
#[macro_export]
macro_rules! __float_bits {
    ($format:ident, $word:ty, $bits:expr;
        $sign:literal; $($exponent:literal),+; $($fraction:literal),+ $(,)?) => {
        $crate::$format<
            $crate::__float_bits!(@bit $word, $bits; $sign),
            $crate::__float_bits!(@uint $word, $bits; $($exponent),+),
            $crate::__float_bits!(@uint $word, $bits; $($fraction),+),
        >
    };

    (@bit $word:ty, $bits:expr; $shift:literal) => {
        <$crate::__private::ConstBit<{
            let bits: $word = $bits;
            ((bits >> $shift) & 1) != 0
        }> as $crate::__private::ToBit>::Output
    };

    (@uint $word:ty, $bits:expr; $($shift:literal),+) => {
        $crate::__float_bits!(@fold $word, $bits; $crate::typenum::U0; $($shift),+)
    };

    (@fold $word:ty, $bits:expr; $acc:ty;) => { $acc };

    (@fold $word:ty, $bits:expr; $acc:ty; $head:literal $(, $tail:literal)*) => {
        $crate::__float_bits!(@fold $word, $bits;
            <$acc as $crate::__private::AppendBit<$crate::__float_bits!(@bit $word, $bits; $head)>>::Output;
            $($tail),*
        )
    };
}
