fn sum(numbers: &[i32]) -> i32 {
    let mut result = 0;
    for number in numbers {
        result += number;
    }
    result
}
fn average(numbers: &[i32]) -> f32 {
    let mut result = 0;
    for number in numbers {
        result += number;
    }
    return (result as f32) / (numbers.len() as f32);
}
fn main() {
    // no variadic arguments in Rust
    // let numbers = [1, 2, 3, 4, 5];
    // let numbers = [];
    use std::io;
    let mut numbers: Vec<i32> = Vec::new();
    loop {
        let mut str = String::new();
        println!("Input integer. To exit, input 'stop'.");
        io::stdin().read_line(& mut str).expect("failed to receive input");
        if str.to_lowercase().trim() == "stop" {
            break;
        }
        let number = match str.trim().parse::<i32>() {
            Ok(n) => n,
            Err(_) => {
                println!("{} is not an integer, please try again", str.trim());
                continue;
            }
        };
        numbers.push(number);
    }

    // let result = sum(&numbers);
    // println!("The sum is {}", result);
    let result = average(&numbers);
    println!("The average is {}", result);
}
