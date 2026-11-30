#![no_std]

mod si;
mod dims;

mod voltage;
pub use voltage::*;

mod current;
pub use current::*;

mod resistance;
pub use resistance::*;

mod temperature;
pub use temperature::*;

mod temperature_change;
pub use temperature_change::*;

mod power;
pub use power::*;

// u_TODO make a tests module or something that runs at compile time to make sure certain things don't compile/get rejected
// e.g., try doing Temperature + Temperature and make sure that gets rejected at compile time

// other u_TODO: possibly just use the new AddDim and SubDim stuff added for temperature.rs for the other units just for consistency.
// we could add NegDim and RemDim as well? and we could just move the allowed implementations into each unit's individual files anyway