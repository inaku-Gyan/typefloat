use typefloat::{F32, F32Ty};

mod common;

const INPUT_NAN_BITS: u32 = 0xff85_4321;
const ARITHMETIC_NAN_BITS: u32 = 0x7fc0_0000;

mod encoding {
    use super::{F32, F32Ty, INPUT_NAN_BITS, common};
    use typefloat::{
        E8M23, E8M23Ty,
        typenum::{B0, B1, U0, U126, U254, U8388607, assert_type_eq},
    };

    common::check_encoding!(F32, u32;
        half = 0x3f00_0000,
        negative_zero = 0x8000_0000,
        nan_bits = INPUT_NAN_BITS,
        nan_value_bits = 0xff85_4321,
    );

    const fn half(value: f32) -> f32 {
        value / 2.0
    }

    assert_type_eq!(F32!(half(1.0)), F32<B0, U126, U0>);
    assert_type_eq!(F32!(half(1.0)), F32!(bits 0x3f00_0000));
    assert_type_eq!(F32!(0.0), F32<B0, U0, U0>);
    assert_type_eq!(F32!(-0.0), F32<B1, U0, U0>);
    assert_type_eq!(F32!(f32::MAX), F32<B0, U254, U8388607>);

    #[test]
    fn reads_minimum_subnormal() {
        type Subnormal = F32!(bits 0x0000_0001);
        assert_eq!(Subnormal::VALUE.to_bits(), 1);
    }

    #[test]
    fn e8m23_names_the_same_format() {
        type Half = E8M23<B0, U126, U0>;
        assert_type_eq!(Half, F32<B0, U126, U0>);
        assert_type_eq!(Half, E8M23!(0.5));
        assert_type_eq!(Half, E8M23!(bits 0x3f00_0000));
        assert_eq!(<Half as E8M23Ty>::BITS, 0x3f00_0000);
    }
}

mod addition {
    use super::{ARITHMETIC_NAN_BITS, F32, F32Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Sum, assert_type_eq};

    common::check_addition!(F32, F32Ty; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    macro_rules! matches_native_sum {
        ($left:expr, $right:expr) => {
            assert_type_eq!(Sum<F32!($left), F32!($right)>, F32!($left + $right));
            assert_type_eq!(Sum<F32!($right), F32!($left)>, F32!($right + $left));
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

mod multiplication {
    use super::{ARITHMETIC_NAN_BITS, F32, F32Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Prod, assert_type_eq};

    common::check_multiplication!(F32, F32Ty; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    macro_rules! matches_native_product {
        ($left:expr, $right:expr) => {
            assert_type_eq!(Prod<F32!($left), F32!($right)>, F32!($left * $right));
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
