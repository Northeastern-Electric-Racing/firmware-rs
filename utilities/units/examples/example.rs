use units::{Temperature, TemperatureChange};

pub fn main() {
    let c = Temperature::from_celsius(30.0) - Temperature::from_celsius(20.0);

    println!("{c}");
}