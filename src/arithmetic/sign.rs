use core::ops::{Neg, Not};
use typenum::{Abs, B0};

use crate::float::{Fields, Float};

impl<Fmt, S, E, F> Neg for Float<Fmt, S, E, F>
where
    Self: Fields,
    S: Not,
    Float<Fmt, <S as Not>::Output, E, F>: Fields,
{
    type Output = Float<Fmt, <S as Not>::Output, E, F>;

    fn neg(self) -> Self::Output {
        Self::Output::new()
    }
}

impl<Fmt, S, E, F> Abs for Float<Fmt, S, E, F>
where
    Self: Fields,
    Float<Fmt, B0, E, F>: Fields,
{
    type Output = Float<Fmt, B0, E, F>;
}
