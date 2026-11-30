use crate::si::SiUnit;
use crate::dims::{PowerDim, Quantity, Dimension, MulDim, MulOutput, DivDim, DivOutput};
use core::ops::{Mul, Div, Add, Sub, Rem, Neg};

/// Power.
#[repr(transparent)]
#[derive(Copy, Clone, Debug)]
pub struct Power { base: SiUnit<PowerDim> }

impl core::fmt::Display for Power {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} W", self.as_watts())
    }
}

/// SAFETY: [Power] uses `#[repr(transparent)]` with an inner of type `SiUnit<Self::Dim>`
unsafe impl Quantity for Power { type Dim = PowerDim; }
impl Dimension for PowerDim { type Quantity = Power; }

/// Constructors.
impl Power {
    const fn si(q: SiUnit<PowerDim>) -> Self { Self { base: q } }
    pub const fn from_exawatts(q: f32) -> Self { Self::si(SiUnit::from_exa(q)) }
    pub const fn from_petawatts(q: f32) -> Self { Self::si(SiUnit::from_peta(q)) }
    pub const fn from_terawatts(q: f32) -> Self { Self::si(SiUnit::from_tera(q)) }
    pub const fn from_gigawatts(q: f32) -> Self { Self::si(SiUnit::from_giga(q)) }
    pub const fn from_megawatts(q: f32) -> Self { Self::si(SiUnit::from_mega(q)) }
    pub const fn from_kilowatts(q: f32) -> Self { Self::si(SiUnit::from_kilo(q)) }
    pub const fn from_hectowatts(q: f32) -> Self { Self::si(SiUnit::from_hecto(q)) }
    pub const fn from_decawatts(q: f32) -> Self { Self::si(SiUnit::from_deca(q)) }
    pub const fn from_watts(q: f32) -> Self { Self::si(SiUnit::from_base(q)) }
    pub const fn from_deciwatts(q: f32) -> Self { Self::si(SiUnit::from_deci(q)) }
    pub const fn from_centiwatts(q: f32) -> Self { Self::si(SiUnit::from_centi(q)) }
    pub const fn from_milliwatts(q: f32) -> Self { Self::si(SiUnit::from_milli(q)) }
    pub const fn from_microwatts(q: f32) -> Self { Self::si(SiUnit::from_micro(q)) }
    pub const fn from_nanowatts(q: f32) -> Self { Self::si(SiUnit::from_nano(q)) }
    pub const fn from_picowatts(q: f32) -> Self { Self::si(SiUnit::from_pico(q)) }
    pub const fn from_femtowatts(q: f32) -> Self { Self::si(SiUnit::from_femto(q)) }
    pub const fn from_attowatts(q: f32) -> Self { Self::si(SiUnit::from_atto(q)) }
}

/// Non-consuming scalers.
impl Power {
    pub const fn as_exawatts(&self) -> f32 { self.base.as_exa() }
    pub const fn as_petawatts(&self) -> f32 { self.base.as_peta() }
    pub const fn as_terawatts(&self) -> f32 { self.base.as_tera() }
    pub const fn as_gigawatts(&self) -> f32 { self.base.as_giga() }
    pub const fn as_megawatts(&self) -> f32 { self.base.as_mega() }
    pub const fn as_kilowatts(&self) -> f32 { self.base.as_kilo() }
    pub const fn as_hectowatts(&self) -> f32 { self.base.as_hecto()}
    pub const fn as_decawatts(&self) -> f32 { self.base.as_deca()}
    pub const fn as_watts(&self) -> f32 { self.base.as_base() }
    pub const fn as_deciwatts(&self) -> f32 { self.base.as_deci() }
    pub const fn as_centiwatts(&self) -> f32 { self.base.as_centi() }
    pub const fn as_milliwatts(&self) -> f32 { self.base.as_milli() }
    pub const fn as_microwatts(&self) -> f32 { self.base.as_micro() }
    pub const fn as_nanowatts(&self) -> f32 { self.base.as_nano() }
    pub const fn as_picowatts(&self) -> f32 { self.base.as_pico() }
    pub const fn as_femtowatts(&self) -> f32 { self.base.as_femto() }
    pub const fn as_attowatts(&self) -> f32 { self.base.as_atto() }
}

