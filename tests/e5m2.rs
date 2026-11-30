use typefloat::formats::{E5M2, E5M2Ty};

mod common;

const INPUT_NAN_BITS: u8 = 0xfd;
const ARITHMETIC_NAN_BITS: u8 = 0x7e;

common::check_constants!(e5m2, E5M2Ty;
    MIN = 0xfb,
    MAX = 0x7b,
    MIN_POSITIVE = 0x04,
    MIN_POSITIVE_SUBNORMAL = 0x01,
    EPSILON = 0x34,
    ZERO = 0x00,
    NEG_ZERO = 0x80,
    ONE = 0x3c,
    INFINITY = 0x7c,
    NEG_INFINITY = 0xfc,
    NAN = ARITHMETIC_NAN_BITS,
    PI = 0x42,
    TAU = 0x46,
    E = 0x41,
    FRAC_PI_2 = 0x3e,
    SQRT_2 = 0x3e,
    LN_2 = 0x3a,
);

mod encoding {
    use super::{ARITHMETIC_NAN_BITS, E5M2, E5M2Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{B0, U0, U14, assert_type_eq};

    common::check_encoding!(E5M2, u8, f32;
        half = 0x38,
        negative_zero = 0x80,
        nan_bits = INPUT_NAN_BITS,
        nan_value_bits = 0xffa0_0000,
    );

    const fn half(value: f32) -> f32 {
        value / 2.0
    }

    const MIN_SUBNORMAL: f32 = 1.0 / 65_536.0;
    const HALF_MIN_SUBNORMAL: f32 = MIN_SUBNORMAL / 2.0;
    const OVERFLOW_MIDPOINT: f32 = 61_440.0;

    assert_type_eq!(E5M2!(half(1.0)), E5M2<B0, U14, U0>);
    assert_type_eq!(E5M2!(1.125), E5M2!(bits, 0x3c));
    assert_type_eq!(E5M2!(1.375), E5M2!(bits, 0x3e));
    assert_type_eq!(E5M2!(0.0), E5M2!(bits, 0x00));
    assert_type_eq!(E5M2!(-0.0), E5M2!(bits, 0x80));
    assert_type_eq!(E5M2!(HALF_MIN_SUBNORMAL), E5M2!(bits, 0x00));
    assert_type_eq!(E5M2!(-HALF_MIN_SUBNORMAL), E5M2!(bits, 0x80));
    assert_type_eq!(
        E5M2!(f32::from_bits(HALF_MIN_SUBNORMAL.to_bits() + 1)),
        E5M2!(bits, 0x01)
    );
    assert_type_eq!(E5M2!(3.5 * MIN_SUBNORMAL), E5M2!(bits, 0x04));
    assert_type_eq!(
        E5M2!(f32::from_bits(OVERFLOW_MIDPOINT.to_bits() - 1)),
        E5M2!(bits, 0x7b)
    );
    assert_type_eq!(E5M2!(OVERFLOW_MIDPOINT), E5M2!(bits, 0x7c));
    assert_type_eq!(E5M2!(-OVERFLOW_MIDPOINT), E5M2!(bits, 0xfc));
    assert_type_eq!(E5M2!(f32::INFINITY), E5M2!(bits, 0x7c));
    assert_type_eq!(E5M2!(f32::NEG_INFINITY), E5M2!(bits, 0xfc));
    assert_type_eq!(
        E5M2!(f32::from_bits(0xff85_4321)),
        E5M2!(bits, ARITHMETIC_NAN_BITS)
    );

    #[test]
    fn widens_finite_values_and_infinity() {
        type Subnormal = E5M2!(bits, 0x03);
        type Largest = E5M2!(bits, 0x7b);
        type NegativeInfinity = E5M2!(bits, 0xfc);

        assert_eq!(Subnormal::VALUE, 3.0 * MIN_SUBNORMAL);
        assert_eq!(Largest::VALUE, 57_344.0);
        assert_eq!(NegativeInfinity::VALUE, f32::NEG_INFINITY);
    }

    #[test]
    fn accepts_a_constant_named_saturating() {
        #[allow(non_upper_case_globals)]
        const saturating: f32 = 2.0;

        assert_type_eq!(E5M2!(saturating - 1.0), E5M2!(bits, 0x3c));
        assert_type_eq!(E5M2!(saturating,), E5M2!(2.0));
    }

    #[test]
    fn saturating_constructor_clamps_overflow() {
        assert_type_eq!(E5M2!(saturating, OVERFLOW_MIDPOINT), E5M2!(bits, 0x7b));
        assert_type_eq!(E5M2!(saturating, -OVERFLOW_MIDPOINT,), E5M2!(bits, 0xfb));
        assert_type_eq!(E5M2!(saturating, f32::INFINITY), E5M2!(bits, 0x7b));
        assert_type_eq!(E5M2!(saturating, f32::NEG_INFINITY), E5M2!(bits, 0xfb));
        assert_type_eq!(E5M2!(saturating, -HALF_MIN_SUBNORMAL), E5M2!(bits, 0x80));
        assert_type_eq!(E5M2!(saturating, 1.125), E5M2!(bits, 0x3c));
        assert_type_eq!(
            E5M2!(saturating, f32::NAN),
            E5M2!(bits, ARITHMETIC_NAN_BITS)
        );
    }
}

mod sign {
    use super::{E5M2, INPUT_NAN_BITS, common};

