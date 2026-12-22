use crate::si::SiUnit;
use crate::dims::{TemperatureDim, Quantity, Dimension, MulDim, MulOutput, DivDim, DivOutput, AddDim, SubDim, AddOutput, SubOutput};
use core::ops::{Mul, Div, Add, Sub};

/// A single temperature point.
/// 
/// ### Warning
/// This is not the same as [`crate::TemperatureChange`].
#[repr(transparent)]
#[derive(Copy, Clone, Debug)]
pub struct Temperature { base: SiUnit<TemperatureDim> }

impl core::fmt::Display for Temperature {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} °C", self.as_celsius())
    }
}

/// SAFETY: [Temperature] uses `#[repr(transparent)]` with an inner of type `SiUnit<Self::Dim>`
unsafe impl Quantity for Temperature { type Dim = TemperatureDim; }
impl Dimension for TemperatureDim { type Quantity = Temperature; }

/// Constructors.
impl Temperature {
    const fn si(q: SiUnit<TemperatureDim>) -> Self { Self { base: q } }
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
impl Temperature {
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
impl Temperature {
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

impl From<Temperature> for f32 {
    /// Converts the [`Temperature`] into a [`f32`] in base units.
    fn from(u: Temperature) -> Self {
        u.into_kelvin()
    }
}

impl Temperature {
    pub const fn add<Rhs: Quantity>(self, rhs: Rhs) -> AddOutput<Self, Rhs>
    where TemperatureDim: AddDim<Rhs::Dim>, <TemperatureDim as AddDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::add(self, rhs) }

    pub const fn sub<Rhs: Quantity>(self, rhs: Rhs) -> SubOutput<Self, Rhs>
    where TemperatureDim: SubDim<Rhs::Dim>, <TemperatureDim as SubDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::sub(self, rhs) }
}

impl<R: Quantity> Add<R> for Temperature
where TemperatureDim: AddDim<R::Dim>, <TemperatureDim as AddDim<R::Dim>>::Output: Dimension,
{
    type Output = AddOutput<Self, R>;
    fn add(self, rhs: R) -> Self::Output { Temperature::add(self, rhs) }
}

impl<R: Quantity> Sub<R> for Temperature
where TemperatureDim: SubDim<R::Dim>, <TemperatureDim as SubDim<R::Dim>>::Output: Dimension,
{
    type Output = SubOutput<Self, R>;
    fn sub(self, rhs: R) -> Self::Output { Temperature::sub(self, rhs) }
}

impl Temperature {
    pub const fn mul<Rhs: Quantity>(self, rhs: Rhs) -> MulOutput<Self, Rhs>
    where TemperatureDim: MulDim<Rhs::Dim>, <TemperatureDim as MulDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::mul(self, rhs) }
}

impl<R: Quantity> Mul<R> for Temperature
where TemperatureDim: MulDim<R::Dim>, <TemperatureDim as MulDim<R::Dim>>::Output: Dimension,
{
    type Output = MulOutput<Self, R>;
    fn mul(self, rhs: R) -> Self::Output { Temperature::mul(self, rhs) }
}

impl Temperature {
    pub const fn div<Rhs: Quantity>(self, rhs: Rhs) -> DivOutput<Self, Rhs>
    where TemperatureDim: DivDim<Rhs::Dim>, <TemperatureDim as DivDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::div(self, rhs) }
}

impl<R: Quantity> Div<R> for Temperature
where TemperatureDim: DivDim<R::Dim>, <TemperatureDim as DivDim<R::Dim>>::Output: Dimension,
{
    type Output = DivOutput<Self, R>;
    fn div(self, rhs: R) -> Self::Output { Temperature::div(self, rhs) }
}

/// Mean average impls.
impl Temperature {
    /// Returns the mean of `temps`, or `None` if `temps` is empty.
    pub const fn means(temps: &[Temperature]) -> Option<Self> {
        if temps.is_empty() { return None; }
        let reference = temps[0].as_kelvin();
        let mut total_change = 0.0_f32;
        let mut i = 1;
        while i < temps.len() {
            total_change += temps[i].as_kelvin() - reference;
            i += 1;
        }
        Some(Self::from_kelvin(reference + total_change / temps.len() as f32))
    }

