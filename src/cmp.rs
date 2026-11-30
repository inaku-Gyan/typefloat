//! Type-level numerical comparison within a floating-point format.
//!
//! Negative and positive zero compare as equal. Negative and positive infinity
//! bound the finite values. Any comparison involving NaN is [`Unordered`].
//!
//! The [`typenum`] aliases [`Le`](typenum::Le), [`LeEq`](typenum::LeEq),
//! [`Gr`](typenum::Gr), [`GrEq`](typenum::GrEq), [`Eq`](typenum::Eq), and
//! [`NotEq`](typenum::NotEq) evaluate the corresponding relations as
//! [`B0`](typenum::B0) or [`B1`](typenum::B1). For an unordered pair,
//! `NotEq` is `B1` and the other relations are `B0`.
//!
//! ```
//! use typefloat::F32;
//! use typefloat::cmp::{PartialCompare, Unordered};
//! use typefloat::typenum::{B1, Eq, Less, assert_type_eq};
//!
//! assert_type_eq!(PartialCompare<F32!(1.0), F32!(2.0)>, Less);
//! assert_type_eq!(PartialCompare<F32!(f32::NAN), F32!(1.0)>, Unordered);
//! assert_type_eq!(Eq<F32!(-0.0), F32!(0.0)>, B1);
//! ```
//!
//! ```compile_fail,E0277
//! use typefloat::{F32, F64};
//! use typefloat::cmp::PartialCompare;
//!
//! let _: PartialCompare<F32!(1.0), F64!(1.0)>;
//! ```

mod compare;

/// The result of a numerical comparison involving a NaN.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Unordered;

/// Compares two types of the same floating-point format.
pub trait PartialCmp<Rhs = Self> {
    /// One of [`typenum::Less`], [`typenum::Equal`], [`typenum::Greater`],
    /// or [`Unordered`].
    type Output;
}

/// The result of comparing `A` with `B` using [`PartialCmp`].
pub type PartialCompare<A, B> = <A as PartialCmp<B>>::Output;
