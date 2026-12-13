use crate::si::SiUnit;
use crate::dims::{CurrentDim, Quantity, Dimension, MulDim, MulOutput, DivDim, DivOutput};
use core::ops::{Mul, Div, Add, Sub, Rem, Neg};

/// Current.
#[repr(transparent)]
#[derive(Copy, Clone, Debug)]
pub struct Current { base: SiUnit<CurrentDim> }

impl core::fmt::Display for Current {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} A", self.as_amps())
    }
}

/// SAFETY: [Current] uses `#[repr(transparent)]` with an inner of type `SiUnit<Self::Dim>`
unsafe impl Quantity for Current { type Dim = CurrentDim; }
impl Dimension for CurrentDim { type Quantity = Current; }

/// Constructors.
impl Current {
    const fn si(q: SiUnit<CurrentDim>) -> Self { Self { base: q } }
    pub const fn from_exaamps(q: f32) -> Self { Self::si(SiUnit::from_exa(q)) }
    pub const fn from_petaamps(q: f32) -> Self { Self::si(SiUnit::from_peta(q)) }
    pub const fn from_teraamps(q: f32) -> Self { Self::si(SiUnit::from_tera(q)) }
    pub const fn from_gigaamps(q: f32) -> Self { Self::si(SiUnit::from_giga(q)) }
    pub const fn from_megaamps(q: f32) -> Self { Self::si(SiUnit::from_mega(q)) }
    pub const fn from_kiloamps(q: f32) -> Self { Self::si(SiUnit::from_kilo(q)) }
    pub const fn from_hectoamps(q: f32) -> Self { Self::si(SiUnit::from_hecto(q)) }
    pub const fn from_decaamps(q: f32) -> Self { Self::si(SiUnit::from_deca(q)) }
    pub const fn from_amps(q: f32) -> Self { Self::si(SiUnit::from_base(q)) }
    pub const fn from_deciamps(q: f32) -> Self { Self::si(SiUnit::from_deci(q)) }
    pub const fn from_centiamps(q: f32) -> Self { Self::si(SiUnit::from_centi(q)) }
    pub const fn from_milliamps(q: f32) -> Self { Self::si(SiUnit::from_milli(q)) }
    pub const fn from_microamps(q: f32) -> Self { Self::si(SiUnit::from_micro(q)) }
    pub const fn from_nanoamps(q: f32) -> Self { Self::si(SiUnit::from_nano(q)) }
    pub const fn from_picoamps(q: f32) -> Self { Self::si(SiUnit::from_pico(q)) }
    pub const fn from_femtoamps(q: f32) -> Self { Self::si(SiUnit::from_femto(q)) }
    pub const fn from_attoamps(q: f32) -> Self { Self::si(SiUnit::from_atto(q)) }
}

/// Non-consuming scalers.
impl Current {
    pub const fn as_exaamps(&self) -> f32 { self.base.as_exa() }
    pub const fn as_petaamps(&self) -> f32 { self.base.as_peta() }
    pub const fn as_teraamps(&self) -> f32 { self.base.as_tera() }
    pub const fn as_gigaamps(&self) -> f32 { self.base.as_giga() }
    pub const fn as_megaamps(&self) -> f32 { self.base.as_mega() }
    pub const fn as_kiloamps(&self) -> f32 { self.base.as_kilo() }
    pub const fn as_hectoamps(&self) -> f32 { self.base.as_hecto()}
    pub const fn as_decaamps(&self) -> f32 { self.base.as_deca()}
    pub const fn as_amps(&self) -> f32 { self.base.as_base() }
    pub const fn as_deciamps(&self) -> f32 { self.base.as_deci() }
    pub const fn as_centiamps(&self) -> f32 { self.base.as_centi() }
    pub const fn as_milliamps(&self) -> f32 { self.base.as_milli() }
    pub const fn as_microamps(&self) -> f32 { self.base.as_micro() }
    pub const fn as_nanoamps(&self) -> f32 { self.base.as_nano() }
    pub const fn as_picoamps(&self) -> f32 { self.base.as_pico() }
    pub const fn as_femtoamps(&self) -> f32 { self.base.as_femto() }
    pub const fn as_attoamps(&self) -> f32 { self.base.as_atto() }
}

