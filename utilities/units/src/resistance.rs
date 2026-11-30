use crate::si::SiUnit;
use crate::dims::{ResistanceDim, Quantity, Dimension, MulDim, MulOutput, DivDim, DivOutput};
use core::ops::{Mul, Div, Add, Sub, Rem, Neg};

/// Resistance.
#[repr(transparent)]
#[derive(Copy, Clone, Debug)]
pub struct Resistance { base: SiUnit<ResistanceDim> }

impl core::fmt::Display for Resistance {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} Ω", self.as_ohms())
    }
}

/// SAFETY: [Resistance] uses `#[repr(transparent)]` with an inner of type `SiUnit<Self::Dim>`
unsafe impl Quantity for Resistance { type Dim = ResistanceDim; }
impl Dimension for ResistanceDim { type Quantity = Resistance; }

/// Constructors.
impl Resistance {
    const fn si(q: SiUnit<ResistanceDim>) -> Self { Self { base: q } }
    pub const fn from_exaohms(q: f32) -> Self { Self::si(SiUnit::from_exa(q)) }
    pub const fn from_petaohms(q: f32) -> Self { Self::si(SiUnit::from_peta(q)) }
    pub const fn from_teraohms(q: f32) -> Self { Self::si(SiUnit::from_tera(q)) }
    pub const fn from_gigaohms(q: f32) -> Self { Self::si(SiUnit::from_giga(q)) }
    pub const fn from_megaohms(q: f32) -> Self { Self::si(SiUnit::from_mega(q)) }
    pub const fn from_kiloohms(q: f32) -> Self { Self::si(SiUnit::from_kilo(q)) }
    pub const fn from_hectoohms(q: f32) -> Self { Self::si(SiUnit::from_hecto(q)) }
    pub const fn from_decaohms(q: f32) -> Self { Self::si(SiUnit::from_deca(q)) }
    pub const fn from_ohms(q: f32) -> Self { Self::si(SiUnit::from_base(q)) }
    pub const fn from_deciohms(q: f32) -> Self { Self::si(SiUnit::from_deci(q)) }
    pub const fn from_centiohms(q: f32) -> Self { Self::si(SiUnit::from_centi(q)) }
    pub const fn from_milliohms(q: f32) -> Self { Self::si(SiUnit::from_milli(q)) }
    pub const fn from_microohms(q: f32) -> Self { Self::si(SiUnit::from_micro(q)) }
    pub const fn from_nanoohms(q: f32) -> Self { Self::si(SiUnit::from_nano(q)) }
    pub const fn from_picoohms(q: f32) -> Self { Self::si(SiUnit::from_pico(q)) }
    pub const fn from_femtoohms(q: f32) -> Self { Self::si(SiUnit::from_femto(q)) }
    pub const fn from_attoohms(q: f32) -> Self { Self::si(SiUnit::from_atto(q)) }
}

/// Non-consuming scalers.
impl Resistance {
    pub const fn as_exaohms(&self) -> f32 { self.base.as_exa() }
    pub const fn as_petaohms(&self) -> f32 { self.base.as_peta() }
    pub const fn as_teraohms(&self) -> f32 { self.base.as_tera() }
    pub const fn as_gigaohms(&self) -> f32 { self.base.as_giga() }
    pub const fn as_megaohms(&self) -> f32 { self.base.as_mega() }
    pub const fn as_kiloohms(&self) -> f32 { self.base.as_kilo() }
    pub const fn as_hectoohms(&self) -> f32 { self.base.as_hecto()}
    pub const fn as_decaohms(&self) -> f32 { self.base.as_deca()}
    pub const fn as_ohms(&self) -> f32 { self.base.as_base() }
    pub const fn as_deciohms(&self) -> f32 { self.base.as_deci() }
    pub const fn as_centiohms(&self) -> f32 { self.base.as_centi() }
    pub const fn as_milliohms(&self) -> f32 { self.base.as_milli() }
    pub const fn as_microohms(&self) -> f32 { self.base.as_micro() }
    pub const fn as_nanoohms(&self) -> f32 { self.base.as_nano() }
    pub const fn as_picoohms(&self) -> f32 { self.base.as_pico() }
    pub const fn as_femtoohms(&self) -> f32 { self.base.as_femto() }
    pub const fn as_attoohms(&self) -> f32 { self.base.as_atto() }
}

