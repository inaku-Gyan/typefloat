//! Named binary16 types.
//!
//! Mathematical constants are rounded to nearest, ties to even.

#![allow(non_camel_case_types)]

use typenum::{B0, B1, U0, U1, U5, U14, U15, U16, U17, U368, U396, U424, U584};

use crate::{
    float::Format,
    formats::e5m10::{E5M10, E5M10Format},
};

/// Smallest finite number.
pub type MIN = <E5M10Format as Format>::MaxFinite<B1>;
/// Largest finite number.
pub type MAX = <E5M10Format as Format>::MaxFinite<B0>;
/// Smallest positive normal number.
pub type MIN_POSITIVE = E5M10<B0, U1, U0>;
/// Smallest positive subnormal number.
pub type MIN_POSITIVE_SUBNORMAL = E5M10<B0, U0, U1>;
/// Difference between one and the next larger representable number.
pub type EPSILON = E5M10<B0, U5, U0>;

/// Positive zero.
pub type ZERO = <E5M10Format as Format>::Zero<B0>;
/// Negative zero.
pub type NEG_ZERO = <E5M10Format as Format>::Zero<B1>;
/// One.
pub type ONE = E5M10<B0, U15, U0>;
/// Positive infinity.
pub type INFINITY = <E5M10Format as Format>::Overflow<B0>;
/// Negative infinity.
pub type NEG_INFINITY = <E5M10Format as Format>::Overflow<B1>;
/// Canonical arithmetic NaN.
pub type NAN = <E5M10Format as Format>::NaN;

/// π.
pub type PI = E5M10<B0, U16, U584>;
/// τ, equal to 2π before rounding.
pub type TAU = E5M10<B0, U17, U584>;
/// Euler's number.
pub type E = E5M10<B0, U16, U368>;
/// π divided by two.
pub type FRAC_PI_2 = E5M10<B0, U15, U584>;
/// Square root of two.
pub type SQRT_2 = E5M10<B0, U15, U424>;
/// Natural logarithm of two.
pub type LN_2 = E5M10<B0, U14, U396>;
