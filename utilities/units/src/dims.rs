pub trait MulDim<Rhs> { type Output; }
pub trait DivDim<Rhs> { type Output; }

pub struct VoltageDim;
pub struct CurrentDim;
pub struct PowerDim;
pub struct ResistanceDim;

impl MulDim<CurrentDim> for VoltageDim { type Output = PowerDim; }

impl MulDim<VoltageDim> for CurrentDim { type Output = PowerDim; }

impl DivDim<CurrentDim> for VoltageDim { type Output = ResistanceDim; }

impl DivDim<ResistanceDim> for VoltageDim { type Output = CurrentDim; }