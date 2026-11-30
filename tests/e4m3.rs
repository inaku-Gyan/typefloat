use typefloat::formats::{E4M3, E4M3Ty};

mod common;

const INPUT_NAN_BITS: u8 = 0xff;
const ARITHMETIC_NAN_BITS: u8 = 0x7f;

common::check_constants!(e4m3, E4M3Ty;
    MIN = 0xfe,
    MAX = 0x7e,
    MIN_POSITIVE = 0x08,
    MIN_POSITIVE_SUBNORMAL = 0x01,
    EPSILON = 0x20,
    ZERO = 0x00,
    NEG_ZERO = 0x80,
    ONE = 0x38,
    NAN = ARITHMETIC_NAN_BITS,
    PI = 0x45,
    TAU = 0x4d,
    E = 0x43,
    FRAC_PI_2 = 0x3d,
    SQRT_2 = 0x3b,
    LN_2 = 0x33,
);

mod encoding {
    use super::{ARITHMETIC_NAN_BITS, E4M3, E4M3Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{B0, U0, U6, assert_type_eq};

    common::check_encoding!(E4M3, u8, f32;
        half = 0x30,
        negative_zero = 0x80,
        nan_bits = INPUT_NAN_BITS,
        nan_value_bits = 0xfff0_0000,
    );

    const MIN_SUBNORMAL: f32 = 1.0 / 512.0;
    const HALF_MIN_SUBNORMAL: f32 = MIN_SUBNORMAL / 2.0;
    const OVERFLOW_MIDPOINT: f32 = 464.0;
    const ABOVE_OVERFLOW_MIDPOINT: f32 = f32::from_bits(OVERFLOW_MIDPOINT.to_bits() + 1);

    assert_type_eq!(E4M3!(1.0 / 2.0), E4M3<B0, U6, U0>);
    assert_type_eq!(E4M3!(1.0625), E4M3!(bits, 0x38));
    assert_type_eq!(E4M3!(1.1875), E4M3!(bits, 0x3a));
    assert_type_eq!(E4M3!(HALF_MIN_SUBNORMAL), E4M3!(bits, 0x00));
    assert_type_eq!(E4M3!(-HALF_MIN_SUBNORMAL), E4M3!(bits, 0x80));
    assert_type_eq!(
        E4M3!(f32::from_bits(HALF_MIN_SUBNORMAL.to_bits() + 1)),
        E4M3!(bits, 0x01)
    );
    assert_type_eq!(E4M3!(7.5 * MIN_SUBNORMAL), E4M3!(bits, 0x08));
    assert_type_eq!(E4M3!(256.0), E4M3!(bits, 0x78));
    assert_type_eq!(E4M3!(OVERFLOW_MIDPOINT), E4M3!(bits, 0x7e));
    assert_type_eq!(E4M3!(-OVERFLOW_MIDPOINT), E4M3!(bits, 0xfe));
    assert_type_eq!(
        E4M3!(ABOVE_OVERFLOW_MIDPOINT),
        E4M3!(bits, ARITHMETIC_NAN_BITS)
    );
    assert_type_eq!(
        E4M3!(-ABOVE_OVERFLOW_MIDPOINT),
        E4M3!(bits, ARITHMETIC_NAN_BITS)
    );
    assert_type_eq!(E4M3!(f32::NEG_INFINITY), E4M3!(bits, ARITHMETIC_NAN_BITS));
    assert_type_eq!(
        E4M3!(f32::from_bits(0xff85_4321)),
        E4M3!(bits, ARITHMETIC_NAN_BITS)
    );

    #[test]
    fn widens_subnormals_and_highest_exponent() {
        assert_eq!(<E4M3!(bits, 0x07)>::VALUE, 7.0 * MIN_SUBNORMAL);
        for (value, expected) in [
            (<E4M3!(bits, 0x78)>::VALUE, 256.0),
            (<E4M3!(bits, 0x79)>::VALUE, 288.0),
            (<E4M3!(bits, 0x7a)>::VALUE, 320.0),
            (<E4M3!(bits, 0x7b)>::VALUE, 352.0),
            (<E4M3!(bits, 0x7c)>::VALUE, 384.0),
            (<E4M3!(bits, 0x7d)>::VALUE, 416.0),
            (<E4M3!(bits, 0x7e)>::VALUE, 448.0),
            (<E4M3!(bits, 0xfe)>::VALUE, -448.0),
        ] {
            assert_eq!(value, expected);
        }
        assert_eq!(<E4M3!(bits, 0x7f)>::VALUE.to_bits(), 0x7ff0_0000);
    }

    #[test]
    fn accepts_a_constant_named_saturating() {
        #[allow(non_upper_case_globals)]
        const saturating: f32 = 2.0;

        assert_type_eq!(E4M3!(saturating - 1.0), E4M3!(bits, 0x38));
        assert_type_eq!(E4M3!(saturating,), E4M3!(2.0));
    }

    #[test]
    fn saturating_constructor_clamps_overflow() {
        assert_type_eq!(E4M3!(saturating, OVERFLOW_MIDPOINT), E4M3!(bits, 0x7e));
        assert_type_eq!(
            E4M3!(saturating, ABOVE_OVERFLOW_MIDPOINT),
            E4M3!(bits, 0x7e)
        );
        assert_type_eq!(
            E4M3!(saturating, -ABOVE_OVERFLOW_MIDPOINT,),
            E4M3!(bits, 0xfe)
        );
        assert_type_eq!(E4M3!(saturating, f32::NEG_INFINITY), E4M3!(bits, 0xfe));
        assert_type_eq!(E4M3!(saturating, -HALF_MIN_SUBNORMAL), E4M3!(bits, 0x80));
        assert_type_eq!(E4M3!(saturating, 1.0625), E4M3!(bits, 0x38));
        assert_type_eq!(
            E4M3!(saturating, f32::NAN),
            E4M3!(bits, ARITHMETIC_NAN_BITS)
        );
    }
}

mod sign {
    use super::{E4M3, INPUT_NAN_BITS, common};

