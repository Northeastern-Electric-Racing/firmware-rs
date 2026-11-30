use crate::si::SiUnit;
use crate::dims::{TemperatureChangeDim, Quantity, Dimension, MulDim, MulOutput, DivDim, DivOutput, AddDim, SubDim, AddOutput, SubOutput};
use core::ops::{Mul, Div, Add, Sub, Rem, Neg};

/// A change in temperature.
/// 
/// This is different to [`crate::Temperature`]!. A change in temperature is a different thing
/// than a single point in temperature. It is kind of analagous to `Instant` versus `Duration` from
/// `embassy_time`.
#[repr(transparent)]
#[derive(Copy, Clone, Debug)]
pub struct TemperatureChange { base: SiUnit<TemperatureChangeDim> }

impl core::fmt::Display for TemperatureChange {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Change of {} °C", self.as_celsius())
    }
}

/// SAFETY: [TemperatureChange] uses `#[repr(transparent)]` with an inner of type `SiUnit<Self::Dim>`
unsafe impl Quantity for TemperatureChange { type Dim = TemperatureChangeDim; }
impl Dimension for TemperatureChangeDim { type Quantity = TemperatureChange; }

/// Constructors.
impl TemperatureChange {
    const fn si(q: SiUnit<TemperatureChangeDim>) -> Self { Self { base: q } }
    pub const fn from_exakelvin(q: f32) -> Self { Self::si(SiUnit::from_exa(q)) }
    pub const fn from_petakelvin(q: f32) -> Self { Self::si(SiUnit::from_peta(q)) }
    pub const fn from_terakelvin(q: f32) -> Self { Self::si(SiUnit::from_tera(q)) }
    pub const fn from_gigakelvin(q: f32) -> Self { Self::si(SiUnit::from_giga(q)) }
    pub const fn from_megakelvin(q: f32) -> Self { Self::si(SiUnit::from_mega(q)) }
    pub const fn from_kilokelvin(q: f32) -> Self { Self::si(SiUnit::from_kilo(q)) }
    pub const fn from_hectokelvin(q: f32) -> Self { Self::si(SiUnit::from_hecto(q)) }
    pub const fn from_decakelvin(q: f32) -> Self { Self::si(SiUnit::from_deca(q)) }
    pub const fn from_kelvin(q: f32) -> Self { Self::si(SiUnit::from_base(q)) }
    pub const fn from_decikelvin(q: f32) -> Self { Self::si(SiUnit::from_deci(q)) }
    pub const fn from_centikelvin(q: f32) -> Self { Self::si(SiUnit::from_centi(q)) }
    pub const fn from_millikelvin(q: f32) -> Self { Self::si(SiUnit::from_milli(q)) }
    pub const fn from_microkelvin(q: f32) -> Self { Self::si(SiUnit::from_micro(q)) }
    pub const fn from_nanokelvin(q: f32) -> Self { Self::si(SiUnit::from_nano(q)) }
    pub const fn from_picokelvin(q: f32) -> Self { Self::si(SiUnit::from_pico(q)) }
    pub const fn from_femtokelvin(q: f32) -> Self { Self::si(SiUnit::from_femto(q)) }
    pub const fn from_attokelvin(q: f32) -> Self { Self::si(SiUnit::from_atto(q)) }
}

/// Non-consuming scalers.
impl TemperatureChange {
    pub const fn as_exakelvin(&self) -> f32 { self.base.as_exa() }
    pub const fn as_petakelvin(&self) -> f32 { self.base.as_peta() }
    pub const fn as_terakelvin(&self) -> f32 { self.base.as_tera() }
    pub const fn as_gigakelvin(&self) -> f32 { self.base.as_giga() }
    pub const fn as_megakelvin(&self) -> f32 { self.base.as_mega() }
    pub const fn as_kilokelvin(&self) -> f32 { self.base.as_kilo() }
    pub const fn as_hectokelvin(&self) -> f32 { self.base.as_hecto()}
    pub const fn as_decakelvin(&self) -> f32 { self.base.as_deca()}
    pub const fn as_kelvin(&self) -> f32 { self.base.as_base() }
    pub const fn as_decikelvin(&self) -> f32 { self.base.as_deci() }
    pub const fn as_centikelvin(&self) -> f32 { self.base.as_centi() }
    pub const fn as_millikelvin(&self) -> f32 { self.base.as_milli() }
    pub const fn as_microkelvin(&self) -> f32 { self.base.as_micro() }
    pub const fn as_nanokelvin(&self) -> f32 { self.base.as_nano() }
    pub const fn as_picokelvin(&self) -> f32 { self.base.as_pico() }
    pub const fn as_femtokelvin(&self) -> f32 { self.base.as_femto() }
    pub const fn as_attokelvin(&self) -> f32 { self.base.as_atto() }
}

