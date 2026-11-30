//! Named binary32 types.
//!
//! Mathematical constants are rounded to nearest, ties to even.

#![allow(non_camel_case_types)]

use typenum::{B0, B1, U0, U1, U2, U3, U4, U104, U126, U127, U128, U129};

use crate::{
    float::Format,
    formats::e8m23::{E8M23, E8M23Format},
};

type PiFraction = hex_fraction!(U4; 9 0 f d b);

/// Smallest finite number.
pub type MIN = <E8M23Format as Format>::MaxFinite<B1>;
/// Largest finite number.
pub type MAX = <E8M23Format as Format>::MaxFinite<B0>;
/// Smallest positive normal number.
pub type MIN_POSITIVE = E8M23<B0, U1, U0>;
/// Smallest positive subnormal number.
pub type MIN_POSITIVE_SUBNORMAL = E8M23<B0, U0, U1>;
/// Difference between one and the next larger representable number.
pub type EPSILON = E8M23<B0, U104, U0>;

/// Positive zero.
pub type ZERO = <E8M23Format as Format>::Zero<B0>;
/// Negative zero.
pub type NEG_ZERO = <E8M23Format as Format>::Zero<B1>;
/// One.
pub type ONE = E8M23<B0, U127, U0>;
/// Positive infinity.
pub type INFINITY = <E8M23Format as Format>::Overflow<B0>;
/// Negative infinity.
pub type NEG_INFINITY = <E8M23Format as Format>::Overflow<B1>;
/// Canonical arithmetic NaN.
pub type NAN = <E8M23Format as Format>::NaN;

/// π.
pub type PI = E8M23<B0, U128, PiFraction>;
/// τ, equal to 2π before rounding.
pub type TAU = E8M23<B0, U129, PiFraction>;
/// Euler's number.
pub type E = E8M23<B0, U128, hex_fraction!(U2; d f 8 5 4)>;
/// π divided by two.
pub type FRAC_PI_2 = E8M23<B0, U127, PiFraction>;
/// Square root of two.
pub type SQRT_2 = E8M23<B0, U127, hex_fraction!(U3; 5 0 4 f 3)>;
/// Natural logarithm of two.
pub type LN_2 = E8M23<B0, U126, hex_fraction!(U3; 1 7 2 1 8)>;
