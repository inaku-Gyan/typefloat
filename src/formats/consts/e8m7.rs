//! Named bfloat16 types.
//!
//! Mathematical constants are rounded to nearest, ties to even.

#![allow(non_camel_case_types)]

use typenum::{B0, B1, U0, U1, U46, U49, U53, U73, U120, U126, U127, U128, U129};

use crate::{
    float::Format,
    formats::e8m7::{E8M7, E8M7Format},
};

/// Smallest finite number.
pub type MIN = <E8M7Format as Format>::MaxFinite<B1>;
/// Largest finite number.
pub type MAX = <E8M7Format as Format>::MaxFinite<B0>;
/// Smallest positive normal number.
pub type MIN_POSITIVE = E8M7<B0, U1, U0>;
/// Smallest positive subnormal number.
pub type MIN_POSITIVE_SUBNORMAL = E8M7<B0, U0, U1>;
/// Difference between one and the next larger representable number.
pub type EPSILON = E8M7<B0, U120, U0>;

/// Positive zero.
pub type ZERO = <E8M7Format as Format>::Zero<B0>;
/// Negative zero.
pub type NEG_ZERO = <E8M7Format as Format>::Zero<B1>;
/// One.
pub type ONE = E8M7<B0, U127, U0>;
/// Positive infinity.
pub type INFINITY = <E8M7Format as Format>::Overflow<B0>;
/// Negative infinity.
pub type NEG_INFINITY = <E8M7Format as Format>::Overflow<B1>;
/// Canonical arithmetic NaN.
pub type NAN = <E8M7Format as Format>::NaN;

/// π.
pub type PI = E8M7<B0, U128, U73>;
/// τ, equal to 2π before rounding.
pub type TAU = E8M7<B0, U129, U73>;
/// Euler's number.
pub type E = E8M7<B0, U128, U46>;
/// π divided by two.
pub type FRAC_PI_2 = E8M7<B0, U127, U73>;
/// Square root of two.
pub type SQRT_2 = E8M7<B0, U127, U53>;
/// Natural logarithm of two.
pub type LN_2 = E8M7<B0, U126, U49>;
