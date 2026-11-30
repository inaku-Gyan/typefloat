//! FP8 format used to test the shared arithmetic.

use typenum::{B0, Bit, N16, P13, P17, Prod, Sum, U0, U2, U3, U4, U31, assert_type_eq};

use crate::float::{Float, Format};

struct E5M2;

impl Format for E5M2 {
    type MaxExponentField = U31;
    type FractionUnit = U4;
    type Precision = U3;
    type ExponentOffset = P17;
    type MinExponent = N16;
    type MaxExponent = P13;

    type Zero<S: Bit> = Float<Self, S, U0, U0>;
    type Infinity<S: Bit> = Float<Self, S, U31, U0>;
    type NaN = Float<Self, B0, U31, U2>;
}

type F8<S, E, F> = Float<E5M2, S, E, F>;

macro_rules! e5m2 {
    ($bits:expr) => {
        F8<
            crate::__float_bits!(bit $bits; 7),
            crate::__float_bits!(uint $bits; 6, 5, 4, 3, 2),
            crate::__float_bits!(uint $bits; 1, 0),
        >
    };
}

// E5M2 arithmetic uses the same rounding and special-value rules as binary32.
assert_type_eq!(Prod<e5m2!(0x38), e5m2!(0x38)>, e5m2!(0x34)); // 0.5 * 0.5
assert_type_eq!(Sum<e5m2!(0x3c), e5m2!(0x30)>, e5m2!(0x3c)); // Even at the midpoint.
assert_type_eq!(Sum<e5m2!(0x3d), e5m2!(0x30)>, e5m2!(0x3e)); // Odd at the midpoint.
assert_type_eq!(Sum<e5m2!(0x3c), e5m2!(0xaf)>, e5m2!(0x3b)); // One bit below the cutoff.
assert_type_eq!(Sum<e5m2!(0x78), e5m2!(0x01)>, e5m2!(0x78)); // Large exponent gap.
assert_type_eq!(Sum<e5m2!(0x7b), e5m2!(0x6c)>, e5m2!(0x7c)); // Overflow midpoint.
assert_type_eq!(Sum<e5m2!(0x04), e5m2!(0x81)>, e5m2!(0x03)); // Subnormal difference.
assert_type_eq!(Prod<e5m2!(0x81), e5m2!(0x38)>, e5m2!(0x80)); // Round to negative zero.
assert_type_eq!(Prod<e5m2!(0x00), e5m2!(0xfc)>, e5m2!(0x7e));
assert_type_eq!(Sum<e5m2!(0x7c), e5m2!(0xfc)>, e5m2!(0x7e));
