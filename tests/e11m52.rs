use typefloat::formats::{E11M52, E11M52Ty};

mod common;

const INPUT_NAN_BITS: u64 = 0xfff0_1234_5678_9abc;
const ARITHMETIC_NAN_BITS: u64 = 0x7ff8_0000_0000_0000;

common::check_constants!(e11m52, E11M52Ty;
    MIN = f64::MIN.to_bits(),
    MAX = f64::MAX.to_bits(),
    MIN_POSITIVE = f64::MIN_POSITIVE.to_bits(),
    MIN_POSITIVE_SUBNORMAL = 1,
    EPSILON = f64::EPSILON.to_bits(),
    ZERO = 0.0_f64.to_bits(),
    NEG_ZERO = (-0.0_f64).to_bits(),
    ONE = 1.0_f64.to_bits(),
    INFINITY = f64::INFINITY.to_bits(),
    NEG_INFINITY = f64::NEG_INFINITY.to_bits(),
    NAN = ARITHMETIC_NAN_BITS,
    PI = core::f64::consts::PI.to_bits(),
    TAU = core::f64::consts::TAU.to_bits(),
    E = core::f64::consts::E.to_bits(),
    FRAC_PI_2 = core::f64::consts::FRAC_PI_2.to_bits(),
    SQRT_2 = core::f64::consts::SQRT_2.to_bits(),
    LN_2 = core::f64::consts::LN_2.to_bits(),
);

mod encoding {
    use super::{E11M52, E11M52Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{B0, U0, U1022, assert_type_eq};

    common::check_encoding!(E11M52, u64, f64;
        half = 0x3fe0_0000_0000_0000,
        negative_zero = 0x8000_0000_0000_0000,
        nan_bits = INPUT_NAN_BITS,
        nan_value_bits = 0xfff0_1234_5678_9abc,
    );

    const fn half(value: f64) -> f64 {
        value / 2.0
    }

    assert_type_eq!(E11M52!(half(1.0)), E11M52<B0, U1022, U0>);
    assert_type_eq!(
        E11M52!(f64::from_bits(INPUT_NAN_BITS)),
        E11M52!(bits, INPUT_NAN_BITS)
    );

    #[test]
    fn reads_minimum_subnormal() {
        let value: f64 = <E11M52!(bits, 1)>::VALUE;
        assert_eq!(value.to_bits(), 1);
    }

    #[test]
    fn f64_aliases_e11m52() {
        use typefloat::{F64, F64Ty};

        type Half = E11M52<B0, U1022, U0>;
        assert_type_eq!(Half, F64<B0, U1022, U0>);
        assert_type_eq!(Half, F64!(0.5));
        assert_type_eq!(Half, F64!(bits, 0x3fe0_0000_0000_0000));
        assert_eq!(<Half as F64Ty>::BITS, 0x3fe0_0000_0000_0000);
    }

    #[test]
    fn nests_f64_constructors_at_default_recursion_limit() {
        use typefloat::{F64, F64Ty};

        type Nested = F64!(<F64!(<F64!(1.0)>::VALUE)>::VALUE);
        assert_type_eq!(Nested, F64!(1.0));
        assert_eq!(Nested::BITS, 0x3ff0_0000_0000_0000);
    }
}

mod sign {
    use super::{E11M52, INPUT_NAN_BITS, common};

    common::check_sign!(E11M52, f64; INPUT_NAN_BITS, 0x7ff0_1234_5678_9abc);
}

mod comparison {
    use super::{E11M52, E11M52Ty, INPUT_NAN_BITS, common};

    common::check_comparison!(E11M52, E11M52Ty, f64; 0x0010_0000_0000_0000, INPUT_NAN_BITS);
}

mod addition {
    use super::{ARITHMETIC_NAN_BITS, E11M52, E11M52Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Sum, assert_type_eq};

