//! Named E4M3 types.
//!
//! Mathematical constants are rounded to nearest, ties to even.

#![allow(non_camel_case_types)]

use typenum::{B0, B1, U0, U1, U3, U4, U5, U6, U7, U8, U9};

use crate::{
    float::Format,
    formats::e4m3::{E4M3, E4M3Format},
};

/// Smallest finite number.
pub type MIN = <E4M3Format as Format>::MaxFinite<B1>;
/// Largest finite number.
pub type MAX = <E4M3Format as Format>::MaxFinite<B0>;
/// Smallest positive normal number.
pub type MIN_POSITIVE = E4M3<B0, U1, U0>;
/// Smallest positive subnormal number.
pub type MIN_POSITIVE_SUBNORMAL = E4M3<B0, U0, U1>;
/// Difference between one and the next larger representable number.
pub type EPSILON = E4M3<B0, U4, U0>;

/// Positive zero.
pub type ZERO = <E4M3Format as Format>::Zero<B0>;
/// Negative zero.
pub type NEG_ZERO = <E4M3Format as Format>::Zero<B1>;
/// One.
pub type ONE = E4M3<B0, U7, U0>;
/// Canonical arithmetic NaN.
pub type NAN = <E4M3Format as Format>::NaN;

/// π.
pub type PI = E4M3<B0, U8, U5>;
/// τ, equal to 2π before rounding.
pub type TAU = E4M3<B0, U9, U5>;
/// Euler's number.
pub type E = E4M3<B0, U8, U3>;
/// π divided by two.
pub type FRAC_PI_2 = E4M3<B0, U7, U5>;
/// Square root of two.
pub type SQRT_2 = E4M3<B0, U7, U3>;
/// Natural logarithm of two.
pub type LN_2 = E4M3<B0, U6, U3>;
