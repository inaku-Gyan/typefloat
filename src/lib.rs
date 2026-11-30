//! Type-level binary floating-point numbers for stable Rust.
//!
//! Floating-point bit patterns are represented by zero-sized types. Use [`F32!`](macro@F32)
//! to construct a type from a constant expression or from raw bits.
//!
//! ```
//! use typefloat::{F32, F32Ty, typenum::assert_type_eq};
//!
//! type Half = F32!(1.0 / 2.0);
//! assert_type_eq!(Half, F32!(bits 0x3f00_0000));
//! assert_eq!(Half::VALUE, 0.5);
//! ```

#![no_std]

mod float;
mod macros;

pub use float::{F32, F32Ty};
pub use typenum;

#[doc(hidden)]
pub use macros::__private;