    common::check_sign!(E4M3; INPUT_NAN_BITS, 0x7f);
}

mod comparison {
    use super::{E4M3, INPUT_NAN_BITS, common};
    use typefloat::cmp::{Less, PartialCompare};
    use typefloat::typenum::assert_type_eq;

    common::check_comparison!(E4M3, E4M3Ty; 0x08, INPUT_NAN_BITS);

    assert_type_eq!(PartialCompare<E4M3!(bits, 0x77), E4M3!(bits, 0x78)>, Less);
    assert_type_eq!(PartialCompare<E4M3!(bits, 0x7d), E4M3!(bits, 0x7e)>, Less);
    assert_type_eq!(PartialCompare<E4M3!(bits, 0xfe), E4M3!(bits, 0xfd)>, Less);
}

mod addition {
    use super::{ARITHMETIC_NAN_BITS, E4M3, E4M3Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Sum, assert_type_eq};

    common::check_addition!(E4M3, E4M3Ty; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    type Max = E4M3!(bits, 0x7e);
    type Nan = E4M3!(bits, ARITHMETIC_NAN_BITS);
    assert_type_eq!(Sum<E4M3!(bits, 0x07), E4M3!(bits, 0x01)>, E4M3!(bits, 0x08));
    assert_type_eq!(Sum<E4M3!(bits, 0x77), E4M3!(16.0)>, E4M3!(bits, 0x78));
    assert_type_eq!(Sum<Max, E4M3!(16.0)>, Max);
    assert_type_eq!(Sum<Max, E4M3!(32.0)>, Nan);
    assert_type_eq!(Sum<E4M3!(bits, 0xfe), E4M3!(-64.0)>, Nan);
}

mod subtraction {
    use super::{ARITHMETIC_NAN_BITS, E4M3, E4M3Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Diff, assert_type_eq};

    common::check_subtraction!(E4M3, E4M3Ty; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    type Max = E4M3!(bits, 0x7e);
    assert_type_eq!(Diff<E4M3!(bits, 0x08), E4M3!(bits, 0x01)>, E4M3!(bits, 0x07));
    assert_type_eq!(Diff<Max, E4M3!(-16.0)>, Max);
    assert_type_eq!(Diff<Max, E4M3!(-32.0)>, E4M3!(bits, ARITHMETIC_NAN_BITS));
}

mod multiplication {
    use super::{ARITHMETIC_NAN_BITS, E4M3, E4M3Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Prod, assert_type_eq};

    common::check_multiplication!(E4M3, E4M3Ty; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    assert_type_eq!(Prod<E4M3!(64.0), E4M3!(7.0)>, E4M3!(bits, 0x7e));
    assert_type_eq!(
        Prod<E4M3!(bits, 0x78), E4M3!(1.875)>,
        E4M3!(bits, ARITHMETIC_NAN_BITS)
    );
    assert_type_eq!(Prod<E4M3!(bits, 0x81), E4M3!(0.5)>, E4M3!(bits, 0x80));
}

mod division {
    use super::{ARITHMETIC_NAN_BITS, E4M3, E4M3Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Quot, assert_type_eq};

    common::check_division!(E4M3, E4M3Ty; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    type Max = E4M3!(bits, 0x7e);
    type Nan = E4M3!(bits, ARITHMETIC_NAN_BITS);
    assert_type_eq!(Quot<E4M3!(1.0), E4M3!(3.0)>, E4M3!(bits, 0x2b));
    assert_type_eq!(Quot<E4M3!(bits, 0x01), E4M3!(-2.0)>, E4M3!(bits, 0x80));
    assert_type_eq!(Quot<Max, E4M3!(1.0)>, Max);
    assert_type_eq!(Quot<Max, E4M3!(0.9375)>, Nan);
    assert_type_eq!(Quot<E4M3!(1.0), E4M3!(0.0)>, Nan);
    assert_type_eq!(Quot<E4M3!(-1.0), E4M3!(-0.0)>, Nan);
}
