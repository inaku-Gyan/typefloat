use core::ops::Mul;
use typefloat::{
    F32, F32Ty,
    typenum::{Prod, assert_type_eq},
};

macro_rules! matches_native_product {
    ($left:expr, $right:expr) => {
        assert_type_eq!(Prod<F32!($left), F32!($right)>, F32!($left * $right));
    };
}

matches_native_product!(0.5, 0.5);
matches_native_product!(-2.0, -0.25);
matches_native_product!(-0.0, 3.0);
matches_native_product!(-0.0, -3.0);
matches_native_product!(f32::MAX, f32::MAX);
matches_native_product!(f32::from_bits(0x3ffe_dcbd), f32::from_bits(0x3fef_7cdb));
matches_native_product!(f32::MIN_POSITIVE, 0.5);
matches_native_product!(f32::from_bits(1), f32::from_bits(1));
matches_native_product!(f32::from_bits(1), 0.5);
matches_native_product!(-f32::from_bits(1), 0.5);
matches_native_product!(f32::from_bits(3), 0.5);
matches_native_product!(f32::from_bits(0x007f_ffff), f32::from_bits(0x3f80_0001));
matches_native_product!(f32::INFINITY, -3.0);
matches_native_product!(f32::NEG_INFINITY, f32::NEG_INFINITY);

type ArithmeticNaN = F32!(bits 0x7fc0_0000);
assert_type_eq!(Prod<F32!(0.0), F32!(f32::INFINITY)>, ArithmeticNaN);
assert_type_eq!(Prod<F32!(f32::INFINITY), F32!(-0.0)>, ArithmeticNaN);
assert_type_eq!(Prod<F32!(bits 0xff85_4321), F32!(1.0)>, ArithmeticNaN);
assert_type_eq!(Prod<F32!(1.0), F32!(bits 0xff85_4321)>, ArithmeticNaN);

#[test]
fn generic_product_reduces_to_the_expected_type() {
    fn multiply<L, R>(left: L, right: R) -> L::Output
    where
        L: F32Ty + Mul<R, Output: F32Ty>,
        R: F32Ty,
    {
        left * right
    }

    let _: F32!(0.25) = multiply(<F32!(0.5)>::new(), <F32!(0.5)>::new());
}
