use units::{Temperature, TemperatureChange, Resistance, Current};

pub fn main() {
    let c = Temperature::from_celsius(30.0) - Temperature::from_celsius(20.0);

    let v = Resistance::from_kiloohms(4.5) * Current::from_milliamps(112.54);

    println!("{c}");
    println!("{v}");
}