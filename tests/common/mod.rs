macro_rules! check_encoding {
    ($float:ident, $word:ty, $primitive:ident;
        half = $half_bits:literal,
        negative_zero = $negative_zero_bits:literal,
        nan_bits = $nan_bits:expr,
        nan_value_bits = $nan_value_bits:literal $(,)?) => {
        #[test]
        fn raw_bits_round_trip() {
            use typefloat::typenum::assert_type_eq;

            type Half = $float! { bits, $half_bits };
            type NegativeZero = $float! { bits, $negative_zero_bits };
            type Nan = $float! { bits, $nan_bits };

            assert_type_eq!($float!(0.5), Half);
            let half_bits: $word = Half::BITS;
            assert_eq!(half_bits, $half_bits);
            assert_eq!(Half::VALUE, 0.5);
            assert_eq!(NegativeZero::BITS, $negative_zero_bits);
            let negative_zero: $primitive = -0.0;
            assert_eq!(NegativeZero::VALUE.to_bits(), negative_zero.to_bits());
            assert_eq!(Nan::BITS, $nan_bits);
            assert_eq!(Nan::VALUE.to_bits(), $nan_value_bits);
        }

        #[test]
        fn accepts_a_function_named_bits() {
            use typefloat::typenum::assert_type_eq;

            const fn bits(encoding: $word) -> $primitive {
                encoding as $primitive
            }

            assert_type_eq!($float!(bits(1)), $float!(1.0));
        }
    };
}

macro_rules! check_constants {
    ($module:ident, $float_ty:ident; $($name:ident = $bits:expr),+ $(,)?) => {
        #[cfg(feature = "consts")]
        #[test]
        fn named_constants_have_expected_encodings() {
            use typefloat::formats::$float_ty;
            use typefloat::formats::consts::$module as consts;

            $(assert_eq!(consts::$name::BITS, $bits, stringify!($name));)+
        }

        #[cfg(feature = "consts")]
        #[test]
        fn named_constants_reduce_in_arithmetic() {
            use typefloat::formats::consts::$module::{NAN, PI, TAU, ZERO};
            use typefloat::typenum::{Quot, Sum, assert_type_eq};

            assert_type_eq!(Sum<PI, PI>, TAU);
            assert_type_eq!(Quot<ZERO, ZERO>, NAN);
        }
    };
}

macro_rules! check_addition {
    ($float:ident, $float_ty:ident $(, $primitive:ident)?; $nan_bits:expr, $arithmetic_nan_bits:expr) => {
        #[test]
        fn generic_sum_reduces_to_the_expected_type() {
            use core::ops::Add;

            fn add<L, R>(left: L, right: R) -> L::Output
            where
                L: $float_ty + Add<R, Output: $float_ty>,
                R: $float_ty,
            {
                left + right
            }

            let _: $float!(0.75) = add(<$float!(0.5)>::new(), <$float!(0.25)>::new());
        }

        #[test]
        fn signed_zeros_and_exact_cancellation() {
            use typefloat::typenum::{Sum, assert_type_eq};

            type Zero = $float!(0.0);
            type NegativeZero = $float!(-0.0);
            type Three = $float!(3.0);

            assert_type_eq!(Sum<Zero, NegativeZero>, Zero);
            assert_type_eq!(Sum<NegativeZero, Zero>, Zero);
            assert_type_eq!(Sum<NegativeZero, NegativeZero>, NegativeZero);
            assert_type_eq!(Sum<NegativeZero, Three>, Three);
            assert_type_eq!(Sum<Three, NegativeZero>, Three);
            assert_type_eq!(Sum<$float!(1.0), $float!(-1.0)>, Zero);
            assert_type_eq!(Sum<$float!(-1.0), $float!(1.0)>, Zero);
        }

        #[test]
        fn special_values() {
            use typefloat::typenum::{Sum, assert_type_eq};

            type Nan = $float! { bits, $nan_bits };
            type ArithmeticNan = $float! { bits, $arithmetic_nan_bits };

            $(
                type Infinity = $float!($primitive::INFINITY);
                type NegativeInfinity = $float!($primitive::NEG_INFINITY);
                type NegativeThree = $float!(-3.0);
                assert_type_eq!(Sum<Infinity, NegativeThree>, Infinity);
                assert_type_eq!(Sum<NegativeThree, Infinity>, Infinity);
                assert_type_eq!(Sum<NegativeInfinity, NegativeInfinity>, NegativeInfinity);
                assert_type_eq!(Sum<Infinity, NegativeInfinity>, ArithmeticNan);
                assert_type_eq!(Sum<NegativeInfinity, Infinity>, ArithmeticNan);
            )?
            assert_type_eq!(Sum<Nan, $float!(-0.0)>, ArithmeticNan);
            assert_type_eq!(Sum<$float!(1.0), Nan>, ArithmeticNan);
        }
    };
}

