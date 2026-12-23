fn loop_and_panic(numbers: Vec<i32>) {
    for num in numbers {
        if num < 0 {
            panic!("Negative number found!: {}", num);
        }
        println!("Number: {}", num);
    }
}

fn main() {
    // let new_string = String::from("Hello, world!");
    // println!("{}", new_string([100]));
    // panic!("error we are crashing hte program");
    loop_and_panic(vec![1, 2, 3, 4, -5]);
}
