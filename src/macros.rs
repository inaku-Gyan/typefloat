use typenum::{B0, B1, Bit, U0, UInt, Unsigned};

use crate::float::AppendBit;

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

pub trait AppendNibble<const VALUE: u8> {
    type Output: Unsigned;
}

type AppendedBit<Prefix, Next> = <Prefix as AppendBit<Next>>::Output;
type AppendedNibble<Prefix, First, Second, Third, Fourth> =
    AppendedBit<AppendedBit<AppendedBit<AppendedBit<Prefix, First>, Second>, Third>, Fourth>;

macro_rules! impl_append_nibbles {
    ($($value:literal => $first:ident $second:ident $third:ident $fourth:ident),+ $(,)?) => {
        $(
            impl AppendNibble<$value> for U0 {
                type Output = AppendedNibble<Self, $first, $second, $third, $fourth>;
            }

            impl<U: Unsigned, B: Bit> AppendNibble<$value> for UInt<U, B> {
                type Output = AppendedNibble<Self, $first, $second, $third, $fourth>;
            }
        )+
    };
}

impl_append_nibbles! {
    0b0000 => B0 B0 B0 B0,
    0b0001 => B0 B0 B0 B1,
    0b0010 => B0 B0 B1 B0,
    0b0011 => B0 B0 B1 B1,
    0b0100 => B0 B1 B0 B0,
    0b0101 => B0 B1 B0 B1,
    0b0110 => B0 B1 B1 B0,
    0b0111 => B0 B1 B1 B1,
    0b1000 => B1 B0 B0 B0,
    0b1001 => B1 B0 B0 B1,
    0b1010 => B1 B0 B1 B0,
    0b1011 => B1 B0 B1 B1,
    0b1100 => B1 B1 B0 B0,
    0b1101 => B1 B1 B0 B1,
    0b1110 => B1 B1 B1 B0,
    0b1111 => B1 B1 B1 B1,
}

#[doc(hidden)]
#[macro_export]
macro_rules! __float_bits {
    ($format:ident, $word:ty, $bits:expr;
        $sign:literal; $($exponent:literal),+; $($fraction:literal),+ $(,)?) => {
        $crate::formats::$format<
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

    // Fold four bits at a time and expand the input expression once per group.
    (@fold $word:ty, $bits:expr; $acc:ty;
        $first:literal, $second:literal, $third:literal, $fourth:literal $(, $tail:literal)*) => {
        $crate::__float_bits!(@fold $word, $bits;
            <$acc as $crate::__private::AppendNibble<{
                let bits: $word = $bits;
                let first = (bits >> $first) & 1;
                let second = (bits >> $second) & 1;
                let third = (bits >> $third) & 1;
                let fourth = (bits >> $fourth) & 1;
                ((first << 3) | (second << 2) | (third << 1) | fourth) as ::core::primitive::u8
            }>>::Output;
            $($tail),*
        )
    };

    (@fold $word:ty, $bits:expr; $acc:ty; $head:literal $(, $tail:literal)*) => {
        $crate::__float_bits!(@fold $word, $bits;
            <$acc as $crate::__private::AppendBit<$crate::__float_bits!(@bit $word, $bits; $head)>>::Output;
            $($tail),*
        )
    };
}
