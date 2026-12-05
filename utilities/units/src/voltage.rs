use crate::si::SiUnit;
use crate::dims::{VoltageDim, Quantity, Dimension, MulDim, MulOutput, DivDim, DivOutput};
use core::ops::{Mul, Div, Add, Sub, Rem, Neg};

/// Electric potential.
#[repr(transparent)]
#[derive(Copy, Clone, Debug)]
pub struct Voltage { base: SiUnit<VoltageDim> }

impl core::fmt::Display for Voltage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} V", self.as_volts())
    }
}

/// SAFETY: [Voltage] uses `#[repr(transparent)]` with an inner of type `SiUnit<Self::Dim>`
unsafe impl Quantity for Voltage { type Dim = VoltageDim; }
impl Dimension for VoltageDim { type Quantity = Voltage; }

/// Constructors.
impl Voltage {
    const fn si(q: SiUnit<VoltageDim>) -> Self { Self { base: q } }
    pub const fn from_exavolts(q: f32) -> Self { Self::si(SiUnit::from_exa(q)) }
    pub const fn from_petavolts(q: f32) -> Self { Self::si(SiUnit::from_peta(q)) }
    pub const fn from_teravolts(q: f32) -> Self { Self::si(SiUnit::from_tera(q)) }
    pub const fn from_gigavolts(q: f32) -> Self { Self::si(SiUnit::from_giga(q)) }
    pub const fn from_megavolts(q: f32) -> Self { Self::si(SiUnit::from_mega(q)) }
    pub const fn from_kilovolts(q: f32) -> Self { Self::si(SiUnit::from_kilo(q)) }
    pub const fn from_hectovolts(q: f32) -> Self { Self::si(SiUnit::from_hecto(q)) }
    pub const fn from_decavolts(q: f32) -> Self { Self::si(SiUnit::from_deca(q)) }
    pub const fn from_volts(q: f32) -> Self { Self::si(SiUnit::from_base(q)) }
    pub const fn from_decivolts(q: f32) -> Self { Self::si(SiUnit::from_deci(q)) }
    pub const fn from_centivolts(q: f32) -> Self { Self::si(SiUnit::from_centi(q)) }
    pub const fn from_millivolts(q: f32) -> Self { Self::si(SiUnit::from_milli(q)) }
    pub const fn from_microvolts(q: f32) -> Self { Self::si(SiUnit::from_micro(q)) }
    pub const fn from_nanovolts(q: f32) -> Self { Self::si(SiUnit::from_nano(q)) }
    pub const fn from_picovolts(q: f32) -> Self { Self::si(SiUnit::from_pico(q)) }
    pub const fn from_femtovolts(q: f32) -> Self { Self::si(SiUnit::from_femto(q)) }
    pub const fn from_attovolts(q: f32) -> Self { Self::si(SiUnit::from_atto(q)) }
}

/// Non-consuming scalers.
impl Voltage {
    pub const fn as_exavolts(&self) -> f32 { self.base.as_exa() }
    pub const fn as_petavolts(&self) -> f32 { self.base.as_peta() }
    pub const fn as_teravolts(&self) -> f32 { self.base.as_tera() }
    pub const fn as_gigavolts(&self) -> f32 { self.base.as_giga() }
    pub const fn as_megavolts(&self) -> f32 { self.base.as_mega() }
    pub const fn as_kilovolts(&self) -> f32 { self.base.as_kilo() }
    pub const fn as_hectovolts(&self) -> f32 { self.base.as_hecto()}
    pub const fn as_decavolts(&self) -> f32 { self.base.as_deca()}
    pub const fn as_volts(&self) -> f32 { self.base.as_base() }
    pub const fn as_decivolts(&self) -> f32 { self.base.as_deci() }
    pub const fn as_centivolts(&self) -> f32 { self.base.as_centi() }
    pub const fn as_millivolts(&self) -> f32 { self.base.as_milli() }
    pub const fn as_microvolts(&self) -> f32 { self.base.as_micro() }
    pub const fn as_nanovolts(&self) -> f32 { self.base.as_nano() }
    pub const fn as_picovolts(&self) -> f32 { self.base.as_pico() }
    pub const fn as_femtovolts(&self) -> f32 { self.base.as_femto() }
    pub const fn as_attovolts(&self) -> f32 { self.base.as_atto() }
}

