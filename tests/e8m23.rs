use typefloat::formats::{E8M23, E8M23Ty};

mod common;

const INPUT_NAN_BITS: u32 = 0xff85_4321;
const ARITHMETIC_NAN_BITS: u32 = 0x7fc0_0000;

common::check_constants!(e8m23, E8M23Ty;
    MIN = f32::MIN.to_bits(),
    MAX = f32::MAX.to_bits(),
    MIN_POSITIVE = f32::MIN_POSITIVE.to_bits(),
    MIN_POSITIVE_SUBNORMAL = 1,
    EPSILON = f32::EPSILON.to_bits(),
    ZERO = 0.0_f32.to_bits(),
    NEG_ZERO = (-0.0_f32).to_bits(),
    ONE = 1.0_f32.to_bits(),
    INFINITY = f32::INFINITY.to_bits(),
    NEG_INFINITY = f32::NEG_INFINITY.to_bits(),
    NAN = ARITHMETIC_NAN_BITS,
    PI = core::f32::consts::PI.to_bits(),
    TAU = core::f32::consts::TAU.to_bits(),
    E = core::f32::consts::E.to_bits(),
    FRAC_PI_2 = core::f32::consts::FRAC_PI_2.to_bits(),
    SQRT_2 = core::f32::consts::SQRT_2.to_bits(),
    LN_2 = core::f32::consts::LN_2.to_bits(),
);

mod encoding {
    use super::{E8M23, E8M23Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{B0, B1, U0, U126, U254, U8388607, assert_type_eq};

    common::check_encoding!(E8M23, u32, f32;
        half = 0x3f00_0000,
        negative_zero = 0x8000_0000,
        nan_bits = INPUT_NAN_BITS,
        nan_value_bits = 0xff85_4321,
    );

    const fn half(value: f32) -> f32 {
        value / 2.0
    }

    assert_type_eq!(E8M23!(half(1.0)), E8M23<B0, U126, U0>);
    assert_type_eq!(E8M23!(half(1.0)), E8M23!(bits, 0x3f00_0000));
    assert_type_eq!(E8M23!(0.0), E8M23<B0, U0, U0>);
    assert_type_eq!(E8M23!(-0.0), E8M23<B1, U0, U0>);
    assert_type_eq!(E8M23!(f32::MAX), E8M23<B0, U254, U8388607>);

    #[test]
    fn reads_minimum_subnormal() {
        type Subnormal = E8M23!(bits, 0x0000_0001);
        assert_eq!(Subnormal::VALUE.to_bits(), 1);
    }

    #[test]
    fn f32_aliases_e8m23() {
        use typefloat::{F32, F32Ty};

        type Half = E8M23<B0, U126, U0>;
        assert_type_eq!(Half, F32<B0, U126, U0>);
        assert_type_eq!(Half, F32!(0.5));
        assert_type_eq!(Half, F32!(bits, 0x3f00_0000));
        assert_eq!(<Half as F32Ty>::BITS, 0x3f00_0000);
    }
}

mod sign {
    use super::{E8M23, INPUT_NAN_BITS, common};

    common::check_sign!(E8M23, f32; INPUT_NAN_BITS, 0x7f85_4321);
}

mod comparison {
    use super::{E8M23, E8M23Ty, INPUT_NAN_BITS, common};
    use typefloat::cmp::{PartialCmp, PartialCompare};
    use typefloat::typenum::Ord;

    common::check_comparison!(E8M23, E8M23Ty, f32; 0x0080_0000, INPUT_NAN_BITS);

    #[test]
    fn matches_native_partial_comparison() {
        fn check<L, R>()
        where
            L: E8M23Ty + PartialCmp<R>,
            R: E8M23Ty,
            PartialCompare<L, R>: Ord,
        {
            assert_eq!(
                Some(PartialCompare::<L, R>::to_ordering()),
                L::VALUE.partial_cmp(&R::VALUE)
            );
        }

        check::<E8M23!(0.1), E8M23!(0.2)>();
        check::<E8M23!(-1.999_999_9), E8M23!(-2.0)>();
        check::<E8M23!(f32::MIN_POSITIVE), E8M23!(bits, 0x007f_ffff)>();
    }
}

mod addition {
    use super::{ARITHMETIC_NAN_BITS, E8M23, E8M23Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Sum, assert_type_eq};

