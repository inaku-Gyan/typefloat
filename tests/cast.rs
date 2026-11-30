use typefloat::cast::{Cast, CastTo, NonSaturating, Saturating};
use typefloat::formats::{E4M3, E4M3Format, E5M2, E5M2Format};
use typefloat::typenum::assert_type_eq;
use typefloat::{BF16, BF16Format, F16, F16Format, F32, F32Format, F64, F64Format};

#[test]
fn every_format_pair_can_cast_an_exact_value() {
    macro_rules! check_all_targets {
        ($source:ty) => {
            assert_type_eq!(Cast<$source, E4M3Format>, E4M3!(1.5));
            assert_type_eq!(Cast<$source, E5M2Format>, E5M2!(1.5));
            assert_type_eq!(Cast<$source, F16Format>, F16!(1.5));
            assert_type_eq!(Cast<$source, BF16Format>, BF16!(1.5));
            assert_type_eq!(Cast<$source, F32Format>, F32!(1.5));
            assert_type_eq!(Cast<$source, F64Format>, F64!(1.5));
            assert_type_eq!(Cast<$source, E4M3Format, Saturating>, E4M3!(1.5));
            assert_type_eq!(Cast<$source, E5M2Format, Saturating>, E5M2!(1.5));
        };
    }

    check_all_targets!(E4M3!(1.5));
    check_all_targets!(E5M2!(1.5));
    check_all_targets!(F16!(1.5));
    check_all_targets!(BF16!(1.5));
    check_all_targets!(F32!(1.5));
    check_all_targets!(F64!(1.5));
}

#[test]
fn resolves_a_generic_cast_to_a_type() {
    fn cast<T: CastTo<F32Format>>(_: T) -> Cast<T, F32Format>
    where
        Cast<T, F32Format>: Default,
    {
        Cast::<T, F32Format>::default()
    }

    let _: F32!(1.5) = cast(<F16!(1.5)>::new());
}

#[test]
fn preserves_zero_and_infinity_signs() {
    assert_type_eq!(Cast<F32!(-0.0), F64Format>, F64!(-0.0));
    assert_type_eq!(Cast<F64!(0.0), F16Format>, F16!(0.0));
    assert_type_eq!(Cast<F16!(f32::INFINITY), BF16Format>, BF16!(f32::INFINITY));
    assert_type_eq!(Cast<F64!(f64::NEG_INFINITY), E5M2Format>, E5M2!(f32::NEG_INFINITY));
}

#[test]
fn canonicalizes_nans_only_across_formats() {
    type PayloadNaN = F32!(bits, 0xff80_1234);

    assert_type_eq!(Cast<PayloadNaN, F32Format>, PayloadNaN);
    assert_type_eq!(Cast<PayloadNaN, F16Format>, F16!(bits, 0x7e00));
    assert_type_eq!(Cast<PayloadNaN, F64Format>, F64!(bits, 0x7ff8_0000_0000_0000));
    assert_type_eq!(Cast<PayloadNaN, E4M3Format>, E4M3!(bits, 0x7f));
    assert_type_eq!(Cast<E4M3!(bits, 0xff), E4M3Format>, E4M3!(bits, 0xff));
    assert_type_eq!(Cast<E4M3!(bits, 0xff), E5M2Format>, E5M2!(bits, 0x7e));
}

#[test]
fn casts_at_e4m3_finite_limit() {
    type Max = E4M3!(bits, 0x7e);
    type Nan = E4M3!(bits, 0x7f);
    type AboveMidpoint = F64!(f64::from_bits(464.0_f64.to_bits() + 1));

    assert_type_eq!(Cast<F32!(464.0), E4M3Format>, Max);
    assert_type_eq!(Cast<AboveMidpoint, E4M3Format>, Nan);
    assert_type_eq!(Cast<F64!(-f64::MAX), E4M3Format>, Nan);
    assert_type_eq!(Cast<E5M2!(f32::NEG_INFINITY), E4M3Format>, Nan);
    assert_type_eq!(Cast<E5M2!(-0.0), E4M3Format>, E4M3!(-0.0));
    assert_type_eq!(Cast<Max, F32Format>, F32!(448.0));
}

#[test]
fn selects_saturating_cast_as_a_generic_bound() {
    fn cast<T: CastTo<E4M3Format, Saturating>>(_: T) -> Cast<T, E4M3Format, Saturating>
    where
        Cast<T, E4M3Format, Saturating>: Default,
    {
        Cast::<T, E4M3Format, Saturating>::default()
    }

    let _: E4M3!(bits, 0x7e) = cast(<F32!(512.0)>::new());
}