/// Consuming scalers.
impl Voltage {
    pub const fn into_exavolts(self) -> f32 { self.base.into_exa() }
    pub const fn into_petavolts(self) -> f32 { self.base.into_peta() }
    pub const fn into_teravolts(self) -> f32 { self.base.into_tera() }
    pub const fn into_gigavolts(self) -> f32 { self.base.into_giga() }
    pub const fn into_megavolts(self) -> f32 { self.base.into_mega() }
    pub const fn into_kilovolts(self) -> f32 { self.base.into_kilo() }
    pub const fn into_hectovolts(self) -> f32 { self.base.into_hecto() }
    pub const fn into_decavolts(self) -> f32 { self.base.into_deca() }
    pub const fn into_volts(self) -> f32 { self.base.into_base() }
    pub const fn into_decivolts(self) -> f32 { self.base.into_deci() }
    pub const fn into_centivolts(self) -> f32 { self.base.into_centi() }
    pub const fn into_millivolts(self) -> f32 { self.base.into_milli() }
    pub const fn into_microvolts(self) -> f32 { self.base.into_micro() }
    pub const fn into_nanovolts(self) -> f32 { self.base.into_nano() }
    pub const fn into_picovolts(self) -> f32 { self.base.into_pico() }
    pub const fn into_femtovolts(self) -> f32 { self.base.into_femto() }
    pub const fn into_attovolts(self) -> f32 { self.base.into_atto() }
}

impl From<Voltage> for f32 {
    /// Converts the [`Voltage`] into a [`f32`] in base units.
    fn from(u: Voltage) -> Self {
        u.into_volts()
    }
}

/// Scaling impls.
impl Voltage {
    pub const fn scale(self, rhs: f32) -> Self { Self::si(self.base.scale(rhs)) }
    pub const fn unscale(self, rhs: f32) -> Self { Self::si(self.base.unscale(rhs)) }
}

/// Const arithmetic impls.
impl Voltage {
    pub const fn add(self, rhs: Self) -> Self { Self::si(self.base.add(rhs.base)) }
    pub const fn sub(self, rhs: Self) -> Self { Self::si(self.base.sub(rhs.base)) }
    pub const fn rem(self, rhs: Self) -> Self { Self::si(self.base.rem(rhs.base)) }
    pub const fn neg(self) -> Self { Self::si(self.base.neg()) }
}

impl Add for Voltage {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output { self.add(rhs) }
}

impl Sub for Voltage {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output { self.sub(rhs) }
}

impl Rem for Voltage {
    type Output = Self;
    fn rem(self, rhs: Self) -> Self::Output { self.rem(rhs) }
}

impl Neg for Voltage {
    type Output = Self;
    fn neg(self) -> Self::Output { self.neg() }
}

impl Voltage {
    pub const fn mul<Rhs: Quantity>(self, rhs: Rhs) -> MulOutput<Self, Rhs>
    where VoltageDim: MulDim<Rhs::Dim>, <VoltageDim as MulDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::mul(self, rhs) }
}

impl<R: Quantity> Mul<R> for Voltage
where VoltageDim: MulDim<R::Dim>, <VoltageDim as MulDim<R::Dim>>::Output: Dimension,
{
    type Output = MulOutput<Self, R>;
    fn mul(self, rhs: R) -> Self::Output { Voltage::mul(self, rhs) }
}

impl Voltage {
    pub const fn div<Rhs: Quantity>(self, rhs: Rhs) -> DivOutput<Self, Rhs>
    where VoltageDim: DivDim<Rhs::Dim>, <VoltageDim as DivDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::div(self, rhs) }
}

impl<R: Quantity> Div<R> for Voltage
where VoltageDim: DivDim<R::Dim>, <VoltageDim as DivDim<R::Dim>>::Output: Dimension,
{
    type Output = DivOutput<Self, R>;
    fn div(self, rhs: R) -> Self::Output { Voltage::div(self, rhs) }
}