    /// Computes the mean of `self` with `temp`.
    pub const fn mean(&self, temp: &Temperature) -> Temperature {
        Self::from_kelvin(self.as_kelvin().midpoint(temp.as_kelvin()))
    }
}

/// Celsius zone.
pub(crate) mod celsius {
    use super::*;

    /// Private struct that models celsius. This is just a collection of helpers we use internally to add celsius to the main `Temperature` struct.
    struct Celsius { celsius: SiUnit<TemperatureDim> }
    impl Celsius {
        pub const fn from_kelvin(k: &Temperature) -> Self { Self { celsius: SiUnit::from_base(k.as_kelvin() - 273.15_f32) } }
        pub const fn into_kelvin(self) -> Temperature { Temperature::from_kelvin(self.into_celsius() + 273.15) }
    }

    impl Celsius {
        const fn si(q: SiUnit<TemperatureDim>) -> Self { Self { celsius: q } }
        pub const fn from_exacelsius(q: f32) -> Self { Self::si(SiUnit::from_exa(q)) }
        pub const fn from_petacelsius(q: f32) -> Self { Self::si(SiUnit::from_peta(q)) }
        pub const fn from_teracelsius(q: f32) -> Self { Self::si(SiUnit::from_tera(q)) }
        pub const fn from_gigacelsius(q: f32) -> Self { Self::si(SiUnit::from_giga(q)) }
        pub const fn from_megacelsius(q: f32) -> Self { Self::si(SiUnit::from_mega(q)) }
        pub const fn from_kilocelsius(q: f32) -> Self { Self::si(SiUnit::from_kilo(q)) }
        pub const fn from_hectocelsius(q: f32) -> Self { Self::si(SiUnit::from_hecto(q)) }
        pub const fn from_decacelsius(q: f32) -> Self { Self::si(SiUnit::from_deca(q)) }
        pub const fn from_celsius(q: f32) -> Self { Self::si(SiUnit::from_base(q)) }
        pub const fn from_decicelsius(q: f32) -> Self { Self::si(SiUnit::from_deci(q)) }
        pub const fn from_centicelsius(q: f32) -> Self { Self::si(SiUnit::from_centi(q)) }
        pub const fn from_millicelsius(q: f32) -> Self { Self::si(SiUnit::from_milli(q)) }
        pub const fn from_microcelsius(q: f32) -> Self { Self::si(SiUnit::from_micro(q)) }
        pub const fn from_nanocelsius(q: f32) -> Self { Self::si(SiUnit::from_nano(q)) }
        pub const fn from_picocelsius(q: f32) -> Self { Self::si(SiUnit::from_pico(q)) }
        pub const fn from_femtocelsius(q: f32) -> Self { Self::si(SiUnit::from_femto(q)) }
        pub const fn from_attocelsius(q: f32) -> Self { Self::si(SiUnit::from_atto(q)) }
    }

    /// Constructors for celsius.
    impl Temperature {
        pub const fn from_exacelsius(q: f32) -> Self { Celsius::from_exacelsius(q).into_kelvin() }
        pub const fn from_petacelsius(q: f32) -> Self { Celsius::from_petacelsius(q).into_kelvin() }
        pub const fn from_teracelsius(q: f32) -> Self { Celsius::from_teracelsius(q).into_kelvin() }
        pub const fn from_gigacelsius(q: f32) -> Self { Celsius::from_gigacelsius(q).into_kelvin() }
        pub const fn from_megacelsius(q: f32) -> Self { Celsius::from_megacelsius(q).into_kelvin() }
        pub const fn from_kilocelsius(q: f32) -> Self { Celsius::from_kilocelsius(q).into_kelvin() }
        pub const fn from_hectocelsius(q: f32) -> Self { Celsius::from_hectocelsius(q).into_kelvin() }
        pub const fn from_decacelsius(q: f32) -> Self { Celsius::from_decacelsius(q).into_kelvin() }
        pub const fn from_celsius(q: f32) -> Self { Celsius::from_celsius(q).into_kelvin() }
        pub const fn from_decicelsius(q: f32) -> Self { Celsius::from_decicelsius(q).into_kelvin() }
        pub const fn from_centicelsius(q: f32) -> Self { Celsius::from_centicelsius(q).into_kelvin() }
        pub const fn from_millicelsius(q: f32) -> Self { Celsius::from_millicelsius(q).into_kelvin() }
        pub const fn from_microcelsius(q: f32) -> Self { Celsius::from_microcelsius(q).into_kelvin() }
        pub const fn from_nanocelsius(q: f32) -> Self { Celsius::from_nanocelsius(q).into_kelvin() }
        pub const fn from_picocelsius(q: f32) -> Self { Celsius::from_picocelsius(q).into_kelvin() }
        pub const fn from_femtocelsius(q: f32) -> Self { Celsius::from_femtocelsius(q).into_kelvin() }
        pub const fn from_attocelsius(q: f32) -> Self { Celsius::from_attocelsius(q).into_kelvin() }
    }

