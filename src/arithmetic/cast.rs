use super::{Decode, Decoded, EncodeSpecial, Finite, Special, round::RoundPack};
use crate::cast::CastTo;
use crate::float::{Fields, Float, Format};
use crate::formats::{E4M3Format, E5M2Format, E5M10Format, E8M7Format, E8M23Format, E11M52Format};

macro_rules! impl_casts {
    () => {};
    ($format:ident $(, $other:ident)*) => {
        impl<S, E, F> CastTo<$format> for Float<$format, S, E, F>
        where
            Self: Fields,
        {
            type Output = Self;
        }

        $(
            impl_casts!(@cross $format => $other);
            impl_casts!(@cross $other => $format);
        )*
        impl_casts!($($other),*);
    };
    (@cross $source:ident => $target:ident) => {
        impl<S, E, F> CastTo<$target> for Float<$source, S, E, F>
        where
            Self: Decode,
            Decoded<Self>: CastDecoded<$target>,
        {
            type Output = <Decoded<Self> as CastDecoded<$target>>::Output;
        }
    };
}

impl_casts!(
    E4M3Format,
    E5M2Format,
    E5M10Format,
    E8M7Format,
    E8M23Format,
    E11M52Format
);

pub trait CastDecoded<Target: Format> {
    type Output: Fields + Default;
}

impl<Target, Original, Exponent, Significand> CastDecoded<Target>
    for Finite<Original, Exponent, Significand>
where
    Target: Format,
    Original: Fields,
    Significand: RoundPack<Target, Original::Sign, Exponent>,
{
    type Output = <Significand as RoundPack<Target, Original::Sign, Exponent>>::Output;
}

impl<Target, Kind, Original> CastDecoded<Target> for Special<Kind, Original>
where
    Target: Format,
    Original: Fields,
    Kind: EncodeSpecial<Target, Original::Sign>,
{
    type Output = <Kind as EncodeSpecial<Target, Original::Sign>>::Output;
}