macro_rules! check_multiplication {
    ($float:ident, $float_ty:ident $(, $primitive:ident)?; $nan_bits:expr, $arithmetic_nan_bits:expr) => {
        #[test]
        fn generic_product_reduces_to_the_expected_type() {
            use core::ops::Mul;

            fn multiply<L, R>(left: L, right: R) -> L::Output
            where
                L: $float_ty + Mul<R, Output: $float_ty>,
                R: $float_ty,
            {
                left * right
            }

            let _: $float!(0.25) = multiply(<$float!(0.5)>::new(), <$float!(0.5)>::new());
        }

        #[test]
        fn signed_finite_values_and_zeros() {
            use typefloat::typenum::{Prod, assert_type_eq};

            type Zero = $float!(0.0);
            type NegativeZero = $float!(-0.0);

            assert_type_eq!(Prod<$float!(-2.0), $float!(-0.25)>, $float!(0.5));
            assert_type_eq!(Prod<$float!(2.0), $float!(-0.25)>, $float!(-0.5));
            assert_type_eq!(Prod<NegativeZero, $float!(3.0)>, NegativeZero);
            assert_type_eq!(Prod<NegativeZero, $float!(-3.0)>, Zero);
        }

        #[test]
        fn special_values() {
            use typefloat::typenum::{Prod, assert_type_eq};

            type Nan = $float! { bits, $nan_bits };
            type ArithmeticNan = $float! { bits, $arithmetic_nan_bits };

            $(
                type Infinity = $float!($primitive::INFINITY);
                type NegativeInfinity = $float!($primitive::NEG_INFINITY);
                type NegativeThree = $float!(-3.0);
                assert_type_eq!(Prod<Infinity, NegativeThree>, NegativeInfinity);
                assert_type_eq!(Prod<NegativeThree, Infinity>, NegativeInfinity);
                assert_type_eq!(Prod<NegativeInfinity, NegativeInfinity>, Infinity);
                assert_type_eq!(Prod<$float!(0.0), Infinity>, ArithmeticNan);
                assert_type_eq!(Prod<$float!(0.0), NegativeInfinity>, ArithmeticNan);
                assert_type_eq!(Prod<Infinity, $float!(-0.0)>, ArithmeticNan);
            )?
            assert_type_eq!(Prod<Nan, $float!(1.0)>, ArithmeticNan);
            assert_type_eq!(Prod<$float!(1.0), Nan>, ArithmeticNan);
        }
    };
}

macro_rules! check_sign {
    ($float:ident $(, $primitive:ident)?; $negative_nan_bits:expr, $positive_nan_bits:literal) => {
        type NegativeNan = $float! { bits, $negative_nan_bits };
        type PositiveNan = $float! { bits, $positive_nan_bits };

        #[test]
        fn negation_flips_the_sign() {
            use typefloat::typenum::{Negate, assert_type_eq};

            type Positive = $float!(1.5);
            type Negative = $float!(-1.5);
            let _: Negative = -Positive::new();
            assert_type_eq!(Negate<Negative>, Positive);
            assert_type_eq!(Negate<$float!(0.0)>, $float!(-0.0));
            assert_type_eq!(Negate<$float!(-0.0)>, $float!(0.0));
            $(
                assert_type_eq!(
                    Negate<$float!($primitive::INFINITY)>,
                    $float!($primitive::NEG_INFINITY)
                );
            )?
            assert_type_eq!(Negate<NegativeNan>, PositiveNan);
            assert_type_eq!(Negate<PositiveNan>, NegativeNan);
        }

        #[test]
        fn absolute_value_clears_the_sign() {
            use typefloat::typenum::{AbsVal, assert_type_eq};

            assert_type_eq!(AbsVal<$float!(-1.5)>, $float!(1.5));
            assert_type_eq!(AbsVal<$float!(1.5)>, $float!(1.5));
            assert_type_eq!(AbsVal<$float!(-0.0)>, $float!(0.0));
            $(
                assert_type_eq!(
                    AbsVal<$float!($primitive::NEG_INFINITY)>,
                    $float!($primitive::INFINITY)
                );
            )?
            assert_type_eq!(AbsVal<NegativeNan>, PositiveNan);
            assert_type_eq!(AbsVal<PositiveNan>, PositiveNan);
        }
    };
}

