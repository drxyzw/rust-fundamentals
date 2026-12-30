use my_library::{add_float, to_fahrenheit};

fn main() {
    let celcius = 0.;
    println!("{} Celsius is {} Fahrenheit", celcius, to_fahrenheit(celcius));
    let a = 4.0;
    let b = -4.0;
    println!("({}) + ({}) = {}", a, b, add_float(a, b));
}
