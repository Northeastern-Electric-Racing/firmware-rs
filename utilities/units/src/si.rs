use core::marker::PhantomData;
use core::ops::{Mul, Div, Add, Sub, Rem, Neg};
use crate::dims::{MulDim, DivDim};

/// Scalers for SI prefixes.
#[allow(unused)]
pub enum Scaler {
    Exa,
    Peta,
    Tera,
    Giga,
    Mega,
    Kilo,
    Hecto,
    Deca,
    Base,
    Deci,
    Centi,
    Milli,
    Micro,
    Nano,
    Pico,
    Femto,
    Atto
}
impl Scaler {
    pub const fn value(self) -> f32 {
        match self {
            Scaler::Exa => 1e18_f32,
            Scaler::Peta => 1e15_f32,
            Scaler::Tera => 1e12_f32,
            Scaler::Giga => 1e9_f32,
            Scaler::Mega => 1e6_f32,
            Scaler::Kilo => 1e3_f32,
            Scaler::Hecto => 1e2_f32,
            Scaler::Deca => 1e1_f32,
            Scaler::Base => 1e0_f32,
            Scaler::Deci => 1e-1_f32,
            Scaler::Centi => 1e-2_f32,
            Scaler::Milli => 1e-3_f32,
            Scaler::Micro => 1e-6_f32,
            Scaler::Nano => 1e-9_f32,
            Scaler::Pico => 1e-12_f32,
            Scaler::Femto => 1e-15_f32,
            Scaler::Atto => 1e-18_f32,
        }
    }

    pub const fn inverse(self) -> f32 {
        match self {
            Scaler::Exa => 1e-18_f32,
            Scaler::Peta => 1e-15_f32,
            Scaler::Tera => 1e-12_f32,
            Scaler::Giga => 1e-9_f32,
            Scaler::Mega => 1e-6_f32,
            Scaler::Kilo => 1e-3_f32,
            Scaler::Hecto => 1e-2_f32,
            Scaler::Deca => 1e-1_f32,
            Scaler::Base => 1e0_f32,
            Scaler::Deci => 1e1_f32,
            Scaler::Centi => 1e2_f32,
            Scaler::Milli => 1e3_f32,
            Scaler::Micro => 1e6_f32,
            Scaler::Nano => 1e9_f32,
            Scaler::Pico => 1e12_f32,
            Scaler::Femto => 1e15_f32,
            Scaler::Atto => 1e18_f32,
        }
    }
}

/// Struct representing a generic base SI unit.
pub struct SiUnit<Dim> { base: f32, dimension: PhantomData<Dim> }

// These are manually implemented so the Dim ZSTs don't need these derives.
impl<Dim> Clone for SiUnit<Dim> { fn clone(&self) -> Self { *self } }
impl<Dim> Copy for SiUnit<Dim> {}
impl<Dim> core::fmt::Debug for SiUnit<Dim> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SiUnit").field("base", &self.base).finish()
    }
}

/// Constructors.
impl<Dim> SiUnit<Dim> {
    pub const fn from_exa(q: f32) -> Self { Self::from_base(q * const {Scaler::Exa.value()} ) }
    pub const fn from_peta(q: f32) -> Self { Self::from_base(q * const {Scaler::Peta.value()} ) }
    pub const fn from_tera(q: f32) -> Self { Self::from_base(q * const {Scaler::Tera.value()} ) }
    pub const fn from_giga(q: f32) -> Self { Self::from_base(q * const {Scaler::Giga.value()} ) }
    pub const fn from_mega(q: f32) -> Self { Self::from_base(q * const {Scaler::Mega.value()} ) }
    pub const fn from_kilo(q: f32) -> Self { Self::from_base(q * const {Scaler::Kilo.value()} ) }
    pub const fn from_hecto(q: f32) -> Self { Self::from_base(q * const {Scaler::Hecto.value()} ) }
    pub const fn from_deca(q: f32) -> Self { Self::from_base(q * const {Scaler::Deca.value()} ) }
    pub const fn from_base(q: f32) -> Self { Self { base: q * const {Scaler::Base.value()}, dimension: PhantomData } }
    pub const fn from_deci(q: f32) -> Self { Self::from_base(q / const {Scaler::Deci.inverse()} ) }
    pub const fn from_centi(q: f32) -> Self { Self::from_base(q / const {Scaler::Centi.inverse()} ) }
    pub const fn from_milli(q: f32) -> Self { Self::from_base(q / const {Scaler::Milli.inverse()} ) }
    pub const fn from_micro(q: f32) -> Self { Self::from_base(q / const {Scaler::Micro.inverse()} ) }
    pub const fn from_nano(q: f32) -> Self { Self::from_base(q / const {Scaler::Nano.inverse()} ) }
    pub const fn from_pico(q: f32) -> Self { Self::from_base(q / const {Scaler::Pico.inverse()} ) }
    pub const fn from_femto(q: f32) -> Self { Self::from_base(q / const {Scaler::Femto.inverse()} ) }
    pub const fn from_atto(q: f32) -> Self { Self::from_base(q / const {Scaler::Atto.inverse()} ) }
}

