//! Type-level binary floating-point numbers for stable Rust.
//!
//! Floating-point bit patterns are represented by zero-sized types. Use [`F32!`](macro@F32)
//! to construct a type from a constant expression or from raw bits. Addition and
//! multiplication compute canonical result types with [`core::ops::Add`] and
//! [`core::ops::Mul`].
//!
//! ```
//! use typefloat::{F32, F32Ty, typenum::{Prod, Sum, assert_type_eq}};
//!
//! type Half = F32!(1.0 / 2.0);
//! type Quarter = Prod<Half, Half>;
//! assert_type_eq!(Half, F32!(bits 0x3f00_0000));
//! assert_type_eq!(Quarter, F32!(0.25));
//! assert_type_eq!(Sum<Quarter, Half>, F32!(0.75));
//! assert_eq!(Quarter::VALUE, 0.25);
//! ```
//!
//! Arithmetic rounds to nearest, ties to even, and supports subnormals, signed
//! zeros and infinities. Arithmetic NaNs use the bit pattern `0x7fc0_0000`.

#![no_std]

mod arithmetic;
#[cfg(test)]
mod e5m2;
mod f32;
mod float;
mod macros;

pub use f32::{F32, F32Ty};
pub use typenum;

#[doc(hidden)]
pub use macros::__private;
