use core::mem::ManuallyDrop;

/// SAFETY: Implementor must use `#[repr(transparent)]` with an inner of type `SiUnit<Self::Dim>`.
pub unsafe trait Quantity { type Dim: Dimension<Quantity = Self>; }
pub trait Dimension { type Quantity: Quantity<Dim = Self>; }

pub type AddOutput<Lhs, Rhs> = <<<Lhs as Quantity>::Dim as AddDim<<Rhs as Quantity>::Dim>>::Output as Dimension>::Quantity;
pub type SubOutput<Lhs, Rhs> = <<<Lhs as Quantity>::Dim as SubDim<<Rhs as Quantity>::Dim>>::Output as Dimension>::Quantity;
pub type MulOutput<Lhs, Rhs> =  <<<Lhs as Quantity>::Dim as MulDim<<Rhs as Quantity>::Dim>>::Output as Dimension>::Quantity;
pub type DivOutput<Lhs, Rhs> =  <<<Lhs as Quantity>::Dim as DivDim<<Rhs as Quantity>::Dim>>::Output as Dimension>::Quantity;

union AnyF32<Q> { q: ManuallyDrop<Q>, f: f32 }

const fn to_f32<Q: Quantity>(q: Q) -> f32 {
    const { assert!(size_of::<Q>() == size_of::<f32>()) };
    // SAFETY: Quantity guarantees Q is transparent over f32.
    unsafe { AnyF32 { q: ManuallyDrop::new(q) }.f }
}

const fn from_f32<Q: Quantity>(f: f32) -> Q {
    const { assert!(size_of::<Q>() == size_of::<f32>()) };
    // SAFETY: Quantity guarantees Q is transparent over f32.
    ManuallyDrop::into_inner(unsafe { AnyF32::<Q> { f }.q })
}

pub(crate) const fn mul<Lhs: Quantity, Rhs: Quantity>(l: Lhs, r: Rhs) -> MulOutput<Lhs, Rhs>
    where Lhs::Dim: MulDim<Rhs::Dim>, <Lhs::Dim as MulDim<Rhs::Dim>>::Output: Dimension,
{ 
    from_f32(to_f32(l) * to_f32(r)) 
}

pub(crate) const fn div<Lhs: Quantity, Rhs: Quantity>(l: Lhs, r: Rhs) -> DivOutput<Lhs, Rhs>
    where Lhs::Dim: DivDim<Rhs::Dim>, <Lhs::Dim as DivDim<Rhs::Dim>>::Output: Dimension,
{ 
    from_f32(to_f32(l) / to_f32(r)) 
}

pub(crate) const fn add<Lhs: Quantity, Rhs: Quantity>(l: Lhs, r: Rhs) -> AddOutput<Lhs, Rhs>
    where Lhs::Dim: AddDim<Rhs::Dim>, <Lhs::Dim as AddDim<Rhs::Dim>>::Output: Dimension,
{ 
    from_f32(to_f32(l) + to_f32(r)) 
}

pub(crate) const fn sub<Lhs: Quantity, Rhs: Quantity>(l: Lhs, r: Rhs) -> SubOutput<Lhs, Rhs>
    where Lhs::Dim: SubDim<Rhs::Dim>, <Lhs::Dim as SubDim<Rhs::Dim>>::Output: Dimension,
{ 
    from_f32(to_f32(l) - to_f32(r)) 
}

// Make it so f32 is a basic "unitless" quantity that can be multiplied/divided with the actual unit quantities.
/// SAFETY: [f32] satisfis "Implementor must use #[repr(transparent)] with an inner of type SiUnit<Self::Dim>" because [f32] is the base type for everything.
unsafe impl Quantity for f32 { type Dim = ScalarDim; }
impl<D> MulDim<ScalarDim> for D { type Output = D; }
impl<D> DivDim<ScalarDim> for D { type Output = D; }
impl Dimension for ScalarDim { type Quantity = f32; }

pub trait AddDim<Rhs> { type Output; }
pub trait SubDim<Rhs> { type Output; }
pub trait MulDim<Rhs> { type Output; }
pub trait DivDim<Rhs> { type Output; }

pub struct ScalarDim;
pub struct VoltageDim;
pub struct CurrentDim;
pub struct PowerDim;
pub struct ResistanceDim;
pub struct TemperatureDim;
pub struct TemperatureChangeDim;

/// R * I = V
impl MulDim<CurrentDim> for ResistanceDim { type Output = VoltageDim; }

/// I * R = V
impl MulDim<ResistanceDim> for CurrentDim { type Output = VoltageDim; }

/// P = V * I
impl MulDim<CurrentDim> for VoltageDim { type Output = PowerDim; }

/// P = I * V
impl MulDim<VoltageDim> for CurrentDim { type Output = PowerDim; }

/// R = V/I
impl DivDim<CurrentDim> for VoltageDim { type Output = ResistanceDim; }

/// I = V/R
impl DivDim<ResistanceDim> for VoltageDim { type Output = CurrentDim; }

/// Temperature + TemperatureChange = Temperature
impl AddDim<TemperatureChangeDim> for TemperatureDim { type Output = TemperatureDim; }

/// TemperatureChange + Temperature = Temperature
impl AddDim<TemperatureDim> for TemperatureChangeDim { type Output = TemperatureDim; }

/// Temperature - TemperatureChange = Temperature
impl SubDim<TemperatureChangeDim> for TemperatureDim { type Output = TemperatureDim; }

/// Temperature - Temperature = TemperatureChange
impl SubDim<TemperatureDim> for TemperatureDim { type Output = TemperatureChangeDim; }

// NO Temperature + Temperature = Temperature! On purpose!

/// TemperatureChange + TemperatureChange = TemperatureChange
impl AddDim<TemperatureChangeDim> for TemperatureChangeDim { type Output = TemperatureChangeDim; }

/// TemperatureChange - TemperatureChange = TemperatureChange
impl SubDim<TemperatureChangeDim> for TemperatureChangeDim { type Output = TemperatureChangeDim; }