    impl Celsius {
        pub const fn as_exacelsius(&self) -> f32 { self.celsius.as_exa() }
        pub const fn as_petacelsius(&self) -> f32 { self.celsius.as_peta() }
        pub const fn as_teracelsius(&self) -> f32 { self.celsius.as_tera() }
        pub const fn as_gigacelsius(&self) -> f32 { self.celsius.as_giga() }
        pub const fn as_megacelsius(&self) -> f32 { self.celsius.as_mega() }
        pub const fn as_kilocelsius(&self) -> f32 { self.celsius.as_kilo() }
        pub const fn as_hectocelsius(&self) -> f32 { self.celsius.as_hecto()}
        pub const fn as_decacelsius(&self) -> f32 { self.celsius.as_deca()}
        pub const fn as_celsius(&self) -> f32 { self.celsius.as_base() }
        pub const fn as_decicelsius(&self) -> f32 { self.celsius.as_deci() }
        pub const fn as_centicelsius(&self) -> f32 { self.celsius.as_centi() }
        pub const fn as_millicelsius(&self) -> f32 { self.celsius.as_milli() }
        pub const fn as_microcelsius(&self) -> f32 { self.celsius.as_micro() }
        pub const fn as_nanocelsius(&self) -> f32 { self.celsius.as_nano() }
        pub const fn as_picocelsius(&self) -> f32 { self.celsius.as_pico() }
        pub const fn as_femtocelsius(&self) -> f32 { self.celsius.as_femto() }
        pub const fn as_attocelsius(&self) -> f32 { self.celsius.as_atto() }
    }

    /// Non-consuming scalers for celsius.
    impl Temperature {
        pub const fn as_exacelsius(&self) -> f32 { Celsius::from_kelvin(&self).as_exacelsius() }
        pub const fn as_petacelsius(&self) -> f32 { Celsius::from_kelvin(&self).as_petacelsius() }
        pub const fn as_teracelsius(&self) -> f32 { Celsius::from_kelvin(&self).as_teracelsius() }
        pub const fn as_gigacelsius(&self) -> f32 { Celsius::from_kelvin(&self).as_gigacelsius() }
        pub const fn as_megacelsius(&self) -> f32 { Celsius::from_kelvin(&self).as_megacelsius() }
        pub const fn as_kilocelsius(&self) -> f32 { Celsius::from_kelvin(&self).as_kilocelsius() }
        pub const fn as_hectocelsius(&self) -> f32 { Celsius::from_kelvin(&self).as_hectocelsius() }
        pub const fn as_decacelsius(&self) -> f32 { Celsius::from_kelvin(&self).as_decacelsius() }
        pub const fn as_celsius(&self) -> f32 { Celsius::from_kelvin(self).as_celsius() }
        pub const fn as_decicelsius(&self) -> f32 { Celsius::from_kelvin(self).as_decicelsius() }
        pub const fn as_centicelsius(&self) -> f32 { Celsius::from_kelvin(&self).as_centicelsius() }
        pub const fn as_millicelsius(&self) -> f32 { Celsius::from_kelvin(&self).as_millicelsius() }
        pub const fn as_microcelsius(&self) -> f32 { Celsius::from_kelvin(&self).as_microcelsius() }
        pub const fn as_nanocelsius(&self) -> f32 { Celsius::from_kelvin(&self).as_nanocelsius() }
        pub const fn as_picocelsius(&self) -> f32 { Celsius::from_kelvin(&self).as_picocelsius() }
        pub const fn as_femtocelsius(&self) -> f32 { Celsius::from_kelvin(&self).as_femtocelsius() }
        pub const fn as_attocelsius(&self) -> f32 { Celsius::from_kelvin(&self).as_attocelsius() }
    }