/// Consuming scalers.
impl Power {
    pub const fn into_exawatts(self) -> f32 { self.base.into_exa() }
    pub const fn into_petawatts(self) -> f32 { self.base.into_peta() }
    pub const fn into_terawatts(self) -> f32 { self.base.into_tera() }
    pub const fn into_gigawatts(self) -> f32 { self.base.into_giga() }
    pub const fn into_megawatts(self) -> f32 { self.base.into_mega() }
    pub const fn into_kilowatts(self) -> f32 { self.base.into_kilo() }
    pub const fn into_hectowatts(self) -> f32 { self.base.into_hecto() }
    pub const fn into_decawatts(self) -> f32 { self.base.into_deca() }
    pub const fn into_watts(self) -> f32 { self.base.into_base() }
    pub const fn into_deciwatts(self) -> f32 { self.base.into_deci() }
    pub const fn into_centiwatts(self) -> f32 { self.base.into_centi() }
    pub const fn into_milliwatts(self) -> f32 { self.base.into_milli() }
    pub const fn into_microwatts(self) -> f32 { self.base.into_micro() }
    pub const fn into_nanowatts(self) -> f32 { self.base.into_nano() }
    pub const fn into_picowatts(self) -> f32 { self.base.into_pico() }
    pub const fn into_femtowatts(self) -> f32 { self.base.into_femto() }
    pub const fn into_attowatts(self) -> f32 { self.base.into_atto() }
}

impl From<Power> for f32 {
    /// Converts the [`Power`] into a [`f32`] in base units.
    fn from(u: Power) -> Self {
        u.into_watts()
    }
}

/// Scaling impls.
impl Power {
    pub const fn scale(self, rhs: f32) -> Self { Self::si(self.base.scale(rhs)) }
    pub const fn unscale(self, rhs: f32) -> Self { Self::si(self.base.unscale(rhs)) }
}

/// Const arithmetic impls.
impl Power {
    pub const fn add(self, rhs: Self) -> Self { Self::si(self.base.add(rhs.base)) }
    pub const fn sub(self, rhs: Self) -> Self { Self::si(self.base.sub(rhs.base)) }
    pub const fn rem(self, rhs: Self) -> Self { Self::si(self.base.rem(rhs.base)) }
    pub const fn neg(self) -> Self { Self::si(self.base.neg()) }
}

impl Add for Power {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output { self.add(rhs) }
}

impl Sub for Power {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output { self.sub(rhs) }
}

impl Rem for Power {
    type Output = Self;
    fn rem(self, rhs: Self) -> Self::Output { self.rem(rhs) }
}

impl Neg for Power {
    type Output = Self;
    fn neg(self) -> Self::Output { self.neg() }
}

impl Power {
    pub const fn mul<Rhs: Quantity>(self, rhs: Rhs) -> MulOutput<Self, Rhs>
    where PowerDim: MulDim<Rhs::Dim>, <PowerDim as MulDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::mul(self, rhs) }
}

impl<R: Quantity> Mul<R> for Power
where PowerDim: MulDim<R::Dim>, <PowerDim as MulDim<R::Dim>>::Output: Dimension,
{
    type Output = MulOutput<Self, R>;
    fn mul(self, rhs: R) -> Self::Output { Power::mul(self, rhs) }
}

impl Power {
    pub const fn div<Rhs: Quantity>(self, rhs: Rhs) -> DivOutput<Self, Rhs>
    where PowerDim: DivDim<Rhs::Dim>, <PowerDim as DivDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::div(self, rhs) }
}

impl<R: Quantity> Div<R> for Power
where PowerDim: DivDim<R::Dim>, <PowerDim as DivDim<R::Dim>>::Output: Dimension,
{
    type Output = DivOutput<Self, R>;
    fn div(self, rhs: R) -> Self::Output { Power::div(self, rhs) }
}