/// Non-consuming scalers.
impl<Dim> SiUnit<Dim> {
    pub const fn as_exa(&self) -> f32 { self.as_base() / const {Scaler::Exa.value()} }
    pub const fn as_peta(&self) -> f32 { self.as_base() / const {Scaler::Peta.value()} }
    pub const fn as_tera(&self) -> f32 { self.as_base() / const {Scaler::Tera.value()} }
    pub const fn as_giga(&self) -> f32 { self.as_base() / const {Scaler::Giga.value()} }
    pub const fn as_mega(&self) -> f32 { self.as_base() / const {Scaler::Mega.value()} }
    pub const fn as_kilo(&self) -> f32 { self.as_base() / const {Scaler::Kilo.value()} }
    pub const fn as_hecto(&self) -> f32 { self.as_base() / const {Scaler::Hecto.value()} }
    pub const fn as_deca(&self) -> f32 { self.as_base() / const {Scaler::Deca.value()} }
    pub const fn as_base(&self) -> f32 { self.base }
    pub const fn as_deci(&self) -> f32 { self.as_base() * const {Scaler::Deci.inverse()} }
    pub const fn as_centi(&self) -> f32 { self.as_base() * const {Scaler::Centi.inverse()} }
    pub const fn as_milli(&self) -> f32 { self.as_base() * const {Scaler::Milli.inverse()} }
    pub const fn as_micro(&self) -> f32 { self.as_base() * const {Scaler::Micro.inverse()} }
    pub const fn as_nano(&self) -> f32 { self.as_base() * const {Scaler::Nano.inverse()} }
    pub const fn as_pico(&self) -> f32 { self.as_base() * const {Scaler::Pico.inverse()} }
    pub const fn as_femto(&self) -> f32 { self.as_base() * const {Scaler::Femto.inverse()} }
    pub const fn as_atto(&self) -> f32 { self.as_base() * const {Scaler::Atto.inverse()} }
}

/// Consuming scalers.
impl<Dim> SiUnit<Dim> {
    pub const fn into_exa(self) -> f32 { self.into_base() / const {Scaler::Exa.value()} }
    pub const fn into_peta(self) -> f32 { self.into_base() / const {Scaler::Peta.value()} }
    pub const fn into_tera(self) -> f32 { self.into_base() / const {Scaler::Tera.value()} }
    pub const fn into_giga(self) -> f32 { self.into_base() / const {Scaler::Giga.value()} }
    pub const fn into_mega(self) -> f32 { self.into_base() / const {Scaler::Mega.value()} }
    pub const fn into_kilo(self) -> f32 { self.into_base() / const {Scaler::Kilo.value()} }
    pub const fn into_hecto(self) -> f32 { self.into_base() / const {Scaler::Hecto.value()} }
    pub const fn into_deca(self) -> f32 { self.into_base() / const {Scaler::Deca.value()} }
    pub const fn into_base(self) -> f32 { self.base }
    pub const fn into_deci(self) -> f32 { self.into_base() * const {Scaler::Deci.inverse()} }
    pub const fn into_centi(self) -> f32 { self.into_base() * const {Scaler::Centi.inverse()} }
    pub const fn into_milli(self) -> f32 { self.into_base() * const {Scaler::Milli.inverse()} }
    pub const fn into_micro(self) -> f32 { self.into_base() * const {Scaler::Micro.inverse()} }
    pub const fn into_nano(self) -> f32 { self.into_base() * const {Scaler::Nano.inverse()} }
    pub const fn into_pico(self) -> f32 { self.into_base() * const {Scaler::Pico.inverse()} }
    pub const fn into_femto(self) -> f32 { self.into_base() * const {Scaler::Femto.inverse()} }
    pub const fn into_atto(self) -> f32 { self.into_base() * const {Scaler::Atto.inverse()} }
}

