//! Internal type system machinery.

use crate::exponents::{Difference, Exponents, IfSameDim, IfSameScale, Invalid, Node, Sum};
use crate::quantities::nodes::{DimRoot, ScaleRoot};
use crate::{
    unknown,
    unknown::{
        UnknownUnit,
        ops::{Add, Div, Mul, Rem, Sub},
    },
};

pub(crate) mod sealed {
    /// Sealer for [`Dimension`](super::Dimension) and [`Scale`](super::Scale).
    pub trait Sealed {}
}

/// Marker trait for types that represent a dimension (a quantity).
pub trait Dimension: sealed::Sealed {
    /// Exponents of each base quantity. This is used for math with an [`UnknownUnit`].
    #[doc(hidden)]
    type Exponents: Exponents;
}
/// Marker trait for types that represent a scale.
pub trait Scale: sealed::Sealed {
    /// Exponents of each prime factor. This is used for math with an [`UnknownUnit`].
    #[doc(hidden)]
    type Exponents: Exponents;
}

// NOTE: `Exp<>` and `ExpNeg` are different types because rust-analyzer can't resolve negative const generics when you are cross-compiling for
// targets with a different pointer size, which makes it show types as unknown in VSCode. Weird!
//
// `Scale` is implemented for these in the generated code, since each one needs its own exponents.

/// Represents a scale of `10^E`. For example, `Exp<3>` is kilo.
pub struct Exp<const E: u8>;
impl<const E: u8> sealed::Sealed for Exp<E> {}

/// Represents a scale of `10^-E`. For example, `ExpNeg<3>` is milli.
pub struct ExpNeg<const E: u8>;
impl<const E: u8> sealed::Sealed for ExpNeg<E> {}

/// Marker trait for types that are `#[repr(transparent)]` over `f32`.
///
/// # Safety
/// `Self` must be `#[repr(transparent)]` over `f32`.
pub unsafe trait Raw: Copy {}

/// Trait for types that are a unit (i.e., something with a dimension and a scale).
///
/// (The public equivalent of this is the `Unit` trait (sealed) marker trait).
pub trait UnitInternal: Raw {
    type Dim: Dimension;
    type Scale: Scale;
    const SYMBOL: &'static str;
}

/// Trait for types that can be used in arithmetic. This is every unit type, `f32`, and [`UnknownUnit`].
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a unit type",
    label = "not a unit",
    note = "Only unit types, `UnknownUnit`s, or raw `f32`s can be used here."
)]
pub trait Operand: Raw {
    type Dim: Dimension;
    type Scale: Scale;
}
impl<U: UnitInternal> Operand for U {
    type Dim = U::Dim;
    type Scale = U::Scale;
}
impl<D: Dimension, S: Scale> Operand for UnknownUnit<D, S> {
    type Dim = D;
    type Scale = S;
}

// "LOOKUP TABLE" TRAITS

/// Gets the type `T` of the quantity `Self` at a particular `Scale`. Ex. if `Self` is `Voltage` and `Scale` is `Exp<3>`, `T` will be `Kilovolts`.
pub trait Named<S: Scale>: Dimension {
    type T: Raw;
}
/// Gets the output scale of `Self * Rhs`.
pub trait MulScale<Rhs: Scale>: Scale {
    type Output: Scale;
}
/// Gets the output scale of `Self / Rhs`.
pub trait DivScale<Rhs: Scale>: Scale {
    type Output: Scale;
}
/// Gets the output dimension of `Self * Rhs`.
pub trait MulDimension<Rhs: Dimension>: Dimension {
    type Output: Dimension;
}
/// Gets the output dimension of `Self / Rhs`.
pub trait DivDimension<Rhs: Dimension>: Dimension {
    type Output: Dimension;
}
/// Gets the output scale of `Self * Rhs`, where `Self` and `Rhs` are dimensions, and `A` and `B` are their respective scales.
///
/// This will usually just forward to [`MulScale`]. The dimensions are only relevant for units that are defined as a product. For example, `Ohms * Millimeters`
/// and `Milliohms * Meters` have the same scale, but they need to output different types (`OhmMillimeters` and `MilliohmMeters`).
pub trait MulScaleOf<Rhs: Dimension, A: Scale, B: Scale>: Dimension {
    type Output: Scale;
}
/// Gets the output scale of `Self / Rhs`, where `Self` and `Rhs` are dimensions, and `A` and `B` are their respective scales.
///
/// Usually, this just forwards to [`DivScale`]. The dimensions only matter for units that are defined as a quotient. For example, `Ohms / Millimeters`
/// and `Kiloohms / Meters` have the same scale, but they need to output different types (`OhmsPerMillimeter` and `KiloohmsPerMeter`).
pub trait DivScaleOf<Rhs: Dimension, A: Scale, B: Scale>: Dimension {
    type Output: Scale;
}
/// Trait for operators that combine stuff (aka. `+`, `-`, and `%`).
pub trait CombineOp {
    type DimOf<A: Dimension, B: Dimension>: Dimension;
    type ScaleOf<A: Scale, B: Scale>: Scale;
}

