use core::ops::Add;
use typefloat::{
    F32, F32Ty,
    typenum::{Sum, assert_type_eq},
};

macro_rules! matches_native_sum {
    ($left:expr, $right:expr) => {
        assert_type_eq!(Sum<F32!($left), F32!($right)>, F32!($left + $right));
        assert_type_eq!(Sum<F32!($right), F32!($left)>, F32!($right + $left));
    };
}

matches_native_sum!(0.5, 0.25);
matches_native_sum!(0.1, 0.2);
matches_native_sum!(0.0, -0.0);
matches_native_sum!(-0.0, -0.0);
matches_native_sum!(-0.0, 3.0);
matches_native_sum!(1.0, -1.0);
matches_native_sum!(1.0, -f32::from_bits(0x3f7f_ffff));
matches_native_sum!(1.0, f32::from_bits(0x3380_0000));
matches_native_sum!(f32::from_bits(0x3f80_0001), f32::from_bits(0x3380_0000));
matches_native_sum!(1.0, f32::from_bits(0xb340_0000));
matches_native_sum!(1.0, f32::from_bits(0xb2ff_ffff));
matches_native_sum!(f32::MAX, f32::from_bits(1));
matches_native_sum!(f32::MAX, f32::MAX);
matches_native_sum!(f32::MIN_POSITIVE, -f32::from_bits(1));
matches_native_sum!(f32::from_bits(1), f32::from_bits(0x007f_ffff));
matches_native_sum!(f32::INFINITY, -3.0);
matches_native_sum!(f32::NEG_INFINITY, f32::NEG_INFINITY);

type ArithmeticNaN = F32!(bits 0x7fc0_0000);
assert_type_eq!(Sum<F32!(f32::INFINITY), F32!(f32::NEG_INFINITY)>, ArithmeticNaN);
assert_type_eq!(Sum<F32!(bits 0xff85_4321), F32!(-0.0)>, ArithmeticNaN);
assert_type_eq!(Sum<F32!(1.0), F32!(bits 0xff85_4321)>, ArithmeticNaN);

#[test]
fn generic_sum_reduces_to_the_expected_type() {
    fn add<L, R>(left: L, right: R) -> L::Output
    where
        L: F32Ty + Add<R, Output: F32Ty>,
        R: F32Ty,
    {
        left + right
    }

    let _: F32!(0.75) = add(<F32!(0.5)>::new(), <F32!(0.25)>::new());
}