    impl Celsius {
        pub const fn into_exacelsius(self) -> f32 { self.celsius.into_exa() }
        pub const fn into_petacelsius(self) -> f32 { self.celsius.into_peta() }
        pub const fn into_teracelsius(self) -> f32 { self.celsius.into_tera() }
        pub const fn into_gigacelsius(self) -> f32 { self.celsius.into_giga() }
        pub const fn into_megacelsius(self) -> f32 { self.celsius.into_mega() }
        pub const fn into_kilocelsius(self) -> f32 { self.celsius.into_kilo() }
        pub const fn into_hectocelsius(self) -> f32 { self.celsius.into_hecto() }
        pub const fn into_decacelsius(self) -> f32 { self.celsius.into_deca() }
        pub const fn into_celsius(self) -> f32 { self.celsius.into_base() }
        pub const fn into_decicelsius(self) -> f32 { self.celsius.into_deci() }
        pub const fn into_centicelsius(self) -> f32 { self.celsius.into_centi() }
        pub const fn into_millicelsius(self) -> f32 { self.celsius.into_milli() }
        pub const fn into_microcelsius(self) -> f32 { self.celsius.into_micro() }
        pub const fn into_nanocelsius(self) -> f32 { self.celsius.into_nano() }
        pub const fn into_picocelsius(self) -> f32 { self.celsius.into_pico() }
        pub const fn into_femtocelsius(self) -> f32 { self.celsius.into_femto() }
        pub const fn into_attocelsius(self) -> f32 { self.celsius.into_atto() }
    }

    /// Consuming scalers for celsius.
    impl Temperature {
        pub const fn into_exacelsius(self) -> f32 { Celsius::from_kelvin(&self).into_exacelsius() }
        pub const fn into_petacelsius(self) -> f32 { Celsius::from_kelvin(&self).into_petacelsius() }
        pub const fn into_teracelsius(self) -> f32 { Celsius::from_kelvin(&self).into_teracelsius() }
        pub const fn into_gigacelsius(self) -> f32 { Celsius::from_kelvin(&self).into_gigacelsius() }
        pub const fn into_megacelsius(self) -> f32 { Celsius::from_kelvin(&self).into_megacelsius() }
        pub const fn into_kilocelsius(self) -> f32 { Celsius::from_kelvin(&self).into_kilocelsius() }
        pub const fn into_hectocelsius(self) -> f32 { Celsius::from_kelvin(&self).into_hectocelsius() }
        pub const fn into_decacelsius(self) -> f32 { Celsius::from_kelvin(&self).into_decacelsius() }
        pub const fn into_celsius(self) -> f32 { Celsius::from_kelvin(&self).into_celsius() }
        pub const fn into_decicelsius(self) -> f32 { Celsius::from_kelvin(&self).into_decicelsius() }
        pub const fn into_centicelsius(self) -> f32 { Celsius::from_kelvin(&self).into_centicelsius() }
        pub const fn into_millicelsius(self) -> f32 { Celsius::from_kelvin(&self).into_millicelsius() }
        pub const fn into_microcelsius(self) -> f32 { Celsius::from_kelvin(&self).into_microcelsius() }
        pub const fn into_nanocelsius(self) -> f32 { Celsius::from_kelvin(&self).into_nanocelsius() }
        pub const fn into_picocelsius(self) -> f32 { Celsius::from_kelvin(&self).into_picocelsius() }
        pub const fn into_femtocelsius(self) -> f32 { Celsius::from_kelvin(&self).into_femtocelsius() }
        pub const fn into_attocelsius(self) -> f32 { Celsius::from_kelvin(&self).into_attocelsius() }
    }
}