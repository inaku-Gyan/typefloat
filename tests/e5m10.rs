use typefloat::formats::{E5M10, E5M10Ty};

mod common;

const INPUT_NAN_BITS: u16 = 0xfcab;
const ARITHMETIC_NAN_BITS: u16 = 0x7e00;

common::check_constants!(e5m10, E5M10Ty;
    MIN = 0xfbff,
    MAX = 0x7bff,
    MIN_POSITIVE = 0x0400,
    MIN_POSITIVE_SUBNORMAL = 0x0001,
    EPSILON = 0x1400,
    ZERO = 0x0000,
    NEG_ZERO = 0x8000,
    ONE = 0x3c00,
    INFINITY = 0x7c00,
    NEG_INFINITY = 0xfc00,
    NAN = ARITHMETIC_NAN_BITS,
    PI = 0x4248,
    TAU = 0x4648,
    E = 0x4170,
    FRAC_PI_2 = 0x3e48,
    SQRT_2 = 0x3da8,
    LN_2 = 0x398c,
);

mod encoding {
    use super::{ARITHMETIC_NAN_BITS, E5M10, E5M10Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{B0, U0, U14, assert_type_eq};

    common::check_encoding!(E5M10, u16, f32;
        half = 0x3800,
        negative_zero = 0x8000,
        nan_bits = INPUT_NAN_BITS,
        nan_value_bits = 0xff95_6000,
    );

    const MIN_SUBNORMAL: f32 = 1.0 / 16_777_216.0;
    const HALF_MIN_SUBNORMAL: f32 = MIN_SUBNORMAL / 2.0;
    const OVERFLOW_MIDPOINT: f32 = 65_520.0;

    assert_type_eq!(E5M10!(0.5), E5M10<B0, U14, U0>);
    assert_type_eq!(E5M10!(1.0 + 1.0 / 2048.0), E5M10!(bits, 0x3c00));
    assert_type_eq!(E5M10!(1.0 + 3.0 / 2048.0), E5M10!(bits, 0x3c02));
    assert_type_eq!(E5M10!(HALF_MIN_SUBNORMAL), E5M10!(bits, 0x0000));
    assert_type_eq!(E5M10!(-HALF_MIN_SUBNORMAL), E5M10!(bits, 0x8000));
    assert_type_eq!(
        E5M10!(f32::from_bits(HALF_MIN_SUBNORMAL.to_bits() + 1)),
        E5M10!(bits, 0x0001)
    );
    assert_type_eq!(E5M10!(1023.5 * MIN_SUBNORMAL), E5M10!(bits, 0x0400));
    assert_type_eq!(
        E5M10!(f32::from_bits(OVERFLOW_MIDPOINT.to_bits() - 1)),
        E5M10!(bits, 0x7bff)
    );
    assert_type_eq!(E5M10!(OVERFLOW_MIDPOINT), E5M10!(bits, 0x7c00));
    assert_type_eq!(E5M10!(-OVERFLOW_MIDPOINT), E5M10!(bits, 0xfc00));
    assert_type_eq!(E5M10!(f32::NEG_INFINITY), E5M10!(bits, 0xfc00));
    assert_type_eq!(
        E5M10!(f32::from_bits(0xff85_4321)),
        E5M10!(bits, ARITHMETIC_NAN_BITS)
    );

    #[test]
    fn widens_finite_values_and_infinity() {
        assert_eq!(<E5M10!(bits, 0x03ff)>::VALUE, 1023.0 * MIN_SUBNORMAL);
        assert_eq!(<E5M10!(bits, 0x7bff)>::VALUE, 65_504.0);
        assert_eq!(<E5M10!(bits, 0xfc00)>::VALUE, f32::NEG_INFINITY);
    }

    #[test]
    fn f16_aliases_e5m10() {
        use typefloat::{F16, F16Ty};

        type Half = E5M10<B0, U14, U0>;
        assert_type_eq!(Half, F16<B0, U14, U0>);
        assert_type_eq!(Half, F16!(0.5));
        assert_type_eq!(Half, F16!(bits, 0x3800));
        assert_eq!(<Half as F16Ty>::BITS, 0x3800);
    }
}

mod sign {
    use super::{E5M10, INPUT_NAN_BITS, common};

    common::check_sign!(E5M10, f32; INPUT_NAN_BITS, 0x7cab);
}

mod comparison {
    use super::{E5M10, E5M10Ty, INPUT_NAN_BITS, common};

    common::check_comparison!(E5M10, E5M10Ty, f32; 0x0400, INPUT_NAN_BITS);
}

mod addition {
    use super::{ARITHMETIC_NAN_BITS, E5M10, E5M10Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Sum, assert_type_eq};

    common::check_addition!(E5M10, E5M10Ty, f32; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    assert_type_eq!(Sum<E5M10!(1.0), E5M10!(bits, 0x1000)>, E5M10!(1.0));
    assert_type_eq!(Sum<E5M10!(bits, 0x03ff), E5M10!(bits, 1)>, E5M10!(bits, 0x0400));
}

mod subtraction {
    use super::{ARITHMETIC_NAN_BITS, E5M10, E5M10Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Diff, assert_type_eq};

    common::check_subtraction!(E5M10, E5M10Ty, f32; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    assert_type_eq!(Diff<E5M10!(1.0), E5M10!(bits, 0x0c00)>, E5M10!(1.0));
    assert_type_eq!(Diff<E5M10!(1.0), E5M10!(bits, 0x0c01)>, E5M10!(bits, 0x3bff));
}

mod multiplication {
    use super::{ARITHMETIC_NAN_BITS, E5M10, E5M10Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Prod, assert_type_eq};

    common::check_multiplication!(E5M10, E5M10Ty, f32; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    assert_type_eq!(Prod<E5M10!(bits, 3), E5M10!(0.5)>, E5M10!(bits, 2));
    assert_type_eq!(Prod<E5M10!(bits, 0x7bff), E5M10!(-2.0)>, E5M10!(bits, 0xfc00));
}

mod division {
    use super::{ARITHMETIC_NAN_BITS, E5M10, E5M10Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Quot, assert_type_eq};

    common::check_division!(E5M10, E5M10Ty, f32; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    assert_type_eq!(Quot<E5M10!(1.0), E5M10!(3.0)>, E5M10!(bits, 0x3555));
    assert_type_eq!(Quot<E5M10!(bits, 0x8001), E5M10!(2.0)>, E5M10!(-0.0));
    assert_type_eq!(Quot<E5M10!(bits, 3), E5M10!(2.0)>, E5M10!(bits, 2));
}
