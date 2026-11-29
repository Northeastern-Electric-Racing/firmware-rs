#![no_std]

mod si;
mod dims;

mod voltage;
pub use voltage::*;

mod current;
pub use current::*;

mod resistance;
pub use resistance::*;

mod power;
pub use power::*;

const V: Voltage = Voltage::from_volts(0.294);
const R: Resistance = Resistance::from_microohms(1924.2);
const I: Current = V.div(R);
const I2: Current = I.add(Current::from_amps(19.35));

pub fn main() {
    let r = Resistance::from_microohms(12.324);
    let i = Current::from_amps(0.012);
    let v = i * r;
}