/// Consuming scalers.
impl Resistance {
    pub const fn into_exaohms(self) -> f32 { self.base.into_exa() }
    pub const fn into_petaohms(self) -> f32 { self.base.into_peta() }
    pub const fn into_teraohms(self) -> f32 { self.base.into_tera() }
    pub const fn into_gigaohms(self) -> f32 { self.base.into_giga() }
    pub const fn into_megaohms(self) -> f32 { self.base.into_mega() }
    pub const fn into_kiloohms(self) -> f32 { self.base.into_kilo() }
    pub const fn into_hectoohms(self) -> f32 { self.base.into_hecto() }
    pub const fn into_decaohms(self) -> f32 { self.base.into_deca() }
    pub const fn into_ohms(self) -> f32 { self.base.into_base() }
    pub const fn into_deciohms(self) -> f32 { self.base.into_deci() }
    pub const fn into_centiohms(self) -> f32 { self.base.into_centi() }
    pub const fn into_milliohms(self) -> f32 { self.base.into_milli() }
    pub const fn into_microohms(self) -> f32 { self.base.into_micro() }
    pub const fn into_nanoohms(self) -> f32 { self.base.into_nano() }
    pub const fn into_picoohms(self) -> f32 { self.base.into_pico() }
    pub const fn into_femtoohms(self) -> f32 { self.base.into_femto() }
    pub const fn into_attoohms(self) -> f32 { self.base.into_atto() }
}

impl From<Resistance> for f32 {
    /// Converts the [`Resistance`] into a [`f32`] in base units.
    fn from(u: Resistance) -> Self {
        u.into_ohms()
    }
}

/// Scaling impls.
impl Resistance {
    pub const fn scale(self, rhs: f32) -> Self { Self::si(self.base.scale(rhs)) }
    pub const fn unscale(self, rhs: f32) -> Self { Self::si(self.base.unscale(rhs)) }
}

/// Const arithmetic impls.
impl Resistance {
    pub const fn add(self, rhs: Self) -> Self { Self::si(self.base.add(rhs.base)) }
    pub const fn sub(self, rhs: Self) -> Self { Self::si(self.base.sub(rhs.base)) }
    pub const fn rem(self, rhs: Self) -> Self { Self::si(self.base.rem(rhs.base)) }
    pub const fn neg(self) -> Self { Self::si(self.base.neg()) }
}

impl Add for Resistance {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output { self.add(rhs) }
}

impl Sub for Resistance {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output { self.sub(rhs) }
}

impl Rem for Resistance {
    type Output = Self;
    fn rem(self, rhs: Self) -> Self::Output { self.rem(rhs) }
}

impl Neg for Resistance {
    type Output = Self;
    fn neg(self) -> Self::Output { self.neg() }
}

impl Resistance {
    pub const fn mul<Rhs: Quantity>(self, rhs: Rhs) -> MulOutput<Self, Rhs>
    where ResistanceDim: MulDim<Rhs::Dim>, <ResistanceDim as MulDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::mul(self, rhs) }
}

impl<R: Quantity> Mul<R> for Resistance
where ResistanceDim: MulDim<R::Dim>, <ResistanceDim as MulDim<R::Dim>>::Output: Dimension,
{
    type Output = MulOutput<Self, R>;
    fn mul(self, rhs: R) -> Self::Output { Resistance::mul(self, rhs) }
}

impl Resistance {
    pub const fn div<Rhs: Quantity>(self, rhs: Rhs) -> DivOutput<Self, Rhs>
    where ResistanceDim: DivDim<Rhs::Dim>, <ResistanceDim as DivDim<Rhs::Dim>>::Output: Dimension,
    { crate::dims::div(self, rhs) }
}

impl<R: Quantity> Div<R> for Resistance
where ResistanceDim: DivDim<R::Dim>, <ResistanceDim as DivDim<R::Dim>>::Output: Dimension,
{
    type Output = DivOutput<Self, R>;
    fn div(self, rhs: R) -> Self::Output { Resistance::div(self, rhs) }
}