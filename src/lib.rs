//! Type-level binary floating-point numbers for stable Rust.
//!
//! Floating-point bit patterns are represented by zero-sized types. Use
//! [`F32!`](macro@F32) or [`E5M2!`](macro@formats::E5M2) to construct a type
//! from a constant expression or raw bits. Addition, subtraction,
//! multiplication, and division use the standard operator traits
//! [`core::ops::Add`], [`core::ops::Sub`], [`core::ops::Mul`], and
//! [`core::ops::Div`]. Use [`Sum`], [`Diff`], [`Prod`], and [`Quot`] for the
//! resulting types.
//! Negation and absolute value change the sign bit and preserve the exponent
//! and fraction, including NaN payloads. See [`Negate`] and [`AbsVal`].
//! Use [`cmp::PartialCompare`] for type-level comparison within a format.
//! Use [`cast::Cast`] to convert a type to another format.
//!
//! [`formats`] provides a type, constructor macro, and value trait for each
//! format. Binary16, bfloat16, binary32, and binary64 have the crate-root aliases
//! [`F16`](type@F16), [`BF16`](type@BF16), [`F32`](type@F32), and [`F64`](type@F64)
//! for their types, macros, and value traits.
//!
//! The IEEE 754 binary32 format is named [`E8M23`](type@formats::E8M23)
//! for its 8 exponent bits and 23 trailing fraction bits. `F32` aliases that
//! type, [`F32!`](macro@F32) aliases [`E8M23!`](macro@formats::E8M23), and
//! `F32Ty` aliases [`E8M23Ty`](formats::E8M23Ty).
//!
//! ```
//! use typefloat::formats::{E5M2, E5M2Ty, E8M23};
//! use typefloat::typenum::assert_type_eq;
//! use typefloat::{F32, F32Ty, Prod, Quot, Sum};
//!
//! type F32Half = F32!(1.0 / 2.0);
//! assert_type_eq!(F32Half, E8M23!(0.5));
//! type F32Quarter = Prod<F32Half, F32Half>;
//! assert_type_eq!(Sum<F32Quarter, F32Half>, F32!(0.75));
//! assert_type_eq!(Quot<F32Quarter, F32Half>, F32Half);
//! assert_eq!(F32Quarter::VALUE, 0.25);
//!
//! type E5M2Half = E5M2!(1.0 / 2.0);
//! type E5M2Quarter = Prod<E5M2Half, E5M2Half>;
//! assert_type_eq!(Sum<E5M2Quarter, E5M2Half>, E5M2!(0.75));
//! assert_type_eq!(Quot<E5M2Quarter, E5M2Half>, E5M2Half);
//! assert_eq!(E5M2Quarter::VALUE, 0.25);
//! ```
//!
//! The `consts` feature, enabled by default, provides type aliases for finite
//! endpoints, special values, and common mathematical constants in
//! `formats::consts`.
//!
//! Binary arithmetic rounds to nearest, ties to even, and supports subnormals
//! and signed zeros. Overflow produces signed infinity for formats that
//! represent it and the canonical NaN for [`formats::E4M3`](type@formats::E4M3).

#![no_std]

mod arithmetic;
pub mod cast;
pub mod cmp;
mod float;
pub mod formats;
mod macros;

pub use formats::{
    E5M10 as F16, E5M10Ty as F16Ty, E8M7 as BF16, E8M7Ty as BF16Ty, E8M23 as F32, E8M23Ty as F32Ty,
    E11M52 as F64, E11M52Ty as F64Ty,
};
pub use formats::{
    E5M10Format as F16Format, E8M7Format as BF16Format, E8M23Format as F32Format,
    E11M52Format as F64Format,
};
pub use typenum;
#[doc(inline)]
pub use typenum::{AbsVal, Diff, Negate, Prod, Quot, Sum};

#[doc(hidden)]
pub mod __private {
    pub use crate::float::AppendBit;
    pub use crate::formats::{
        e4m3::e4m3_bits_from_f32, e5m2::e5m2_bits_from_f32, e5m10::e5m10_bits_from_f32,
        e8m7::e8m7_bits_from_f32,
    };
    pub use crate::macros::{AppendNibble, ConstBit, ToBit};
}
