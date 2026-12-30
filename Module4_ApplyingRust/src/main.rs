use my_library::{add_float, to_fahrenheit};
use std::io;

fn main() {
    // println!("100 Celsius = {} Fahrenheit", to_fahrenheit(100.0));
    // println!("1.5 + 2.5 = {}", add_float(1.5, 2.5));

    let mut input = String::new();
    while input.trim() != "stop" {
        input.clear();
        println!("Please enter a word (type 'stop' to exit):");
        io::stdin().read_line(&mut input).expect("Failed to read input");
        println!("You entered: {}", input.trim());
    }
    println!("Goodbye!");
}
