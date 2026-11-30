# typefloat

`typefloat` is a `no_std` library for type-level binary floating-point arithmetic
on stable Rust. It represents each bit pattern as a zero-sized type.

## Usage

```rust
use typefloat::formats::e5m2::{E5M2, E5M2Ty};
use typefloat::formats::e8m23::{E8M23, E8M23Ty};
use typefloat::typenum::{Prod, Sum, assert_type_eq};

type Half = E8M23!(0.5);
type Quarter = Prod<Half, Half>;
assert_type_eq!(Sum<Half, Quarter>, E8M23!(0.75));
assert_eq!(Quarter::VALUE, 0.25);

type Rounded = E5M2!(1.125);
assert_type_eq!(Rounded, E5M2!(bits 0x3c));
assert_eq!(Rounded::BITS, 0x3c);
```

For a sibling checkout, add `typefloat = { path = "../typefloat" }` under
`[dependencies]` in your project's `Cargo.toml`.

## Formats

| Format | Module | Type | Constructor | Trait | `BITS` |
| --- | --- | --- | --- | --- | --- |
| IEEE 754 binary64 | `formats::e11m52` | `E11M52` | `E11M52!` | `E11M52Ty` | `u64` |
| IEEE 754 binary32 | `formats::e8m23` | `E8M23` | `E8M23!` | `E8M23Ty` | `u32` |
| IEEE 754 binary16 | `formats::e5m10` | `E5M10` | `E5M10!` | `E5M10Ty` | `u16` |
| bfloat16 | `formats::e8m7` | `E8M7` | `E8M7!` | `E8M7Ty` | `u16` |
| OFP8 E5M2 | `formats::e5m2` | `E5M2` | `E5M2!` | `E5M2Ty` | `u8` |

The types, constructors, and traits are also available at the crate root.
Binary32 has the aliases `F32`, `F32!`, and `F32Ty`. Binary16 and bfloat16
have corresponding `F16` and `BF16` aliases, and binary64 has `F64`, `F64!`,
and `F64Ty`. The format traits expose `BITS` for the raw encoding and `VALUE`
as a primitive float. Binary64 uses `f64` and the other formats use `f32`.

The constructor macros accept concrete constant expressions. `F64!` and
`F32!` use the bit pattern of an `f64` and `f32` expression respectively.
`E5M2!`, `F16!`, and `BF16!` round an `f32` to the destination format. The
`bits` form preserves the supplied encoding, including signed zeros and NaN
payloads.

Same-format addition, subtraction, multiplication, and division use `core::ops`
traits and the re-exported `typenum` aliases `Sum`, `Diff`, `Prod`, and `Quot`.
Use `Negate` and `AbsVal` for negation and absolute value. These sign operations
preserve the exponent and fraction bits, including NaN payloads.

Binary arithmetic and conversion to narrower formats round to nearest, ties to even.
Arithmetic supports subnormals, signed zeros, and infinities. Overflow
produces signed infinity. Arithmetic NaNs, including for `0 / 0` and `∞ / ∞`,
use `0x7ff8_0000_0000_0000` for binary64, `0x7fc0_0000` for binary32,
`0x7e00` for binary16, `0x7fc0` for bfloat16, and `0x7e` for E5M2.
Conversion of an `f32` NaN to a narrower format uses the corresponding
fixed encoding.

## Development

Run `just` from the checkout to list development commands. The repository
selects its Rust toolchain through `rust-toolchain.toml`.

- `just check` checks formatting, runs Clippy with warnings denied, and runs
  tests including doctests.
- `just doc` generates API documentation at `target/doc/typefloat/index.html`.

For crates.io publication, see
[Releasing](https://github.com/inaku-Gyan/typefloat/blob/main/docs/releasing.md).

## License

Choose either license. [MIT](LICENSE-MIT) · [Apache-2.0](LICENSE-APACHE)