/// Represents `+` operation.
pub struct OpAdd;
impl CombineOp for OpAdd {
    type DimOf<A: Dimension, B: Dimension> = Add<A, B>;
    type ScaleOf<A: Scale, B: Scale> = Add<A, B>;
}

/// Represents `-` operation.
pub struct OpSub;
impl CombineOp for OpSub {
    type DimOf<A: Dimension, B: Dimension> = Sub<A, B>;
    type ScaleOf<A: Scale, B: Scale> = Sub<A, B>;
}

/// Represents `%` operation.
pub struct OpRem;
impl CombineOp for OpRem {
    type DimOf<A: Dimension, B: Dimension> = Rem<A, B>;
    type ScaleOf<A: Scale, B: Scale> = Rem<A, B>;
}

/// Gets the dimension of `Self Op Rhs`. If `Self` and `Rhs` have the same dimension, then `Output` will be that dim. Otherwise, it will be `Op::DimOf<Self, Rhs>`.
pub trait CombineDim<Rhs: Dimension, Op: CombineOp>: Dimension {
    type Output: Dimension;
}
/// Gets the scale of `Self Op Rhs`. If `Self` and `Rhs` have the same scale, then `Output` will be that scale. Otherwise, it will be `Op::ScaleOf<Self, Rhs>`.
pub trait CombineScale<Rhs: Scale, Op: CombineOp>: Scale {
    type Output: Scale;
}

/// Gets the full output type (quantity + scale + unittype) of `Self * Rhs`.
pub trait MulBy<Rhs: Operand>: Operand {
    type Output: Raw;
}
impl<Lhs: UnitInternal, Rhs: UnitInternal> MulBy<Rhs> for Lhs
where
    Lhs::Dim: MulDimension<Rhs::Dim>,
    Lhs::Dim: MulScaleOf<Rhs::Dim, Lhs::Scale, Rhs::Scale>,
    <Lhs::Dim as MulDimension<Rhs::Dim>>::Output:
        Named<<Lhs::Dim as MulScaleOf<Rhs::Dim, Lhs::Scale, Rhs::Scale>>::Output>,
{
    type Output = <<Lhs::Dim as MulDimension<Rhs::Dim>>::Output as Named<
        <Lhs::Dim as MulScaleOf<Rhs::Dim, Lhs::Scale, Rhs::Scale>>::Output,
    >>::T;
}

/// Gets the full output type (quantity + scale + unittype) of `Self / Rhs`.
pub trait DivBy<Rhs: Operand>: Operand {
    type Output: Raw;
}
impl<Lhs: UnitInternal, Rhs: UnitInternal> DivBy<Rhs> for Lhs
where
    Lhs::Dim: DivDimension<Rhs::Dim>,
    Lhs::Dim: DivScaleOf<Rhs::Dim, Lhs::Scale, Rhs::Scale>,
    <Lhs::Dim as DivDimension<Rhs::Dim>>::Output:
        Named<<Lhs::Dim as DivScaleOf<Rhs::Dim, Lhs::Scale, Rhs::Scale>>::Output>,
{
    type Output = <<Lhs::Dim as DivDimension<Rhs::Dim>>::Output as Named<
        <Lhs::Dim as DivScaleOf<Rhs::Dim, Lhs::Scale, Rhs::Scale>>::Output,
    >>::T;
}

/// Gets the output type (dim + scale) of `Self Op Rhs`. This basically just forwards CombineDim and CombineScale.
pub trait CombineBy<Rhs: Operand, Op: CombineOp>: Operand {
    type Output: Raw;
}

impl<Lhs: UnitInternal, Rhs: UnitInternal, Op: CombineOp> CombineBy<Rhs, Op> for Lhs
where
    Lhs::Dim: CombineDim<Rhs::Dim, Op>,
    Lhs::Scale: CombineScale<Rhs::Scale, Op>,
    <Lhs::Dim as CombineDim<Rhs::Dim, Op>>::Output:
        Named<<Lhs::Scale as CombineScale<Rhs::Scale, Op>>::Output>,
{
    type Output = <<Lhs::Dim as CombineDim<Rhs::Dim, Op>>::Output as Named<
        <Lhs::Scale as CombineScale<Rhs::Scale, Op>>::Output,
    >>::T;
}
impl<D: Dimension, Op: CombineOp> CombineDim<D, Op> for D {
    type Output = D;
}
impl<S: Scale, Op: CombineOp> CombineScale<S, Op> for S {
    type Output = S;
}

