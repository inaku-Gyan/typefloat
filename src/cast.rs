//! Type-level conversion between supported floating-point formats.
//!
//! [`Cast`] takes a source type and a destination format marker, such as
//! [`F32Format`](crate::F32Format). The markers are defined in [`crate::formats`].
//! Use [`CastTo`] as a bound on a generic source type.
//!
//! The default [`NonSaturating`] mode preserves the original type and bit
//! pattern for same-format casts. Across formats, finite values round once
//! to the nearest value, with ties to even. Zeros and infinities retain the
//! source sign when representable. NaNs become the destination format's
//! canonical NaN. For [`E4M3Format`](crate::formats::E4M3Format), infinity and
//! overflow after rounding also produce its canonical NaN.
//!
//! Pass [`Saturating`] as the optional third argument to clamp infinities and
//! values out of range after rounding to the signed finite endpoints of the
//! OFP8 formats. This also applies to same-format casts, mapping NaNs to the
//! destination format's canonical NaN.
//!
//! ```
//! use typefloat::cast::{Cast, Saturating};
//! use typefloat::formats::{E4M3, E4M3Format};
//! use typefloat::typenum::assert_type_eq;
//! use typefloat::{F16, F32, F32Format};
//!
//! assert_type_eq!(Cast<F16!(1.5), F32Format>, F32!(1.5));
//! assert_type_eq!(Cast<F32!(512.0), E4M3Format, Saturating>, E4M3!(bits, 0x7e));
//! ```

/// Selects the default conversion mode for [`Cast`].
pub struct NonSaturating;

/// Selects saturation when casting to [`E4M3Format`](crate::formats::E4M3Format)
/// or [`E5M2Format`](crate::formats::E5M2Format).
pub struct Saturating;

/// Converts a floating-point type to the format identified by `Target`.
pub trait CastTo<Target, Mode = NonSaturating> {
    /// The converted type in the destination format.
    type Output;
}

/// The result of converting `Source` to `Target` in `Mode` using [`CastTo`].
pub type Cast<Source, Target, Mode = NonSaturating> = <Source as CastTo<Target, Mode>>::Output;
