//! Type-level binary floating-point numbers for stable Rust.
//!
//! Floating-point bit patterns are represented by zero-sized types. Use [`F32!`](macro@F32)
//! or [`E5M2!`](macro@E5M2) to construct a type from a constant expression or from
//! raw bits. Addition, subtraction, multiplication, and division use the
//! standard operator traits [`core::ops::Add`], [`core::ops::Sub`],
//! [`core::ops::Mul`], and [`core::ops::Div`].
//! Negation and absolute value change the sign bit and preserve the exponent
//! and fraction, including NaN payloads. See [`typenum::Negate`] and
//! [`typenum::AbsVal`].
//!
//! The modules in [`formats`] each provide a type, constructor macro, and value
//! trait. These names are also available at the crate root. Binary16, bfloat16,
//! and binary64 also have the aliases [`F16`](type@F16), [`BF16`](type@BF16),
//! and [`F64`](type@F64).
//!
//! The IEEE 754 binary32 format is named [`E8M23`](type@E8M23) for its 8 exponent
//! bits and 23 trailing fraction bits. `F32` aliases that type, [`F32!`](macro@F32)
//! aliases [`E8M23!`](macro@E8M23), and `F32Ty` aliases [`E8M23Ty`].
//!
//! ```
//! use typefloat::{E5M2, E5M2Ty, E8M23, F32, F32Ty, typenum::{Prod, Quot, Sum, assert_type_eq}};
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
//! Binary arithmetic rounds to nearest, ties to even, and supports subnormals,
//! signed zeros and infinities. Each format documents its fixed arithmetic NaN
//! encoding.

#![no_std]

mod arithmetic;
mod float;
pub mod formats;
mod macros;

pub use self::{
    E5M10 as F16, E5M10Ty as F16Ty, E8M7 as BF16, E8M7Ty as BF16Ty, E8M23 as F32, E8M23Ty as F32Ty,
    E11M52 as F64, E11M52Ty as F64Ty,
};
// The format modules import these names with the constructors exported at the root.
pub use formats::{
    e5m2::encoding::{E5M2, E5M2Ty},
    e5m10::encoding::{E5M10, E5M10Ty},
    e8m7::encoding::{E8M7, E8M7Ty},
    e8m23::encoding::{E8M23, E8M23Ty},
    e11m52::encoding::{E11M52, E11M52Ty},
};
pub use typenum;

#[doc(hidden)]
pub mod __private {
    pub use crate::float::AppendBit;
    pub use crate::formats::{
        e5m2::encoding::e5m2_bits_from_f32, e5m10::encoding::e5m10_bits_from_f32,
        e8m7::encoding::e8m7_bits_from_f32,
    };
    pub use crate::macros::{ConstBit, ToBit};
}
