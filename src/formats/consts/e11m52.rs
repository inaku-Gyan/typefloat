//! Named binary64 types.
//!
//! Mathematical constants are rounded to nearest, ties to even.

#![allow(non_camel_case_types)]

use typenum::{
    B0, B1, Negate, U0, U1, U5, U6, U9, U512, U971, U1022, U1023, U1024, U4503599627370495, UInt,
};

use crate::{
    float::Format,
    formats::e11m52::{E11M52, E11M52Format},
};

type PiFraction = hex_fraction!(U9; 2 1 f b 5 4 4 4 2 d 1 8);

/// Smallest finite number.
pub type MIN = Negate<MAX>;
/// Largest finite number.
pub type MAX = E11M52<B0, UInt<U1023, B0>, U4503599627370495>;
/// Smallest positive normal number.
pub type MIN_POSITIVE = E11M52<B0, U1, U0>;
/// Smallest positive subnormal number.
pub type MIN_POSITIVE_SUBNORMAL = E11M52<B0, U0, U1>;
/// Difference between one and the next larger representable number.
pub type EPSILON = E11M52<B0, U971, U0>;

/// Positive zero.
pub type ZERO = <E11M52Format as Format>::Zero<B0>;
/// Negative zero.
pub type NEG_ZERO = <E11M52Format as Format>::Zero<B1>;
/// One.
pub type ONE = E11M52<B0, U1023, U0>;
/// Positive infinity.
pub type INFINITY = <E11M52Format as Format>::Infinity<B0>;
/// Negative infinity.
pub type NEG_INFINITY = <E11M52Format as Format>::Infinity<B1>;
/// Canonical arithmetic NaN.
pub type NAN = <E11M52Format as Format>::NaN;

/// π.
pub type PI = E11M52<B0, U1024, PiFraction>;
/// τ, equal to 2π before rounding.
pub type TAU = E11M52<B0, UInt<U512, B1>, PiFraction>;
/// Euler's number.
pub type E = E11M52<B0, U1024, hex_fraction!(U5; b f 0 a 8 b 1 4 5 7 6 9)>;
/// π divided by two.
pub type FRAC_PI_2 = E11M52<B0, U1023, PiFraction>;
/// Square root of two.
pub type SQRT_2 = E11M52<B0, U1023, hex_fraction!(U6; a 0 9 e 6 6 7 f 3 b c d)>;
/// Natural logarithm of two.
pub type LN_2 = E11M52<B0, U1022, hex_fraction!(U6; 2 e 4 2 f e f a 3 9 e f)>;
