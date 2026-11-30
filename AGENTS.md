# typefloat

## Workflow

Use the Rust toolchain selected by `rust-toolchain.toml`. Run `just` to list
development commands. For Rust changes, run `just check`. For public API or
rustdoc changes, also run `just doc`.

## Formats and encoding

- Keep the library `no_std` and its values zero-sized. Validate exponent and
  trailing fraction widths through `Fields`. Use the shortest `typenum`
  encoding for each integer field, with `U0` for zero. [Representation](src/float.rs)
- Keep each format's parameters, conversions, constructor macro, and value
  trait together. Use `E8M23` as the primary binary32 name and preserve the
  `F32`, `F32!`, and `F32Ty` aliases. [Formats](src/formats/)
- Keep internal helpers used by exported macros publicly reachable through
  `$crate` for downstream expansion and hidden from rustdoc.
  [Macro helpers](src/macros.rs) · [Exports](src/lib.rs)
- Preserve raw `bits` encodings, including signed zeros and NaN payloads. Use
  `Format::NaN` for arithmetic NaNs.

## Arithmetic and tests

- Share decoding and rounding across formats. Keep finite intermediates exact
  until `RoundPack` rounds once to the final precision, including at the
  subnormal boundary. Preserve addition's bounded alignment rule around powers
  of two. [Decoding](src/arithmetic.rs) · [Arithmetic](src/arithmetic/)
- When changing shared behavior, use `assert_type_eq!` in both format suites.
  Use native `f32` for finite binary32 results and explicit encodings for E5M2.
  Reuse the shared cases and preserve compile-fail doctests for invalid fields
  and out-of-range raw encodings.
  [Binary32 tests](tests/e8m23.rs) · [E5M2 tests](tests/e5m2.rs) · [Shared cases](tests/common/mod.rs)