// ---------------------------------------------------------------------------------------------------------------------------
// MATH WITH `UnknownUnit`
//
// The traits above use lookup tables that only cover real units. If either side is an `UnknownUnit`, we add up the exponents instead (see `exponents`).

/// Dimension of `L * R`. Multiplying by a `Scalar` doesn't change the dimension.
type MulDim<L, R> =
    IfSameDim<
        Scalar,
        R,
        L,
        IfSameDim<
            Scalar,
            L,
            R,
            <<Sum<<L as Dimension>::Exponents, <R as Dimension>::Exponents> as Exponents>::Find<
                DimRoot,
            > as Node>::Dim<Mul<L, R>>,
        >,
    >;
/// Dimension of `L / R`. Dividing by a `Scalar` doesn't change the dimension.
type DivDim<L, R> = IfSameDim<
    Scalar,
    R,
    L,
    <<Difference<<L as Dimension>::Exponents, <R as Dimension>::Exponents> as Exponents>::Find<
        DimRoot,
    > as Node>::Dim<Div<L, R>>,
>;
/// Scale of `L * R`. Multiplying by `Exp<0>` doesn't change the scale.
type MulScales<L, R> = IfSameScale<Exp<0>, R, L, IfSameScale<Exp<0>, L, R,
    <<Sum<<L as Scale>::Exponents, <R as Scale>::Exponents> as Exponents>::Find<ScaleRoot> as Node>::Scale<Mul<L, R>>,
>>;
/// Scale of `L / R`. Dividing by `Exp<0>` doesn't change the scale.
type DivScales<L, R> =
    IfSameScale<
        Exp<0>,
        R,
        L,
        <<Difference<<L as Scale>::Exponents, <R as Scale>::Exponents> as Exponents>::Find<
            ScaleRoot,
        > as Node>::Scale<Div<L, R>>,
    >;
/// Dimension of `L Op R`. If they have the same dimension, this is just `L`.
type CombineDims<L, R, Op> = IfSameDim<L, R, L, <Op as CombineOp>::DimOf<L, R>>;
/// Scale of `L Op R`. If they have the same scale, this is just `L`.
type CombineScales<L, R, Op> = IfSameScale<L, R, L, <Op as CombineOp>::ScaleOf<L, R>>;

/// Implements `MulBy`, `DivBy`, and `CombineBy` for one combination of operands where at least one is an `UnknownUnit`.
macro_rules! unknown_ops {
    ([$($generics:tt)*] $lhs:ty, $rhs:ty) => {
        impl<$($generics)*> MulBy<$rhs> for $lhs
        where
            MulDim<<$lhs as Operand>::Dim, <$rhs as Operand>::Dim>: Named<MulScales<<$lhs as Operand>::Scale, <$rhs as Operand>::Scale>>,
        {
            type Output = <MulDim<<$lhs as Operand>::Dim, <$rhs as Operand>::Dim> as Named<MulScales<<$lhs as Operand>::Scale, <$rhs as Operand>::Scale>>>::T;
        }
        impl<$($generics)*> DivBy<$rhs> for $lhs
        where
            DivDim<<$lhs as Operand>::Dim, <$rhs as Operand>::Dim>: Named<DivScales<<$lhs as Operand>::Scale, <$rhs as Operand>::Scale>>,
        {
            type Output = <DivDim<<$lhs as Operand>::Dim, <$rhs as Operand>::Dim> as Named<DivScales<<$lhs as Operand>::Scale, <$rhs as Operand>::Scale>>>::T;
        }
        impl<$($generics)*, Op: CombineOp> CombineBy<$rhs, Op> for $lhs
        where
            CombineDims<<$lhs as Operand>::Dim, <$rhs as Operand>::Dim, Op>: Named<CombineScales<<$lhs as Operand>::Scale, <$rhs as Operand>::Scale, Op>>,
        {
            type Output = <CombineDims<<$lhs as Operand>::Dim, <$rhs as Operand>::Dim, Op> as Named<CombineScales<<$lhs as Operand>::Scale, <$rhs as Operand>::Scale, Op>>>::T;
        }
    };
}
unknown_ops!([D: Dimension, S: Scale, Rhs: UnitInternal] UnknownUnit<D, S>, Rhs);
unknown_ops!([Lhs: UnitInternal, D: Dimension, S: Scale] Lhs, UnknownUnit<D, S>);
unknown_ops!([D1: Dimension, S1: Scale, D2: Dimension, S2: Scale] UnknownUnit<D1, S1>, UnknownUnit<D2, S2>);