    common::check_addition!(E8M23, E8M23Ty, f32; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    macro_rules! matches_native_sum {
        ($left:expr, $right:expr) => {
            assert_type_eq!(Sum<E8M23!($left), E8M23!($right)>, E8M23!($left + $right));
            assert_type_eq!(Sum<E8M23!($right), E8M23!($left)>, E8M23!($right + $left));
        };
    }

    const HALF_ULP_AT_MAX: f32 = f32::from_bits(0x7300_0000);

    matches_native_sum!(0.5, 0.25);
    matches_native_sum!(0.1, 0.2);
    matches_native_sum!(1.0, -f32::from_bits(0x3f7f_ffff));
    matches_native_sum!(1.0, f32::from_bits(0x3380_0000));
    matches_native_sum!(f32::from_bits(0x3f80_0001), f32::from_bits(0x3380_0000));
    matches_native_sum!(1.0, f32::from_bits(0xb340_0000));
    matches_native_sum!(1.0, f32::from_bits(0xb2ff_ffff));
    matches_native_sum!(f32::MAX, f32::from_bits(1));
    matches_native_sum!(f32::MAX, HALF_ULP_AT_MAX);
    matches_native_sum!(f32::MAX, f32::MAX);
    matches_native_sum!(f32::MIN_POSITIVE, -f32::from_bits(1));
    matches_native_sum!(f32::from_bits(1), f32::from_bits(0x007f_ffff));
}

mod subtraction {
    use super::{ARITHMETIC_NAN_BITS, E8M23, E8M23Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Diff, assert_type_eq};

    common::check_subtraction!(E8M23, E8M23Ty, f32; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    macro_rules! matches_native_difference {
        ($left:expr, $right:expr) => {
            assert_type_eq!(Diff<E8M23!($left), E8M23!($right)>, E8M23!($left - $right));
        };
    }

    matches_native_difference!(0.5, 1.25);
    matches_native_difference!(1.0, f32::from_bits(0x3300_0000));
    matches_native_difference!(1.0, f32::from_bits(0x3300_0001));
    matches_native_difference!(f32::MIN_POSITIVE, f32::from_bits(1));
    matches_native_difference!(f32::MAX, -f32::from_bits(0x7300_0000));
}

mod multiplication {
    use super::{ARITHMETIC_NAN_BITS, E8M23, E8M23Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Prod, assert_type_eq};

    common::check_multiplication!(E8M23, E8M23Ty, f32; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    macro_rules! matches_native_product {
        ($left:expr, $right:expr) => {
            assert_type_eq!(Prod<E8M23!($left), E8M23!($right)>, E8M23!($left * $right));
        };
    }

    matches_native_product!(0.5, 0.5);
    matches_native_product!(f32::MAX, f32::MAX);
    matches_native_product!(f32::from_bits(0x3ffe_dcbd), f32::from_bits(0x3fef_7cdb));
    matches_native_product!(f32::MIN_POSITIVE, 0.5);
    matches_native_product!(f32::from_bits(1), f32::from_bits(1));
    matches_native_product!(f32::from_bits(1), 0.5);
    matches_native_product!(-f32::from_bits(1), 0.5);
    matches_native_product!(f32::from_bits(3), 0.5);
    matches_native_product!(f32::from_bits(0x007f_ffff), f32::from_bits(0x3f80_0001));
}

mod division {
    use super::{ARITHMETIC_NAN_BITS, E8M23, E8M23Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Quot, assert_type_eq};

    common::check_division!(E8M23, E8M23Ty, f32; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    macro_rules! matches_native_quotient {
        ($left:expr, $right:expr) => {
            assert_type_eq!(Quot<E8M23!($left), E8M23!($right)>, E8M23!($left / $right));
        };
    }

    matches_native_quotient!(6.0, -2.0);
    matches_native_quotient!(1.0, 3.0);
    matches_native_quotient!(1.0, f32::from_bits(0x3fff_ffff));
    matches_native_quotient!(f32::from_bits(0x3ffe_dcbd), f32::from_bits(0x3fef_7cdb));
    matches_native_quotient!(f32::from_bits(1), 2.0);
    matches_native_quotient!(-f32::from_bits(1), 2.0);
    matches_native_quotient!(f32::from_bits(1), f32::from_bits(0x3fff_ffff));
    matches_native_quotient!(f32::from_bits(3), 2.0);
    matches_native_quotient!(f32::from_bits(0x00ff_ffff), 2.0);
    matches_native_quotient!(f32::from_bits(1), f32::from_bits(0x007f_ffff));
    matches_native_quotient!(f32::from_bits(1), f32::MAX);
    matches_native_quotient!(f32::MAX, 1.0);
    matches_native_quotient!(f32::MAX, f32::from_bits(0x3f7f_ffff));
}