/// Consuming scalers.
impl Current {
    pub const fn into_exaamps(self) -> f32 { self.base.into_exa() }
    pub const fn into_petaamps(self) -> f32 { self.base.into_peta() }
    pub const fn into_teraamps(self) -> f32 { self.base.into_tera() }
    pub const fn into_gigaamps(self) -> f32 { self.base.into_giga() }
    pub const fn into_megaamps(self) -> f32 { self.base.into_mega() }
    pub const fn into_kiloamps(self) -> f32 { self.base.into_kilo() }
    pub const fn into_hectoamps(self) -> f32 { self.base.into_hecto() }
    pub const fn into_decaamps(self) -> f32 { self.base.into_deca() }
    pub const fn into_amps(self) -> f32 { self.base.into_base() }
    pub const fn into_deciamps(self) -> f32 { self.base.into_deci() }
    pub const fn into_centiamps(self) -> f32 { self.base.into_centi() }
    pub const fn into_milliamps(self) -> f32 { self.base.into_milli() }
    pub const fn into_microamps(self) -> f32 { self.base.into_micro() }
    pub const fn into_nanoamps(self) -> f32 { self.base.into_nano() }
    pub const fn into_picoamps(self) -> f32 { self.base.into_pico() }
    pub const fn into_femtoamps(self) -> f32 { self.base.into_femto() }
    pub const fn into_attoamps(self) -> f32 { self.base.into_atto() }
}

impl From<Current> for f32 {
    /// Converts the [`Current`] into a [`f32`] in base units.
    fn from(u: Current) -> Self {
        u.into_amps()
    }
}

/// Scaling impls.
impl Current {
    pub const fn scale(self, rhs: f32) -> Self { Self::si(self.base.scale(rhs)) }
    pub const fn unscale(self, rhs: f32) -> Self { Self::si(self.base.unscale(rhs)) }
}

/// Const arithmetic impls.
impl Current {
    pub const fn add(self, rhs: Self) -> Self { Self::si(self.base.add(rhs.base)) }
    pub const fn sub(self, rhs: Self) -> Self { Self::si(self.base.sub(rhs.base)) }
    pub const fn rem(self, rhs: Self) -> Self { Self::si(self.base.rem(rhs.base)) }
    pub const fn neg(self) -> Self { Self::si(self.base.neg()) }
}

impl Add for Current {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output { self.add(rhs) }
}

impl Sub for Current {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output { self.sub(rhs) }
}

impl Rem for Current {
    type Output = Self;
    fn rem(self, rhs: Self) -> Self::Output { self.rem(rhs) }
}

impl Neg for Current {
    type Output = Self;
    fn neg(self) -> Self::Output { self.neg() }
}

impl Current {
    pub const fn mul<Rhs: Quantity>(self, rhs: Rhs) -> MulOutput<Self, Rhs>
    where CurrentDim: MulDim<Rhs::Dim>, <CurrentDim as MulDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::mul(self, rhs) }
}

impl<R: Quantity> Mul<R> for Current
where CurrentDim: MulDim<R::Dim>, <CurrentDim as MulDim<R::Dim>>::Output: Dimension,
{
    type Output = MulOutput<Self, R>;
    fn mul(self, rhs: R) -> Self::Output { Current::mul(self, rhs) }
}

impl Current {
    pub const fn div<Rhs: Quantity>(self, rhs: Rhs) -> DivOutput<Self, Rhs>
    where CurrentDim: DivDim<Rhs::Dim>, <CurrentDim as DivDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::div(self, rhs) }
}

impl<R: Quantity> Div<R> for Current
where CurrentDim: DivDim<R::Dim>, <CurrentDim as DivDim<R::Dim>>::Output: Dimension,
{
    type Output = DivOutput<Self, R>;
    fn div(self, rhs: R) -> Self::Output { Current::div(self, rhs) }
}