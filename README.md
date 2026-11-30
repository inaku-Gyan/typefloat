# typefloat

[![crates.io version](https://img.shields.io/crates/v/typefloat)](https://crates.io/crates/typefloat)
[![API documentation](https://img.shields.io/docsrs/typefloat)](https://docs.rs/typefloat/latest/typefloat/)
[![CI on main](https://github.com/inaku-Gyan/typefloat/actions/workflows/ci.yml/badge.svg?branch=main&event=push)](https://github.com/inaku-Gyan/typefloat/actions/workflows/ci.yml)
[![Minimum supported Rust version](https://img.shields.io/crates/msrv/typefloat)](https://docs.rs/crate/typefloat/latest/source/Cargo.toml)
[![License](https://img.shields.io/crates/l/typefloat)](https://github.com/inaku-Gyan/typefloat#license)

`typefloat` represents binary floating-point bit patterns as zero-sized Rust
types. Compute with `typenum` at compile time and use the resulting types as
generic arguments. The crate works on stable Rust and supports `no_std`.

## Example

```rust
use typefloat::typenum::assert_type_eq;
use typefloat::{F32, F32Ty, Prod};

type Half = F32!(0.5);
type Quarter = Prod<Half, Half>;

assert_type_eq!(Quarter, F32!(0.25));
assert_eq!(Quarter::VALUE, 0.25_f32);
```

## Formats

| Format            | Bits | Type and macro      | Value trait | Aliases                   |
| ----------------- | ---- | ------------------- | ----------- | ------------------------- |
| IEEE 754 binary64 | 64   | `E11M52`, `E11M52!` | `E11M52Ty`  | `F64`, `F64!`, `F64Ty`    |
| IEEE 754 binary32 | 32   | `E8M23`, `E8M23!`   | `E8M23Ty`   | `F32`, `F32!`, `F32Ty`    |
| IEEE 754 binary16 | 16   | `E5M10`, `E5M10!`   | `E5M10Ty`   | `F16`, `F16!`, `F16Ty`    |
| bfloat16          | 16   | `E8M7`, `E8M7!`     | `E8M7Ty`    | `BF16`, `BF16!`, `BF16Ty` |
| OFP8 E5M2         | 8    | `E5M2`, `E5M2!`     | `E5M2Ty`    | —                         |
| OFP8 E4M3         | 8    | `E4M3`, `E4M3!`     | `E4M3Ty`    | —                         |

Import each format's type, macro, and value trait from `typefloat::formats`.
The aliases are available at the crate root.
Each value trait exposes `BITS` as the raw unsigned encoding and `VALUE` as a
primitive float (`f64` for binary64 and `f32` for the other formats).

## Named constants

The `consts` feature enables `typefloat::formats::consts` by default. Set
`default-features = false` in the dependency declaration to omit the module.

The module provides constants as types, grouped by format. Use the module
aliases `f16`, `bf16`, `f32`, and `f64` for binary16, bfloat16, binary32, and
binary64.
`MIN` and `MAX` give the finite endpoints. `MIN_POSITIVE` is the smallest
positive normal value, and `MIN_POSITIVE_SUBNORMAL` is the smallest positive
value. `NAN` is the format's canonical arithmetic NaN. Mathematical constants
use rounding to nearest, ties to even.

```rust
use typefloat::formats::consts::f32::{PI, TAU};
use typefloat::typenum::assert_type_eq;
use typefloat::{F32Ty, Sum};

type FullTurn = Sum<PI, PI>;
assert_type_eq!(FullTurn, TAU);
assert_eq!(FullTurn::VALUE, core::f32::consts::TAU);
```

## Constructing types

Constructor macros take concrete constant expressions. `F64!` and `F32!`
encode `f64` and `f32` bit patterns directly. The narrower constructors round
`f32` inputs to nearest, ties to even, and use the format's canonical NaN for
`f32` NaNs. The `bits, encoding` form preserves the exact encoding, including
signed zeros and NaN payloads.

```rust
use typefloat::formats::E5M2;
use typefloat::typenum::assert_type_eq;

// The midpoint 1.125 rounds to 1.0, encoded as 0x3c.
assert_type_eq!(E5M2!(1.125), E5M2!(bits, 0x3c));
```

## Conversion

Use `cast::Cast<T, Target>` to convert a type to any supported format.
Format markers such as `F32Format` select the destination. Their primary
names, such as `E8M23Format`, are in `typefloat::formats`.

```rust
use typefloat::cast::Cast;
use typefloat::typenum::assert_type_eq;
use typefloat::{F16, F32, F32Format, Sum};

type Wide = Cast<F16!(1.5), F32Format>;
assert_type_eq!(Sum<Wide, F32!(0.5)>, F32!(2.0));
```

Finite values round once to the destination format, to nearest with ties to
even. Across formats, zeros and representable infinities keep their signs, and
NaNs use the destination's canonical encoding. By default, infinities and
overflow after rounding yield the canonical NaN in E4M3, and a conversion to
the same format preserves the original type and bit pattern.

For E4M3 and E5M2, pass `cast::Saturating` as the third argument to `Cast` or
use `saturating, value` in the constructor macro. This mode clamps infinities
and magnitudes out of range after rounding to the signed finite endpoints.
It also applies to same-format casts, including canonicalizing NaNs.

```rust
use typefloat::cast::{Cast, Saturating};
use typefloat::formats::{E4M3, E4M3Format};
use typefloat::typenum::assert_type_eq;
use typefloat::F32;

type Clamped = Cast<F32!(512.0), E4M3Format, Saturating>;
assert_type_eq!(Clamped, E4M3!(saturating, 512.0));
assert_type_eq!(Clamped, E4M3!(bits, 0x7e));
```

## Arithmetic

Import `Sum`, `Diff`, `Prod`, and `Quot` directly from `typefloat` for
addition, subtraction, multiplication, and division within a format.
`Negate` and `AbsVal` change only the sign bit, preserving NaN payloads.
These aliases are re-exported from `typenum`.

Binary operations round to nearest, ties to even, and support subnormals
and signed zeros. Overflow produces signed infinity in formats that represent
it. In E4M3, overflow and division by zero produce the canonical NaN
`0x7f`. Each format documents its arithmetic NaN encoding.
[Format modules](src/formats/)

## Comparison

`typefloat::cmp::PartialCompare<A, B>` compares values of the same format.
The `cmp` module provides the result types `Less`, `Equal`, `Greater`, and
`Unordered`, along with `Le`, `LeEq`, `Gr`, `GrEq`, `Eq`, and `NotEq`
for `B0` or `B1` results. Signed zeros compare as equal. Any comparison
with NaN yields `Unordered` through `PartialCompare`.

```rust
use typefloat::F32;
use typefloat::cmp::{Eq, Less, PartialCompare};
use typefloat::typenum::{B1, assert_type_eq};

assert_type_eq!(PartialCompare<F32!(0.25), F32!(0.5)>, Less);
assert_type_eq!(Eq<F32!(-0.0), F32!(0.0)>, B1);
```

## Development

- `just check` checks formatting, lints with Clippy, and runs tests including doctests.
- `just doc` builds the API documentation at `target/doc/typefloat/index.html`.
- [Release guide](https://github.com/inaku-Gyan/typefloat/blob/main/docs/releasing.md)

## License

Choose either license: [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