/// Consuming scalers.
impl TemperatureChange {
    pub const fn into_exakelvin(self) -> f32 { self.base.into_exa() }
    pub const fn into_petakelvin(self) -> f32 { self.base.into_peta() }
    pub const fn into_terakelvin(self) -> f32 { self.base.into_tera() }
    pub const fn into_gigakelvin(self) -> f32 { self.base.into_giga() }
    pub const fn into_megakelvin(self) -> f32 { self.base.into_mega() }
    pub const fn into_kilokelvin(self) -> f32 { self.base.into_kilo() }
    pub const fn into_hectokelvin(self) -> f32 { self.base.into_hecto() }
    pub const fn into_decakelvin(self) -> f32 { self.base.into_deca() }
    pub const fn into_kelvin(self) -> f32 { self.base.into_base() }
    pub const fn into_decikelvin(self) -> f32 { self.base.into_deci() }
    pub const fn into_centikelvin(self) -> f32 { self.base.into_centi() }
    pub const fn into_millikelvin(self) -> f32 { self.base.into_milli() }
    pub const fn into_microkelvin(self) -> f32 { self.base.into_micro() }
    pub const fn into_nanokelvin(self) -> f32 { self.base.into_nano() }
    pub const fn into_picokelvin(self) -> f32 { self.base.into_pico() }
    pub const fn into_femtokelvin(self) -> f32 { self.base.into_femto() }
    pub const fn into_attokelvin(self) -> f32 { self.base.into_atto() }
}

impl From<TemperatureChange> for f32 {
    /// Converts the [`TemperatureChange`] into a [`f32`] in base units.
    fn from(u: TemperatureChange) -> Self {
        u.into_kelvin()
    }
}

/// Const arithmetic impls.
impl TemperatureChange {
    pub const fn rem(self, rhs: Self) -> Self { Self::si(self.base.rem(rhs.base)) }
    pub const fn neg(self) -> Self { Self::si(self.base.neg()) }
}

impl Rem for TemperatureChange {
    type Output = Self;
    fn rem(self, rhs: Self) -> Self::Output { self.rem(rhs) }
}

impl Neg for TemperatureChange {
    type Output = Self;
    fn neg(self) -> Self::Output { self.neg() }
}

impl TemperatureChange {
    pub const fn add<Rhs: Quantity>(self, rhs: Rhs) -> AddOutput<Self, Rhs>
    where TemperatureChangeDim: AddDim<Rhs::Dim>, <TemperatureChangeDim as AddDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::add(self, rhs) }

    pub const fn sub<Rhs: Quantity>(self, rhs: Rhs) -> SubOutput<Self, Rhs>
    where TemperatureChangeDim: SubDim<Rhs::Dim>, <TemperatureChangeDim as SubDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::sub(self, rhs) }
}

impl<R: Quantity> Add<R> for TemperatureChange
where TemperatureChangeDim: AddDim<R::Dim>, <TemperatureChangeDim as AddDim<R::Dim>>::Output: Dimension,
{
    type Output = AddOutput<Self, R>;
    fn add(self, rhs: R) -> Self::Output { TemperatureChange::add(self, rhs) }
}

impl<R: Quantity> Sub<R> for TemperatureChange
where TemperatureChangeDim: SubDim<R::Dim>, <TemperatureChangeDim as SubDim<R::Dim>>::Output: Dimension,
{
    type Output = SubOutput<Self, R>;
    fn sub(self, rhs: R) -> Self::Output { TemperatureChange::sub(self, rhs) }
}

impl TemperatureChange {
    pub const fn mul<Rhs: Quantity>(self, rhs: Rhs) -> MulOutput<Self, Rhs>
    where TemperatureChangeDim: MulDim<Rhs::Dim>, <TemperatureChangeDim as MulDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::mul(self, rhs) }
}

impl<R: Quantity> Mul<R> for TemperatureChange
where TemperatureChangeDim: MulDim<R::Dim>, <TemperatureChangeDim as MulDim<R::Dim>>::Output: Dimension,
{
    type Output = MulOutput<Self, R>;
    fn mul(self, rhs: R) -> Self::Output { TemperatureChange::mul(self, rhs) }
}

impl TemperatureChange {
    pub const fn div<Rhs: Quantity>(self, rhs: Rhs) -> DivOutput<Self, Rhs>
    where TemperatureChangeDim: DivDim<Rhs::Dim>, <TemperatureChangeDim as DivDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::div(self, rhs) }
}

impl<R: Quantity> Div<R> for TemperatureChange
where TemperatureChangeDim: DivDim<R::Dim>, <TemperatureChangeDim as DivDim<R::Dim>>::Output: Dimension,
{
    type Output = DivOutput<Self, R>;
    fn div(self, rhs: R) -> Self::Output { TemperatureChange::div(self, rhs) }
}

/// Celsius zone.
/// 
/// This is a nothingburger module because in regards to temperature change, there is no difference 
/// between kelvin and celsius. In other words, "10 degrees celsius warmer" is the same as "10 
/// kelvins warmer" since the only difference between them is the constant offset.
/// 
/// So, these methods are purely just aliases so you don't have to think about it in the public API.
pub(crate) mod celsius {
    use super::*;