macro_rules! check_subtraction {
    ($float:ident, $float_ty:ident $(, $primitive:ident)?; $nan_bits:expr, $arithmetic_nan_bits:expr) => {
        #[test]
        fn generic_difference_reduces_to_the_expected_type() {
            use core::ops::Sub;

            fn subtract<L, R>(left: L, right: R) -> L::Output
            where
                L: $float_ty + Sub<R, Output: $float_ty>,
                R: $float_ty,
            {
                left - right
            }

            let _: $float!(-0.75) = subtract(<$float!(0.5)>::new(), <$float!(1.25)>::new());
        }

        #[test]
        fn signed_zeros_and_exact_cancellation() {
            use typefloat::typenum::{Diff, assert_type_eq};

            type Zero = $float!(0.0);
            type NegativeZero = $float!(-0.0);
            type Three = $float!(3.0);

            assert_type_eq!(Diff<NegativeZero, Zero>, NegativeZero);
            assert_type_eq!(Diff<Zero, NegativeZero>, Zero);
            assert_type_eq!(Diff<NegativeZero, NegativeZero>, Zero);
            assert_type_eq!(Diff<Three, Three>, Zero);
        }

        #[test]
        fn special_values() {
            use typefloat::typenum::{Diff, assert_type_eq};

            type Three = $float!(3.0);
            type Nan = $float! { bits, $nan_bits };
            type ArithmeticNan = $float! { bits, $arithmetic_nan_bits };

            $(
                type Infinity = $float!($primitive::INFINITY);
                type NegativeInfinity = $float!($primitive::NEG_INFINITY);
                assert_type_eq!(Diff<Infinity, Three>, Infinity);
                assert_type_eq!(Diff<Three, Infinity>, NegativeInfinity);
                assert_type_eq!(Diff<Infinity, NegativeInfinity>, Infinity);
                assert_type_eq!(Diff<Infinity, Infinity>, ArithmeticNan);
                assert_type_eq!(Diff<NegativeInfinity, NegativeInfinity>, ArithmeticNan);
            )?
            assert_type_eq!(Diff<Nan, Three>, ArithmeticNan);
            assert_type_eq!(Diff<Three, Nan>, ArithmeticNan);
        }
    };
}

macro_rules! check_division {
    ($float:ident, $float_ty:ident $(, $primitive:ident)?; $nan_bits:expr, $arithmetic_nan_bits:expr) => {
        #[test]
        fn generic_quotient_reduces_to_the_expected_type() {
            use core::ops::Div;

            fn divide<L, R>(left: L, right: R) -> L::Output
            where
                L: $float_ty + Div<R, Output: $float_ty>,
                R: $float_ty,
            {
                left / right
            }

            let _: $float!(-0.25) = divide(<$float!(0.5)>::new(), <$float!(-2.0)>::new());
        }

        #[test]
        fn signed_zeros() {
            use typefloat::typenum::{Quot, assert_type_eq};

            type Zero = $float!(0.0);
            type NegativeZero = $float!(-0.0);
            type Three = $float!(3.0);
            type NegativeThree = $float!(-3.0);

            $(
                type Infinity = $float!($primitive::INFINITY);
                type NegativeInfinity = $float!($primitive::NEG_INFINITY);
                assert_type_eq!(Quot<Three, NegativeZero>, NegativeInfinity);
                assert_type_eq!(Quot<NegativeThree, NegativeZero>, Infinity);
                assert_type_eq!(Quot<Infinity, NegativeZero>, NegativeInfinity);
                assert_type_eq!(Quot<NegativeInfinity, NegativeThree>, Infinity);
                assert_type_eq!(Quot<Three, NegativeInfinity>, NegativeZero);
                assert_type_eq!(Quot<NegativeZero, NegativeInfinity>, Zero);
            )?
            assert_type_eq!(Quot<NegativeZero, Three>, NegativeZero);
            assert_type_eq!(Quot<NegativeZero, NegativeThree>, Zero);
        }

        #[test]
        fn invalid_divisions_and_nans() {
            use typefloat::typenum::{Quot, assert_type_eq};

            type Zero = $float!(0.0);
            type NegativeZero = $float!(-0.0);
            type Three = $float!(3.0);
            type Nan = $float! { bits, $nan_bits };
            type ArithmeticNan = $float! { bits, $arithmetic_nan_bits };

            assert_type_eq!(Quot<Zero, NegativeZero>, ArithmeticNan);
            $(
                type Infinity = $float!($primitive::INFINITY);
                type NegativeInfinity = $float!($primitive::NEG_INFINITY);
                assert_type_eq!(Quot<Infinity, NegativeInfinity>, ArithmeticNan);
                assert_type_eq!(Quot<Infinity, Nan>, ArithmeticNan);
            )?
            assert_type_eq!(Quot<Nan, Three>, ArithmeticNan);
            assert_type_eq!(Quot<Three, Nan>, ArithmeticNan);
            assert_type_eq!(Quot<Nan, Zero>, ArithmeticNan);
            assert_type_eq!(Quot<Nan, Nan>, ArithmeticNan);
        }
    };
}