    common::check_sign!(E5M2, f32; INPUT_NAN_BITS, 0x7d);
}

mod comparison {
    use super::{E5M2, E5M2Ty, INPUT_NAN_BITS, common};

    common::check_comparison!(E5M2, E5M2Ty, f32; 0x04, INPUT_NAN_BITS);
}

mod addition {
    use super::{ARITHMETIC_NAN_BITS, E5M2, E5M2Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Sum, assert_type_eq};

    common::check_addition!(E5M2, E5M2Ty, f32; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    macro_rules! matches_sum_bits {
        ($left:ty, $right:ty, $bits:literal) => {
            assert_type_eq!(Sum<$left, $right>, E5M2!(bits, $bits));
            assert_type_eq!(Sum<$right, $left>, E5M2!(bits, $bits));
        };
    }

    matches_sum_bits!(E5M2!(1.0), E5M2!(0.125), 0x3c);
    matches_sum_bits!(E5M2!(1.25), E5M2!(0.125), 0x3e);
    matches_sum_bits!(E5M2!(1.0), E5M2!(bits, 0xaf), 0x3b);
    matches_sum_bits!(E5M2!(bits, 0x78), E5M2!(bits, 0x01), 0x78);
    matches_sum_bits!(E5M2!(bits, 0x7b), E5M2!(bits, 0x6c), 0x7c);
    matches_sum_bits!(E5M2!(bits, 0x04), E5M2!(bits, 0x81), 0x03);
    matches_sum_bits!(E5M2!(bits, 0x01), E5M2!(bits, 0x03), 0x04);
}

mod subtraction {
    use super::{ARITHMETIC_NAN_BITS, E5M2, E5M2Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Diff, assert_type_eq};

    common::check_subtraction!(E5M2, E5M2Ty, f32; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    assert_type_eq!(Diff<E5M2!(1.0), E5M2!(0.0625)>, E5M2!(bits, 0x3c));
    assert_type_eq!(Diff<E5M2!(1.0), E5M2!(0.078125)>, E5M2!(bits, 0x3b));
    assert_type_eq!(Diff<E5M2!(bits, 0x04), E5M2!(bits, 0x01)>, E5M2!(bits, 0x03));
    assert_type_eq!(Diff<E5M2!(bits, 0x7b), E5M2!(-4096.0)>, E5M2!(bits, 0x7c));
}

mod multiplication {
    use super::{ARITHMETIC_NAN_BITS, E5M2, E5M2Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Prod, assert_type_eq};

    common::check_multiplication!(E5M2, E5M2Ty, f32; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    macro_rules! matches_product_bits {
        ($left:ty, $right:ty, $bits:literal) => {
            assert_type_eq!(Prod<$left, $right>, E5M2!(bits, $bits));
        };
    }

    matches_product_bits!(E5M2!(0.5), E5M2!(0.5), 0x34);
    matches_product_bits!(E5M2!(bits, 0x7b), E5M2!(2.0), 0x7c);
    matches_product_bits!(E5M2!(bits, 0x04), E5M2!(0.5), 0x02);
    matches_product_bits!(E5M2!(bits, 0x01), E5M2!(bits, 0x01), 0x00);
    matches_product_bits!(E5M2!(bits, 0x01), E5M2!(0.5), 0x00);
    matches_product_bits!(E5M2!(bits, 0x81), E5M2!(0.5), 0x80);
    matches_product_bits!(E5M2!(bits, 0x03), E5M2!(0.5), 0x02);
    matches_product_bits!(E5M2!(bits, 0x03), E5M2!(1.25), 0x04);
}

mod division {
    use super::{ARITHMETIC_NAN_BITS, E5M2, E5M2Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Quot, assert_type_eq};

    common::check_division!(E5M2, E5M2Ty, f32; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    macro_rules! matches_quotient_bits {
        ($left:ty, $right:ty, $bits:literal) => {
            assert_type_eq!(Quot<$left, $right>, E5M2!(bits, $bits));
        };
    }

    matches_quotient_bits!(E5M2!(6.0), E5M2!(-2.0), 0xc2);
    matches_quotient_bits!(E5M2!(1.0), E5M2!(3.0), 0x35);
    matches_quotient_bits!(E5M2!(1.0), E5M2!(1.75), 0x39);
    matches_quotient_bits!(E5M2!(bits, 0x01), E5M2!(2.0), 0x00);
    matches_quotient_bits!(E5M2!(bits, 0x81), E5M2!(2.0), 0x80);
    matches_quotient_bits!(E5M2!(bits, 0x01), E5M2!(1.75), 0x01);
    matches_quotient_bits!(E5M2!(bits, 0x03), E5M2!(2.0), 0x02);
    matches_quotient_bits!(E5M2!(bits, 0x07), E5M2!(2.0), 0x04);
    matches_quotient_bits!(E5M2!(bits, 0x7b), E5M2!(1.0), 0x7b);
    matches_quotient_bits!(E5M2!(bits, 0xfb), E5M2!(0.875), 0xfc);
}