    /// Consuming scalers for celsius.
    impl TemperatureChange {
        pub const fn into_exacelsius(self) -> f32 { self.into_exakelvin() }
        pub const fn into_petacelsius(self) -> f32 { self.into_petakelvin() }
        pub const fn into_teracelsius(self) -> f32 { self.into_terakelvin() }
        pub const fn into_gigacelsius(self) -> f32 { self.into_gigakelvin() }
        pub const fn into_megacelsius(self) -> f32 { self.into_megakelvin() }
        pub const fn into_kilocelsius(self) -> f32 { self.into_kilokelvin() }
        pub const fn into_hectocelsius(self) -> f32 { self.into_hectokelvin() }
        pub const fn into_decacelsius(self) -> f32 { self.into_decakelvin()}
        pub const fn into_celsius(self) -> f32 { self.into_kelvin() }
        pub const fn into_decicelsius(self) -> f32 { self.into_decikelvin() }
        pub const fn into_centicelsius(self) -> f32 { self.into_centikelvin() }
        pub const fn into_millicelsius(self) -> f32 { self.into_millikelvin() }
        pub const fn into_microcelsius(self) -> f32 { self.into_microkelvin() }
        pub const fn into_nanocelsius(self) -> f32 { self.into_nanokelvin() }
        pub const fn into_picocelsius(self) -> f32 { self.into_picokelvin() }
        pub const fn into_femtocelsius(self) -> f32 { self.into_femtokelvin() }
        pub const fn into_attocelsius(self) -> f32 { self.into_attokelvin() }
    }

    /// Non-consuming scalers for celsius.
    impl TemperatureChange {
        pub const fn as_exacelsius(&self) -> f32 { self.as_exakelvin() }
        pub const fn as_petacelsius(&self) -> f32 { self.as_petakelvin() }
        pub const fn as_teracelsius(&self) -> f32 { self.as_terakelvin() }
        pub const fn as_gigacelsius(&self) -> f32 { self.as_gigakelvin() }
        pub const fn as_megacelsius(&self) -> f32 { self.as_megakelvin() }
        pub const fn as_kilocelsius(&self) -> f32 { self.as_kilokelvin() }
        pub const fn as_hectocelsius(&self) -> f32 { self.as_hectokelvin() }
        pub const fn as_decacelsius(&self) -> f32 { self.as_decakelvin() }
        pub const fn as_celsius(&self) -> f32 { self.as_kelvin() }
        pub const fn as_decicelsius(&self) -> f32 { self.as_decikelvin() }
        pub const fn as_centicelsius(&self) -> f32 { self.as_centikelvin() }
        pub const fn as_millicelsius(&self) -> f32 { self.as_millikelvin() }
        pub const fn as_microcelsius(&self) -> f32 { self.as_microkelvin() }
        pub const fn as_nanocelsius(&self) -> f32 { self.as_nanokelvin() }
        pub const fn as_picocelsius(&self) -> f32 { self.as_picokelvin() }
        pub const fn as_femtocelsius(&self) -> f32 { self.as_femtokelvin() }
        pub const fn as_attocelsius(&self) -> f32 { self.as_attokelvin() }
    }

    /// Constructors for celsius.
    impl TemperatureChange {
        pub const fn from_exacelsius(q: f32) -> Self { Self::from_exakelvin(q) }
        pub const fn from_petacelsius(q: f32) -> Self { Self::from_petakelvin(q) }
        pub const fn from_teracelsius(q: f32) -> Self { Self::from_terakelvin(q) }
        pub const fn from_gigacelsius(q: f32) -> Self { Self::from_gigakelvin(q) }
        pub const fn from_megacelsius(q: f32) -> Self { Self::from_megakelvin(q) }
        pub const fn from_kilocelsius(q: f32) -> Self { Self::from_kilokelvin(q) }
        pub const fn from_hectocelsius(q: f32) -> Self { Self::from_hectokelvin(q) }
        pub const fn from_decacelsius(q: f32) -> Self { Self::from_decakelvin(q) }
        pub const fn from_celsius(q: f32) -> Self { Self::from_kelvin(q) }
        pub const fn from_decicelsius(q: f32) -> Self { Self::from_decikelvin(q) }
        pub const fn from_centicelsius(q: f32) -> Self { Self::from_centikelvin(q) }
        pub const fn from_millicelsius(q: f32) -> Self { Self::from_millikelvin(q) }
        pub const fn from_microcelsius(q: f32) -> Self { Self::from_microkelvin(q) }
        pub const fn from_nanocelsius(q: f32) -> Self { Self::from_nanokelvin(q) }
        pub const fn from_picocelsius(q: f32) -> Self { Self::from_picokelvin(q) }
        pub const fn from_femtocelsius(q: f32) -> Self { Self::from_femtokelvin(q) }
        pub const fn from_attocelsius(q: f32) -> Self { Self::from_attokelvin(q) }
    }
    
}