#[test]
fn saturation_uses_the_rounded_magnitude_and_source_sign() {
    type AboveMidpoint = F32!(f32::from_bits(464.0_f32.to_bits() + 1));

    assert_type_eq!(Cast<AboveMidpoint, E4M3Format, NonSaturating>, E4M3!(bits, 0x7f));
    assert_type_eq!(Cast<AboveMidpoint, E4M3Format, Saturating>, E4M3!(bits, 0x7e));
    assert_type_eq!(Cast<F32!(1.0625), E4M3Format, Saturating>, E4M3!(bits, 0x38));
    assert_type_eq!(Cast<F64!(-f64::MAX), E4M3Format, Saturating>, E4M3!(bits, 0xfe));
    assert_type_eq!(Cast<F32!(f32::NEG_INFINITY), E4M3Format, Saturating>, E4M3!(bits, 0xfe));
    assert_type_eq!(Cast<F32!(-61_440.0), E5M2Format, Saturating>, E5M2!(bits, 0xfb));
    assert_type_eq!(Cast<F64!(f64::MAX), E5M2Format, Saturating>, E5M2!(bits, 0x7b));
    assert_type_eq!(Cast<F32!(-1.0 / 1024.0), E4M3Format, Saturating>, E4M3!(-0.0));
    assert_type_eq!(Cast<F32!(f32::NAN), E4M3Format, Saturating>, E4M3!(bits, 0x7f));
}

#[test]
fn saturation_applies_to_same_format_casts() {
    type Infinity = E5M2!(bits, 0x7c);
    type NegativeInfinity = E5M2!(bits, 0xfc);

    assert_type_eq!(Cast<Infinity, E5M2Format>, Infinity);
    assert_type_eq!(Cast<Infinity, E5M2Format, Saturating>, E5M2!(bits, 0x7b));
    assert_type_eq!(Cast<NegativeInfinity, E5M2Format, Saturating>, E5M2!(bits, 0xfb));
    assert_type_eq!(Cast<E5M2!(bits, 0xfd), E5M2Format, Saturating>, E5M2!(bits, 0x7e));
    assert_type_eq!(Cast<E4M3!(bits, 0xff), E4M3Format, Saturating>, E4M3!(bits, 0x7f));
    assert_type_eq!(Cast<E4M3!(-0.0), E4M3Format, Saturating>, E4M3!(-0.0));
    assert_type_eq!(Cast<E4M3!(bits, 0xfe), E4M3Format, Saturating>, E4M3!(bits, 0xfe));
}

#[test]
fn rounds_at_subnormal_and_overflow_boundaries() {
    const F16_SUBNORMAL_UNIT: f32 = 1.0 / (1_u32 << 24) as f32;

    assert_type_eq!(Cast<F16!(bits, 0x0001), F32Format>, F32!(F16_SUBNORMAL_UNIT));
    assert_type_eq!(Cast<F32!(-0.5 * F16_SUBNORMAL_UNIT), F16Format>, F16!(bits, 0x8000));
    assert_type_eq!(Cast<F32!(F16_SUBNORMAL_UNIT), F16Format>, F16!(bits, 0x0001));
    assert_type_eq!(Cast<F32!(1023.5 * F16_SUBNORMAL_UNIT), F16Format>, F16!(bits, 0x0400));
    assert_type_eq!(Cast<F32!(65_519.0), F16Format>, F16!(bits, 0x7bff));
    assert_type_eq!(Cast<F32!(-65_520.0), F16Format>, F16!(bits, 0xfc00));
    assert_type_eq!(Cast<F64!(bits, 0x800f_ffff_ffff_ffff), E5M2Format>, E5M2!(-0.0));
    assert_type_eq!(Cast<F64!(f64::MAX), E5M2Format>, E5M2!(f32::INFINITY));
}

#[test]
fn rounds_directly_to_the_destination_precision() {
    const MIDPOINT: f32 = 1.0 + 1.0 / 256.0;
    type AboveMidpoint = F64!(MIDPOINT as f64 + f64::EPSILON);
    type Intermediate = Cast<AboveMidpoint, F32Format>;

    assert_type_eq!(Cast<AboveMidpoint, BF16Format>, BF16!(bits, 0x3f81));
    assert_type_eq!(Intermediate, F32!(MIDPOINT));
    assert_type_eq!(Cast<Intermediate, BF16Format>, BF16!(bits, 0x3f80));
}
