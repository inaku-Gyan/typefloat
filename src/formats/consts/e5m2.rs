//! Named E5M2 types.
//!
//! Mathematical constants are rounded to nearest, ties to even.

#![allow(non_camel_case_types)]

use typenum::{B0, B1, U0, U1, U2, U13, U14, U15, U16, U17};

use crate::{
    float::Format,
    formats::e5m2::{E5M2, E5M2Format},
};

/// Smallest finite number.
pub type MIN = <E5M2Format as Format>::MaxFinite<B1>;
/// Largest finite number.
pub type MAX = <E5M2Format as Format>::MaxFinite<B0>;
/// Smallest positive normal number.
pub type MIN_POSITIVE = E5M2<B0, U1, U0>;
/// Smallest positive subnormal number.
pub type MIN_POSITIVE_SUBNORMAL = E5M2<B0, U0, U1>;
/// Difference between one and the next larger representable number.
pub type EPSILON = E5M2<B0, U13, U0>;

/// Positive zero.
pub type ZERO = <E5M2Format as Format>::Zero<B0>;
/// Negative zero.
pub type NEG_ZERO = <E5M2Format as Format>::Zero<B1>;
/// One.
pub type ONE = E5M2<B0, U15, U0>;
/// Positive infinity.
pub type INFINITY = <E5M2Format as Format>::Overflow<B0>;
/// Negative infinity.
pub type NEG_INFINITY = <E5M2Format as Format>::Overflow<B1>;
/// Canonical arithmetic NaN.
pub type NAN = <E5M2Format as Format>::NaN;

/// π.
pub type PI = E5M2<B0, U16, U2>;
/// τ, equal to 2π before rounding.
pub type TAU = E5M2<B0, U17, U2>;
/// Euler's number.
pub type E = E5M2<B0, U16, U1>;
/// π divided by two.
pub type FRAC_PI_2 = E5M2<B0, U15, U2>;
/// Square root of two.
pub type SQRT_2 = E5M2<B0, U15, U2>;
/// Natural logarithm of two.
pub type LN_2 = E5M2<B0, U14, U2>;
