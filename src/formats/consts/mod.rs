//! Type-level constants for each floating-point format.
//!
//! Available with the `consts` feature, which is enabled by default.
//!
//! ```
//! use typefloat::F32Ty;
//! use typefloat::formats::consts::e8m23::{PI, TAU};
//! use typefloat::typenum::{Sum, assert_type_eq};
//!
//! type FullTurn = Sum<PI, PI>;
//! assert_type_eq!(FullTurn, TAU);
//! assert_eq!(FullTurn::VALUE, core::f32::consts::TAU);
//! ```

// Append hexadecimal digits to a nonzero typenum prefix. The result uses
// canonical UInt fields directly, keeping named constants cheap to compile.
macro_rules! hex_fraction {
    ($prefix:ty;) => { $prefix };
    ($prefix:ty; $digit:tt $($digits:tt)*) => {
        hex_fraction!(hex_fraction!(@digit $prefix; $digit); $($digits)*)
    };
    (@bits $prefix:ty; $a:ident $b:ident $c:ident $d:ident) => {
        $crate::typenum::UInt<
            $crate::typenum::UInt<
                $crate::typenum::UInt<
                    $crate::typenum::UInt<$prefix, $crate::typenum::$a>,
                    $crate::typenum::$b,
                >,
                $crate::typenum::$c,
            >,
            $crate::typenum::$d,
        >
    };
    (@digit $prefix:ty; 0) => { hex_fraction!(@bits $prefix; B0 B0 B0 B0) };
    (@digit $prefix:ty; 1) => { hex_fraction!(@bits $prefix; B0 B0 B0 B1) };
    (@digit $prefix:ty; 2) => { hex_fraction!(@bits $prefix; B0 B0 B1 B0) };
    (@digit $prefix:ty; 3) => { hex_fraction!(@bits $prefix; B0 B0 B1 B1) };
    (@digit $prefix:ty; 4) => { hex_fraction!(@bits $prefix; B0 B1 B0 B0) };
    (@digit $prefix:ty; 5) => { hex_fraction!(@bits $prefix; B0 B1 B0 B1) };
    (@digit $prefix:ty; 6) => { hex_fraction!(@bits $prefix; B0 B1 B1 B0) };
    (@digit $prefix:ty; 7) => { hex_fraction!(@bits $prefix; B0 B1 B1 B1) };
    (@digit $prefix:ty; 8) => { hex_fraction!(@bits $prefix; B1 B0 B0 B0) };
    (@digit $prefix:ty; 9) => { hex_fraction!(@bits $prefix; B1 B0 B0 B1) };
    (@digit $prefix:ty; a) => { hex_fraction!(@bits $prefix; B1 B0 B1 B0) };
    (@digit $prefix:ty; b) => { hex_fraction!(@bits $prefix; B1 B0 B1 B1) };
    (@digit $prefix:ty; c) => { hex_fraction!(@bits $prefix; B1 B1 B0 B0) };
    (@digit $prefix:ty; d) => { hex_fraction!(@bits $prefix; B1 B1 B0 B1) };
    (@digit $prefix:ty; e) => { hex_fraction!(@bits $prefix; B1 B1 B1 B0) };
    (@digit $prefix:ty; f) => { hex_fraction!(@bits $prefix; B1 B1 B1 B1) };
}

pub mod e11m52;
pub mod e5m10;
pub mod e5m2;
pub mod e8m23;
pub mod e8m7;
