use core::marker::PhantomData;
use core::ops::{Mul, Div, Add, Sub, Rem, Neg};
use crate::dims::{MulDim, DivDim};

/// Scalers for SI prefixes.
#[allow(unused)]
mod scalers {
    pub const EXA: f32 = 1e18;
    pub const PETA: f32 = 1e15;
    pub const TERA: f32 = 1e12;
    pub const GIGA: f32 = 1e9;
    pub const MEGA: f32 = 1e6;
    pub const KILO: f32 = 1e3;
    pub const HECTO: f32 = 1e2;
    pub const DECA: f32 = 1e1;
    pub const BASE: f32 = 1e0;
    pub const DECI: f32 = 1e-1;
    pub const CENTI: f32 = 1e-2;
    pub const MILLI: f32 = 1e-3;
    pub const MICRO: f32 = 1e-6;
    pub const NANO: f32 = 1e-9;
    pub const PICO: f32 = 1e-12;
    pub const FEMTO: f32 = 1e-15;
    pub const ATTO: f32 = 1e-18;
}

/// Struct representing a generic base SI unit.
pub struct SiUnit<Dim> { base: f32, dimension: PhantomData<Dim> }

/// Constructors.
impl<Dim> SiUnit<Dim> {
    pub const fn from_exa(q: f32) -> Self { Self::from_base(q * scalers::EXA) }
    pub const fn from_peta(q: f32) -> Self { Self::from_base(q * scalers::PETA) }
    pub const fn from_tera(q: f32) -> Self { Self::from_base(q * scalers::TERA) }
    pub const fn from_giga(q: f32) -> Self { Self::from_base(q * scalers::GIGA) }
    pub const fn from_mega(q: f32) -> Self { Self::from_base(q * scalers::MEGA) }
    pub const fn from_kilo(q: f32) -> Self { Self::from_base(q * scalers::KILO) }
    pub const fn from_hecto(q: f32) -> Self { Self::from_base(q * scalers::HECTO) }
    pub const fn from_deca(q: f32) -> Self { Self::from_base(q * scalers::DECA) }
    pub const fn from_base(q: f32) -> Self { Self { base: q * scalers::BASE, dimension: PhantomData } }
    pub const fn from_deci(q: f32) -> Self { Self::from_base(q * scalers::DECI) }
    pub const fn from_centi(q: f32) -> Self { Self::from_base(q * scalers::CENTI) }
    pub const fn from_milli(q: f32) -> Self { Self::from_base(q * scalers::MILLI) }
    pub const fn from_micro(q: f32) -> Self { Self::from_base(q * scalers::MICRO) }
    pub const fn from_nano(q: f32) -> Self { Self::from_base(q * scalers::NANO) }
    pub const fn from_pico(q: f32) -> Self { Self::from_base(q * scalers::PICO) }
    pub const fn from_femto(q: f32) -> Self { Self::from_base(q * scalers::FEMTO) }
    pub const fn from_atto(q: f32) -> Self { Self::from_base(q * scalers::ATTO) }
}

/// Non-consuming scalers.
impl<Dim> SiUnit<Dim> {
    pub const fn as_exa(&self) -> f32 { self.as_base() / scalers::EXA }
    pub const fn as_peta(&self) -> f32 { self.as_base() / scalers::PETA }
    pub const fn as_tera(&self) -> f32 { self.as_base() / scalers::TERA }
    pub const fn as_giga(&self) -> f32 { self.as_base() / scalers::GIGA }
    pub const fn as_mega(&self) -> f32 { self.as_base() / scalers::MEGA }
    pub const fn as_kilo(&self) -> f32 { self.as_base() / scalers::KILO }
    pub const fn as_hecto(&self) -> f32 { self.as_base() / scalers::HECTO }
    pub const fn as_deca(&self) -> f32 { self.as_base() / scalers::DECA }
    pub const fn as_base(&self) -> f32 { self.base }
    pub const fn as_deci(&self) -> f32 { self.as_base() / scalers::DECI }
    pub const fn as_centi(&self) -> f32 { self.as_base() / scalers::CENTI }
    pub const fn as_milli(&self) -> f32 { self.as_base() / scalers::MILLI }
    pub const fn as_micro(&self) -> f32 { self.as_base() / scalers::MICRO }
    pub const fn as_nano(&self) -> f32 { self.as_base() / scalers::NANO }
    pub const fn as_pico(&self) -> f32 { self.as_base() / scalers::PICO }
    pub const fn as_femto(&self) -> f32 { self.as_base() / scalers::FEMTO }
    pub const fn as_atto(&self) -> f32 { self.as_base() / scalers::ATTO }
}

/// Consuming scalers.
impl<Dim> SiUnit<Dim> {
    pub const fn into_exa(self) -> f32 { self.into_base() / scalers::EXA }
    pub const fn into_peta(self) -> f32 { self.into_base() / scalers::PETA }
    pub const fn into_tera(self) -> f32 { self.into_base() / scalers::TERA }
    pub const fn into_giga(self) -> f32 { self.into_base() / scalers::GIGA }
    pub const fn into_mega(self) -> f32 { self.into_base() / scalers::MEGA }
    pub const fn into_kilo(self) -> f32 { self.into_base() / scalers::KILO }
    pub const fn into_hecto(self) -> f32 { self.into_base() / scalers::HECTO }
    pub const fn into_deca(self) -> f32 { self.into_base() / scalers::DECA }
    pub const fn into_base(self) -> f32 { self.base }
    pub const fn into_deci(self) -> f32 { self.into_base() / scalers::DECI }
    pub const fn into_centi(self) -> f32 { self.into_base() / scalers::CENTI }
    pub const fn into_milli(self) -> f32 { self.into_base() / scalers::MILLI }
    pub const fn into_micro(self) -> f32 { self.into_base() / scalers::MICRO }
    pub const fn into_nano(self) -> f32 { self.into_base() / scalers::NANO }
    pub const fn into_pico(self) -> f32 { self.into_base() / scalers::PICO }
    pub const fn into_femto(self) -> f32 { self.into_base() / scalers::FEMTO }
    pub const fn into_atto(self) -> f32 { self.into_base() / scalers::ATTO }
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