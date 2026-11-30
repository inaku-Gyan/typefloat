use typefloat::{
    F32, F32Ty,
    typenum::{B0, B1, U0, U126, U254, U8388607, assert_type_eq},
};

const fn half(value: f32) -> f32 {
    value / 2.0
}

assert_type_eq!(F32!(half(1.0)), F32<B0, U126, U0>);
assert_type_eq!(F32!(half(1.0)), F32!(bits 0x3f00_0000));
assert_type_eq!(F32!(0.0), F32<B0, U0, U0>);
assert_type_eq!(F32!(-0.0), F32<B1, U0, U0>);
assert_type_eq!(F32!(f32::MAX), F32<B0, U254, U8388607>);

#[test]
fn raw_bits_round_trip() {
    type Subnormal = F32!(bits 0x0000_0001);
    type NegativeNan = F32!(bits 0xff85_4321);

    assert_eq!(Subnormal::VALUE.to_bits(), 1);
    assert_eq!(NegativeNan::BITS, 0xff85_4321);
    assert_eq!(NegativeNan::VALUE.to_bits(), 0xff85_4321);
}
