//! Supported floating-point formats.

#[cfg(feature = "consts")]
pub mod consts;
mod convert;

pub(crate) mod e11m52;
pub(crate) mod e4m3;
pub(crate) mod e5m10;
pub(crate) mod e5m2;
pub(crate) mod e8m23;
pub(crate) mod e8m7;

#[doc(inline)]
pub use crate::{E4M3, E5M2, E5M10, E8M7, E8M23, E11M52};
pub use {
    e4m3::{E4M3, E4M3Format, E4M3Ty},
    e5m2::{E5M2, E5M2Format, E5M2Ty},
    e5m10::{E5M10, E5M10Format, E5M10Ty},
    e8m7::{E8M7, E8M7Format, E8M7Ty},
    e8m23::{E8M23, E8M23Format, E8M23Ty},
    e11m52::{E11M52, E11M52Format, E11M52Ty},
};