// ---------------------------------------------------------------------------------------------------------------------------
// SET UP `f32` AS THE SCALAR TYPE

/// Represents a dimensionless/unitless value. (`Dimension` is implemented for this in the generated code).
pub struct Scalar;
impl sealed::Sealed for Scalar {}

// SAFETY: `f32` is an `f32`.
unsafe impl Raw for f32 {}
impl UnitInternal for f32 {
    type Dim = Scalar;
    type Scale = Exp<0>;
    const SYMBOL: &'static str = "";
}
impl Named<Exp<0>> for Scalar {
    type T = f32;
}
impl<D: Dimension> MulDimension<Scalar> for D {
    type Output = D;
}
impl<D: Dimension> DivDimension<Scalar> for D {
    type Output = D;
}
impl<D: Dimension, A: MulScale<B>, B: Scale> MulScaleOf<Scalar, A, B> for D {
    type Output = A::Output;
}
impl<D: Dimension, A: DivScale<B>, B: Scale> DivScaleOf<Scalar, A, B> for D {
    type Output = A::Output;
}

// ---------------------------------------------------------------------------------------------------------------------------

// Implement the marker traits for the UnknownUnit ops.
macro_rules! op_markers {
    ($($op:ident => $exponents:ty),* $(,)?) => {$(
        impl<A, B> sealed::Sealed for $op<A, B> {}
        impl<A: Dimension, B: Dimension> Dimension for $op<A, B> { type Exponents = $exponents; }
        impl<A: Scale, B: Scale> Scale for $op<A, B> { type Exponents = $exponents; }
    )*};
}
op_markers!(
    Mul => Sum<A::Exponents, B::Exponents>,
    Div => Difference<A::Exponents, B::Exponents>,
    // These only show up when you combine two values that don't have the same unit, so the result is always meaningless.
    Add => Invalid,
    Sub => Invalid,
    Rem => Invalid,
);

// Set up Named for the UnknownUnit ops. These ops will always be UnknownUnit because there is no real unit type no matter the scale.
impl<A: Dimension, B: Dimension, S: Scale> Named<S> for unknown::ops::Mul<A, B> {
    type T = UnknownUnit<Self, S>;
}
impl<A: Dimension, B: Dimension, S: Scale> Named<S> for unknown::ops::Div<A, B> {
    type T = UnknownUnit<Self, S>;
}
impl<A: Dimension, B: Dimension, S: Scale> Named<S> for unknown::ops::Add<A, B> {
    type T = UnknownUnit<Self, S>;
}
impl<A: Dimension, B: Dimension, S: Scale> Named<S> for unknown::ops::Sub<A, B> {
    type T = UnknownUnit<Self, S>;
}
impl<A: Dimension, B: Dimension, S: Scale> Named<S> for unknown::ops::Rem<A, B> {
    type T = UnknownUnit<Self, S>;
}

// ---------------------------------------------------------------------------------------------------------------------------
// CONST OPS

union Cast<T: Copy> {
    unit: T,
    raw: f32,
}

/// Unwraps a unit into the raw `f32`. This is zero-cost.
#[inline]
pub const fn raw<T: Raw>(unit: T) -> f32 {
    const { assert!(size_of::<T>() == size_of::<f32>()) };
    // SAFETY: `Raw` guarantees `T` is `#[repr(transparent)]` over `f32`.
    unsafe { Cast { unit }.raw }
}

/// Wraps an `f32` into `T`. This is zero-cost.
#[inline]
pub const fn from_raw<T: Raw>(raw: f32) -> T {
    const { assert!(size_of::<T>() == size_of::<f32>()) };
    // SAFETY: `Raw` guarantees `T` is `#[repr(transparent)]` over `f32`.
    unsafe { Cast::<T> { raw }.unit }
}