macro_rules! check_comparison {
    ($float:ident, $float_ty:ident $(, $primitive:ident)?; $min_normal_bits:literal, $nan_bits:expr) => {
        type One = $float!(1.0);
        type OneAndAHalf = $float!(1.5);
        type Two = $float!(2.0);
        type Zero = $float!(0.0);
        type NegativeZero = $float!(-0.0);
        type Nan = $float!(bits, $nan_bits);

        #[test]
        fn compares_values_by_sign_and_magnitude() {
            use typefloat::cmp::PartialCompare;
            use typefloat::typenum::{Equal, Greater, Less, assert_type_eq};

            assert_type_eq!(PartialCompare<One, One>, Equal);
            assert_type_eq!(PartialCompare<One, OneAndAHalf>, Less);
            assert_type_eq!(PartialCompare<OneAndAHalf, Two>, Less);
            assert_type_eq!(PartialCompare<Two, OneAndAHalf>, Greater);
            assert_type_eq!(PartialCompare<$float!(-1.0), $float!(-1.5)>, Greater);
            assert_type_eq!(PartialCompare<$float!(-2.0), $float!(-1.5)>, Less);
            assert_type_eq!(PartialCompare<$float!(-1.0), One>, Less);
            assert_type_eq!(PartialCompare<One, $float!(-1.0)>, Greater);
        }

        #[test]
        fn compares_at_encoding_boundaries() {
            use typefloat::cmp::PartialCompare;
            use typefloat::typenum::{Equal, Less, Negate, assert_type_eq};

            type SmallestNormal = $float!(bits, $min_normal_bits);
            type LargestSubnormal = $float!(bits, $min_normal_bits - 1);

            assert_type_eq!(PartialCompare<Zero, NegativeZero>, Equal);
            assert_type_eq!(PartialCompare<NegativeZero, Zero>, Equal);
            assert_type_eq!(PartialCompare<NegativeZero, LargestSubnormal>, Less);
            assert_type_eq!(PartialCompare<Negate<LargestSubnormal>, Zero>, Less);
            assert_type_eq!(PartialCompare<LargestSubnormal, SmallestNormal>, Less);
            assert_type_eq!(
                PartialCompare<Negate<SmallestNormal>, Negate<LargestSubnormal>>,
                Less
            );
            $(
                type Infinity = $float!($primitive::INFINITY);
                type NegativeInfinity = $float!($primitive::NEG_INFINITY);
                type LargestFinite = $float!(bits, Infinity::BITS - 1);
                type BelowLargestFinite = $float!(bits, Infinity::BITS - 2);
                assert_type_eq!(PartialCompare<BelowLargestFinite, LargestFinite>, Less);
                assert_type_eq!(PartialCompare<LargestFinite, Infinity>, Less);
                assert_type_eq!(PartialCompare<NegativeInfinity, Negate<LargestFinite>>, Less);
                assert_type_eq!(PartialCompare<Infinity, Infinity>, Equal);
                assert_type_eq!(PartialCompare<NegativeInfinity, Infinity>, Less);
            )?
        }

        #[test]
        fn nans_compare_as_unordered() {
            use typefloat::cmp::{PartialCompare, Unordered};
            use typefloat::typenum::{AbsVal, assert_type_eq};

            assert_type_eq!(PartialCompare<Nan, One>, Unordered);
            assert_type_eq!(PartialCompare<One, Nan>, Unordered);
            assert_type_eq!(PartialCompare<Nan, Nan>, Unordered);
            assert_type_eq!(PartialCompare<Nan, AbsVal<Nan>>, Unordered);
        }

        #[test]
        fn predicates_reduce_to_bits() {
            use typefloat::typenum::{
                B0, B1, Eq, Gr, GrEq, IsLess, Le, LeEq, NotEq, assert_type_eq,
            };

            type Relations<L, R> = (Le<L, R>, LeEq<L, R>, Gr<L, R>, GrEq<L, R>, Eq<L, R>, NotEq<L, R>);
            assert_type_eq!(Relations<One, Two>, (B1, B1, B0, B0, B0, B1));
            assert_type_eq!(Relations<Zero, NegativeZero>, (B0, B1, B0, B1, B1, B0));
            assert_type_eq!(Relations<Two, One>, (B0, B0, B1, B1, B0, B1));
            assert_type_eq!(Relations<Nan, Nan>, (B0, B0, B0, B0, B0, B1));

            fn less<L: IsLess<R>, R>(left: L, right: R) -> Le<L, R> {
                left.is_less(right)
            }

            let _: B1 = less(One::new(), Two::new());
            let _: B0 = Two::new().is_less(One::new());
        }
    };
}

pub(crate) use {
    check_addition, check_comparison, check_constants, check_division, check_encoding,
    check_multiplication, check_sign, check_subtraction,
};
