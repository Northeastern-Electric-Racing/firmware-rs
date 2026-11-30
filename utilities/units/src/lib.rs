#![no_std]

pub(crate) mod si;
pub(crate) mod dims;

pub(crate) mod voltage;
pub use voltage::*;

pub(crate) mod current;
pub use current::*;

pub(crate) mod resistance;
pub use resistance::*;

pub(crate) mod temperature;
pub use temperature::*;

pub(crate) mod temperature_change;
pub use temperature_change::*;

pub(crate) mod power;
pub use power::*;

// u_TODO make a tests module or something that runs at compile time to make sure certain things don't compile/get rejected
// e.g., try doing Temperature + Temperature and make sure that gets rejected at compile time

// other u_TODO: possibly just use the new AddDim and SubDim stuff added for temperature.rs for the other units just for consistency.
// we could add NegDim and RemDim as well? and we could just move the allowed implementations into each unit's individual files anyway