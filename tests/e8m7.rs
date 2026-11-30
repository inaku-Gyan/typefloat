use typefloat::formats::e8m7::{E8M7, E8M7Ty};

mod common;

const INPUT_NAN_BITS: u16 = 0xffa1;
const ARITHMETIC_NAN_BITS: u16 = 0x7fc0;

mod encoding {
    use super::{ARITHMETIC_NAN_BITS, E8M7, E8M7Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{B0, U0, U126, assert_type_eq};

    common::check_encoding!(E8M7, u16, f32;
        half = 0x3f00,
        negative_zero = 0x8000,
        nan_bits = INPUT_NAN_BITS,
        nan_value_bits = 0xffa1_0000,
    );

    assert_type_eq!(E8M7!(0.5), E8M7<B0, U126, U0>);
    assert_type_eq!(E8M7!(f32::from_bits(0x3f80_8000)), E8M7!(bits 0x3f80));
    assert_type_eq!(E8M7!(f32::from_bits(0x3f81_8000)), E8M7!(bits 0x3f82));
    assert_type_eq!(E8M7!(f32::from_bits(0x0000_8000)), E8M7!(bits 0x0000));
    assert_type_eq!(E8M7!(f32::from_bits(0x8000_8000)), E8M7!(bits 0x8000));
    assert_type_eq!(E8M7!(f32::from_bits(0x0000_8001)), E8M7!(bits 0x0001));
    assert_type_eq!(E8M7!(f32::from_bits(0x007f_8000)), E8M7!(bits 0x0080));
    assert_type_eq!(E8M7!(f32::from_bits(0x7f7f_7fff)), E8M7!(bits 0x7f7f));
    assert_type_eq!(E8M7!(f32::from_bits(0x7f7f_8000)), E8M7!(bits 0x7f80));
    assert_type_eq!(E8M7!(f32::from_bits(0xff7f_8000)), E8M7!(bits 0xff80));
    assert_type_eq!(E8M7!(f32::NEG_INFINITY), E8M7!(bits 0xff80));
    assert_type_eq!(
        E8M7!(f32::from_bits(0xff80_0001)),
        E8M7!(bits ARITHMETIC_NAN_BITS)
    );

    #[test]
    fn widens_finite_values_and_infinity() {
        assert_eq!(<E8M7!(bits 1)>::VALUE.to_bits(), 0x0001_0000);
        assert_eq!(<E8M7!(bits 0x7f7f)>::VALUE.to_bits(), 0x7f7f_0000);
        assert_eq!(<E8M7!(bits 0xff80)>::VALUE, f32::NEG_INFINITY);
    }

    #[test]
    fn bf16_aliases_e8m7() {
        use typefloat::{BF16, BF16Ty};

        type Half = E8M7<B0, U126, U0>;
        assert_type_eq!(Half, BF16<B0, U126, U0>);
        assert_type_eq!(Half, BF16!(0.5));
        assert_type_eq!(Half, BF16!(bits 0x3f00));
        assert_eq!(<Half as BF16Ty>::BITS, 0x3f00);
    }
}

mod sign {
    use super::{E8M7, INPUT_NAN_BITS, common};

    common::check_sign!(E8M7, f32; INPUT_NAN_BITS, 0x7fa1);
}

mod addition {
    use super::{ARITHMETIC_NAN_BITS, E8M7, E8M7Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Sum, assert_type_eq};

    common::check_addition!(E8M7, E8M7Ty, f32; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    assert_type_eq!(Sum<E8M7!(1.0), E8M7!(bits 0x3b80)>, E8M7!(1.0));
    assert_type_eq!(Sum<E8M7!(bits 0x007f), E8M7!(bits 1)>, E8M7!(bits 0x0080));
}

mod subtraction {
    use super::{ARITHMETIC_NAN_BITS, E8M7, E8M7Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Diff, assert_type_eq};

    common::check_subtraction!(E8M7, E8M7Ty, f32; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    assert_type_eq!(Diff<E8M7!(1.0), E8M7!(bits 0x3b00)>, E8M7!(1.0));
    assert_type_eq!(Diff<E8M7!(1.0), E8M7!(bits 0x3b01)>, E8M7!(bits 0x3f7f));
}

mod multiplication {
    use super::{ARITHMETIC_NAN_BITS, E8M7, E8M7Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Prod, assert_type_eq};

    common::check_multiplication!(E8M7, E8M7Ty, f32; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    assert_type_eq!(Prod<E8M7!(bits 3), E8M7!(0.5)>, E8M7!(bits 2));
    assert_type_eq!(Prod<E8M7!(bits 0x7f7f), E8M7!(-2.0)>, E8M7!(bits 0xff80));
}

mod division {
    use super::{ARITHMETIC_NAN_BITS, E8M7, E8M7Ty, INPUT_NAN_BITS, common};
    use typefloat::typenum::{Quot, assert_type_eq};

    common::check_division!(E8M7, E8M7Ty, f32; INPUT_NAN_BITS, ARITHMETIC_NAN_BITS);

    assert_type_eq!(Quot<E8M7!(1.0), E8M7!(3.0)>, E8M7!(bits 0x3eab));
    assert_type_eq!(Quot<E8M7!(bits 0x8001), E8M7!(2.0)>, E8M7!(-0.0));
    assert_type_eq!(Quot<E8M7!(bits 3), E8M7!(2.0)>, E8M7!(bits 2));
}