    common::check_addition!(E11M52, E11M52Ty, f64; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    macro_rules! matches_native_sum {
        ($left:expr, $right:expr) => {
            assert_type_eq!(Sum<E11M52!($left), E11M52!($right)>, E11M52!($left + $right));
            assert_type_eq!(Sum<E11M52!($right), E11M52!($left)>, E11M52!($left + $right));
        };
    }

    const HALF_ULP_AT_MAX: f64 = f64::from_bits(0x7c90_0000_0000_0000);

    matches_native_sum!(0.1, 0.2);
    matches_native_sum!(f64::MAX, f64::from_bits(1));
    matches_native_sum!(f64::MAX, HALF_ULP_AT_MAX);
    matches_native_sum!(f64::from_bits(1), f64::from_bits(0x000f_ffff_ffff_ffff));
}

mod subtraction {
    use super::{ARITHMETIC_NAN_BITS, E11M52, E11M52Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Diff, assert_type_eq};

    common::check_subtraction!(E11M52, E11M52Ty, f64; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    macro_rules! matches_native_difference {
        ($left:expr, $right:expr) => {
            assert_type_eq!(Diff<E11M52!($left), E11M52!($right)>, E11M52!($left - $right));
        };
    }

    matches_native_difference!(1.0, f64::from_bits(0x3c8f_ffff_ffff_ffff));
    matches_native_difference!(1.0, f64::from_bits(0x3c90_0000_0000_0000));
    matches_native_difference!(1.0, f64::from_bits(0x3c90_0000_0000_0001));
    matches_native_difference!(1.0, f64::from_bits(0x3fef_ffff_ffff_ffff));
    matches_native_difference!(f64::MIN_POSITIVE, f64::from_bits(1));
}

mod multiplication {
    use super::{ARITHMETIC_NAN_BITS, E11M52, E11M52Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Prod, assert_type_eq};

    common::check_multiplication!(E11M52, E11M52Ty, f64; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    macro_rules! matches_native_product {
        ($left:expr, $right:expr) => {
            assert_type_eq!(Prod<E11M52!($left), E11M52!($right)>, E11M52!($left * $right));
        };
    }

    const DENSE: f64 = f64::from_bits(0x3fff_ffff_ffff_ffff);
    const SMALL: f64 = f64::from_bits(0x001f_ffff_ffff_ffff);

    matches_native_product!(DENSE, DENSE);
    matches_native_product!(SMALL, -SMALL);
    matches_native_product!(f64::MIN_POSITIVE, 0.5);
    matches_native_product!(f64::from_bits(3), 0.5);
    matches_native_product!(f64::MAX, f64::MAX);
}

mod division {
    use super::{ARITHMETIC_NAN_BITS, E11M52, E11M52Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Quot, assert_type_eq};

    common::check_division!(E11M52, E11M52Ty, f64; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    macro_rules! matches_native_quotient {
        ($left:expr, $right:expr) => {
            assert_type_eq!(Quot<E11M52!($left), E11M52!($right)>, E11M52!($left / $right));
        };
    }

    const BELOW_TWO: f64 = f64::from_bits(0x3fff_ffff_ffff_ffff);
    const MIN_SUBNORMAL: f64 = f64::from_bits(1);

    matches_native_quotient!(1.0, 3.0);
    matches_native_quotient!(1.0, BELOW_TWO);
    matches_native_quotient!(MIN_SUBNORMAL, BELOW_TWO);
    matches_native_quotient!(-MIN_SUBNORMAL, 2.0);
    matches_native_quotient!(MIN_SUBNORMAL, f64::from_bits(0x000f_ffff_ffff_ffff));
    matches_native_quotient!(MIN_SUBNORMAL, f64::MAX);
    matches_native_quotient!(f64::MAX, f64::from_bits(0x3fef_ffff_ffff_ffff));

    #[test]
    fn infers_division_of_dense_significands() {
        use core::ops::Div;

        fn divide<L, R>(left: L, right: R) -> L::Output
        where
            L: E11M52Ty + Div<R, Output: E11M52Ty>,
            R: E11M52Ty,
        {
            left / right
        }

        type Left = E11M52!(bits, 0x3ffe_dcba_999a_bbba);
        type Right = E11M52!(bits, 0x3fef_7cde_ddfe_dfe7);
        type Expected = E11M52!(Left::VALUE / Right::VALUE);

        let _: Expected = divide(Left::new(), Right::new());
        let _: Expected = Left::new() / Right::new();
    }
}
