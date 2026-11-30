//! Type-level binary floating-point numbers for stable Rust.
//!
//! Floating-point bit patterns are represented by zero-sized types. Use [`F32!`](macro@F32)
//! or [`E5M2!`](macro@E5M2) to construct a type from a constant expression or from
//! raw bits. Addition and multiplication compute canonical result types with
//! [`core::ops::Add`] and [`core::ops::Mul`].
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
//! zeros and infinities. Arithmetic NaNs use `0x7fc0_0000` for binary32 and
//! `0x7e` for E5M2.

#![no_std]

mod arithmetic;
mod float;
mod formats;
mod macros;

pub use formats::{E5M2, E5M2Ty, F32, F32Ty};
pub use typenum;

#[doc(hidden)]
pub mod __private {
    pub use crate::formats::e5m2_bits_from_f32;
    pub use crate::macros::{AppendBit, ConstBit, ToBit};
}
