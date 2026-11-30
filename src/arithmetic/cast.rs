use typenum::Bit;

use super::{Decode, Decoded, EncodeSpecial, Finite, Special, round::RoundPack};
use crate::cast::{CastTo, NonSaturating, Saturating};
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

impl<Target, Fmt, S, E, F> CastTo<Target, Saturating> for Float<Fmt, S, E, F>
where
    Target: Format,
    Self: Decode,
    Decoded<Self>: CastDecoded<Target, Saturating>,
{
    type Output = <Decoded<Self> as CastDecoded<Target, Saturating>>::Output;
}

pub trait CastMode<Target: Format> {
    type Overflow<S: Bit>: Fields + Default;
}

impl<Target: Format> CastMode<Target> for NonSaturating {
    type Overflow<S: Bit> = Target::Overflow<S>;
}

impl CastMode<E4M3Format> for Saturating {
    type Overflow<S: Bit> = <E4M3Format as Format>::MaxFinite<S>;
}

impl CastMode<E5M2Format> for Saturating {
    type Overflow<S: Bit> = <E5M2Format as Format>::MaxFinite<S>;
}

pub trait CastDecoded<Target: Format, Mode = NonSaturating> {
    type Output: Fields + Default;
}

impl<Target, Mode, Original, Exponent, Significand> CastDecoded<Target, Mode>
    for Finite<Original, Exponent, Significand>
where
    Target: Format,
    Mode: CastMode<Target>,
    Original: Fields,
    Significand: RoundPack<Target, Original::Sign, Exponent, Mode::Overflow<Original::Sign>>,
{
    type Output = <Significand as RoundPack<
        Target,
        Original::Sign,
        Exponent,
        Mode::Overflow<Original::Sign>,
    >>::Output;
}

impl<Target, Mode, Kind, Original> CastDecoded<Target, Mode> for Special<Kind, Original>
where
    Target: Format,
    Mode: CastMode<Target>,
    Original: Fields,
    Kind: EncodeSpecial<Target, Original::Sign, Mode::Overflow<Original::Sign>>,
{
    type Output =
        <Kind as EncodeSpecial<Target, Original::Sign, Mode::Overflow<Original::Sign>>>::Output;
}