// OPERATION FUNCTIONS! These are literally just raw ops on the `f32`s. The output types are solved by the type system at compile-time.
#[inline]
pub const fn mul<Lhs: MulBy<Rhs>, Rhs: Operand>(lhs: Lhs, rhs: Rhs) -> Lhs::Output {
    from_raw(raw(lhs) * raw(rhs))
}
#[inline]
pub const fn div<Lhs: DivBy<Rhs>, Rhs: Operand>(lhs: Lhs, rhs: Rhs) -> Lhs::Output {
    from_raw(raw(lhs) / raw(rhs))
}
#[inline]
pub const fn add<Lhs: CombineBy<Rhs, OpAdd>, Rhs: Operand>(lhs: Lhs, rhs: Rhs) -> Lhs::Output {
    from_raw(raw(lhs) + raw(rhs))
}
#[inline]
pub const fn sub<Lhs: CombineBy<Rhs, OpSub>, Rhs: Operand>(lhs: Lhs, rhs: Rhs) -> Lhs::Output {
    from_raw(raw(lhs) - raw(rhs))
}
#[inline]
pub const fn rem<Lhs: CombineBy<Rhs, OpRem>, Rhs: Operand>(lhs: Lhs, rhs: Rhs) -> Lhs::Output {
    from_raw(raw(lhs) % raw(rhs))
}

// ---------------------------------------------------------------------------------------------------------------------------
// `embassy-time` CONVERSIONS
//
// These use raw ticks instead of the `Duration::from_...()` methods since those methods only take ints which would truncate for our types
//
// `NUM / DEN` is the size of the unit in seconds (e.g., `1 / 1000` for `Milliseconds`).

/// Returns `(mul, div)`, where `value * mul / div` converts from a unit that is `num / den` seconds long to ticks.
///
/// This is an exact ratio in lowest terms.
#[cfg(feature = "embassy-time")]
pub const fn tick_ratio(num: u64, den: u64) -> (u128, u128) {
    let (mul, div) = (embassy_time::TICK_HZ as u128 * num as u128, den as u128);
    let (mut gcd, mut rem) = (mul, div);
    while rem != 0 {
        (gcd, rem) = (rem, gcd % rem);
    }
    (mul / gcd, div / gcd)
}

/// Added to a tick count before truncating it so that it rounds to the nearest tick.
///
/// This is the largest `f32` below `0.5`. If we used `0.5` directly it would round odd tick counts between 2^23 and 2^24 up to the next tick, which is not good.
#[cfg(feature = "embassy-time")]
pub const ALMOST_HALF: f32 = 0.5_f32.next_down();

/// Internal impl of `to_duration_precise()` (non generic)
#[cfg(feature = "embassy-time")]
const fn to_duration_precise_(value: f32, (mul, div): (u128, u128)) -> embassy_time::Duration {
    // (NaN also fails this comparison).
    if !(value > 0.0) {
        return embassy_time::Duration::MIN;
    }
    // `value` is `mantissa * 2^exponent`. (except for subnormals but those are always far below half a tick)
    let bits = value.to_bits();
    let mantissa = (bits & 0x7F_FFFF) | 0x80_0000;
    let exponent = (bits >> 23_i32) as i32 - 150_i32;
    // Count in half ticks so that you can just use `div_ceil(2)` to round to the nearest tick
    let scaled = mantissa as u128 * mul;
    let shift = exponent + 1_i32;
    let half_ticks = if shift < 0_i32 {
        match (scaled / div).checked_shr(shift.unsigned_abs()) {
            Some(half_ticks) => half_ticks,
            None => 0,
        }
    } else if shift.unsigned_abs() <= scaled.leading_zeros() {
        (scaled << shift) / div
    } else {
        u128::MAX
    };
    let ticks = half_ticks.div_ceil(2);
    if ticks > u64::MAX as u128 {
        return embassy_time::Duration::MAX;
    }
    embassy_time::Duration::from_ticks(ticks as u64)
}

/// Converts `value` to a `Duration` (rounded to the nearest tick).
///
/// This uses integer math because `f32` cannot represent every tick count above 2^24.
#[cfg(feature = "embassy-time")]
#[inline]
pub const fn to_duration_precise<const NUM: u64, const DEN: u64>(
    value: f32,
) -> embassy_time::Duration {
    to_duration_precise_(value, const { tick_ratio(NUM, DEN) })
}

/// Internal impl of `from_duration_precise()` (non generic)
#[cfg(feature = "embassy-time")]
const fn from_duration_precise_(duration: embassy_time::Duration, (mul, div): (u128, u128)) -> f32 {
    let scaled = duration.as_ticks() as u128 * div;
    (scaled / mul) as f32 + (scaled % mul) as f32 / mul as f32
}

/// Converts `duration` to a raw value in a unit that is `NUM / DEN` seconds long.
#[cfg(feature = "embassy-time")]
#[inline]
pub const fn from_duration_precise<const NUM: u64, const DEN: u64>(
    duration: embassy_time::Duration,
) -> f32 {
    from_duration_precise_(duration, const { tick_ratio(NUM, DEN) })
}