impl<Dim> From<SiUnit<Dim>> for f32 {
    /// Converts the `SiUnit` into a `f32` in base units.
    fn from(u: SiUnit<Dim>) -> Self {
        u.into_base()
    }
}

/// Scaling impls.
impl<Dim> SiUnit<Dim> {
    pub const fn scale(self, rhs: f32) -> Self { Self::from_base(self.base * rhs) }
    pub const fn unscale(self, rhs: f32) -> Self { Self::from_base(self.base / rhs) }
}

/// Const arithmetic impls.
impl<Dim> SiUnit<Dim> {
    pub const fn add(self, rhs: Self) -> Self { Self::from_base(self.as_base() + rhs.as_base()) }
    pub const fn sub(self, rhs: Self) -> Self { Self::from_base(self.as_base() - rhs.as_base()) }
    pub const fn rem(self, rhs: Self) -> Self { Self::from_base(self.as_base() % rhs.as_base()) }
    pub const fn neg(self) -> Self { Self::from_base(-self.as_base()) }
}

impl<Dim> Add for SiUnit<Dim> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output { SiUnit::add(self, rhs) }
}

impl<Dim> Sub for SiUnit<Dim> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output { SiUnit::sub(self, rhs) }
}

impl<Dim> Rem for SiUnit<Dim> {
    type Output = Self;
    fn rem(self, rhs: Self) -> Self::Output { SiUnit::rem(self, rhs) }
}

impl<Dim> Neg for SiUnit<Dim> {
    type Output = Self;
    fn neg(self) -> Self::Output { SiUnit::neg(self) }
}

/// Special const arithmetic impls for `mul()` and `div()`. 
/// They are special to handle special-case unit type changes when different units are multiplied/divided together (i.e., Current * Resistance should output a Voltage).
impl<Dim> SiUnit<Dim> {
    pub const fn mul<RhsDim>(self, rhs: SiUnit<RhsDim>) -> SiUnit<<Dim as MulDim<RhsDim>>::Output> 
    where 
        Dim: MulDim<RhsDim>,
    { 
        SiUnit::from_base(self.as_base() * rhs.as_base()) 
    }


    pub const fn div<RhsDim>(self, rhs: SiUnit<RhsDim>) -> SiUnit<<Dim as DivDim<RhsDim>>::Output> 
    where 
        Dim: DivDim<RhsDim>,
    { 
        SiUnit::from_base(self.as_base() / rhs.as_base()) 
    }
}

impl<Dim, RhsDim> Mul<SiUnit<RhsDim>> for SiUnit<Dim>
where
    Dim: MulDim<RhsDim>,
{
    type Output = SiUnit<<Dim as MulDim<RhsDim>>::Output>;

    fn mul(self, rhs: SiUnit<RhsDim>) -> Self::Output {
        SiUnit::mul(self, rhs)
    }
}

impl<Dim, RhsDim> Div<SiUnit<RhsDim>> for SiUnit<Dim>
where
    Dim: DivDim<RhsDim>,
{
    type Output = SiUnit<<Dim as DivDim<RhsDim>>::Output>;

    fn div(self, rhs: SiUnit<RhsDim>) -> Self::Output {
        SiUnit::div(self, rhs)
    }
}