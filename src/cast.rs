//! Type-level conversion between supported floating-point formats.
//!
//! [`Cast`] takes a source type and a destination format marker, such as
//! [`F32Format`](crate::F32Format). The markers are defined in [`crate::formats`].
//! Use [`CastTo`] as a bound on a generic source type.
//!
//! A conversion to the source format preserves the original type and bit
//! pattern. Across formats, finite values round once to the nearest value,
//! with ties to even. Zeros and infinities retain the source sign when
//! representable. NaNs become the destination format's canonical NaN.
//! A conversion to [`E4M3Format`](crate::formats::E4M3Format) produces its
//! canonical NaN for infinity and for overflow after rounding.
//!
//! ```
//! use typefloat::cast::Cast;
//! use typefloat::typenum::assert_type_eq;
//! use typefloat::{F16, F32, F32Format};
//!
//! assert_type_eq!(Cast<F16!(1.5), F32Format>, F32!(1.5));
//! ```

/// Converts a floating-point type to the format identified by `Target`.
pub trait CastTo<Target> {
    /// The converted type in the destination format.
    type Output;
}

/// The result of converting `Source` to `Target` using [`CastTo`].
pub type Cast<Source, Target> = <Source as CastTo<Target>>::Output;
