use typefloat::{
    E5M2, E5M2Ty,
    typenum::{B0, Prod, Sum, U0, U14, assert_type_eq},
};

const fn half(value: f32) -> f32 {
    value / 2.0
}

assert_type_eq!(E5M2!(half(1.0)), E5M2<B0, U14, U0>);
assert_type_eq!(E5M2!(0.5), E5M2!(bits 0x38));
assert_type_eq!(E5M2!(1.125), E5M2!(bits 0x3c));
assert_type_eq!(E5M2!(1.375), E5M2!(bits 0x3e));

const MIN_SUBNORMAL: f32 = 1.0 / 65_536.0;
const HALF_MIN_SUBNORMAL: f32 = MIN_SUBNORMAL / 2.0;
const OVERFLOW_MIDPOINT: f32 = 61_440.0;

assert_type_eq!(E5M2!(0.0), E5M2!(bits 0x00));
assert_type_eq!(E5M2!(-0.0), E5M2!(bits 0x80));
assert_type_eq!(E5M2!(HALF_MIN_SUBNORMAL), E5M2!(bits 0x00));
assert_type_eq!(E5M2!(-HALF_MIN_SUBNORMAL), E5M2!(bits 0x80));
assert_type_eq!(
    E5M2!(f32::from_bits(HALF_MIN_SUBNORMAL.to_bits() + 1)),
    E5M2!(bits 0x01)
);
assert_type_eq!(E5M2!(3.5 * MIN_SUBNORMAL), E5M2!(bits 0x04));
assert_type_eq!(
    E5M2!(f32::from_bits(OVERFLOW_MIDPOINT.to_bits() - 1)),
    E5M2!(bits 0x7b)
);
assert_type_eq!(E5M2!(OVERFLOW_MIDPOINT), E5M2!(bits 0x7c));
assert_type_eq!(E5M2!(-OVERFLOW_MIDPOINT), E5M2!(bits 0xfc));
assert_type_eq!(E5M2!(f32::INFINITY), E5M2!(bits 0x7c));
assert_type_eq!(E5M2!(f32::NEG_INFINITY), E5M2!(bits 0xfc));
assert_type_eq!(E5M2!(f32::from_bits(0xff85_4321)), E5M2!(bits 0x7e));

assert_type_eq!(Prod<E5M2!(0.5), E5M2!(0.5)>, E5M2!(bits 0x34));
assert_type_eq!(Sum<E5M2!(1.0), E5M2!(0.125)>, E5M2!(bits 0x3c));
assert_type_eq!(Sum<E5M2!(1.25), E5M2!(0.125)>, E5M2!(bits 0x3e));
assert_type_eq!(Sum<E5M2!(1.0), E5M2!(bits 0xaf)>, E5M2!(bits 0x3b));
assert_type_eq!(Sum<E5M2!(bits 0x78), E5M2!(bits 0x01)>, E5M2!(bits 0x78));
assert_type_eq!(Sum<E5M2!(bits 0x7b), E5M2!(bits 0x6c)>, E5M2!(bits 0x7c));
assert_type_eq!(Sum<E5M2!(bits 0x04), E5M2!(bits 0x81)>, E5M2!(bits 0x03));
assert_type_eq!(Prod<E5M2!(bits 0x81), E5M2!(0.5)>, E5M2!(bits 0x80));
assert_type_eq!(Prod<E5M2!(0.0), E5M2!(bits 0xfc)>, E5M2!(bits 0x7e));
assert_type_eq!(Sum<E5M2!(bits 0x7c), E5M2!(bits 0xfc)>, E5M2!(bits 0x7e));

#[test]
fn read_raw_bits_and_widened_value() {
    type NegativeZero = E5M2!(bits 0x80);
    type Subnormal = E5M2!(bits 0x03);
    type Largest = E5M2!(bits 0x7b);
    type NegativeInfinity = E5M2!(bits 0xfc);
    type NegativeNan = E5M2!(bits 0xfd);

    let raw_bits: u8 = NegativeNan::BITS;
    assert_eq!(raw_bits, 0xfd);
    assert_eq!(NegativeNan::VALUE.to_bits(), 0xffa0_0000);
    assert_eq!(NegativeZero::VALUE.to_bits(), 0x8000_0000);
    assert_eq!(Subnormal::VALUE, 3.0 * MIN_SUBNORMAL);
    assert_eq!(Largest::VALUE, 57_344.0);
    assert_eq!(NegativeInfinity::VALUE, f32::NEG_INFINITY);
}
