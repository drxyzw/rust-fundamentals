fn main() {

    // Module 1: Graded assessment
    // println!("Hello, another world!");

    // Module 2: Demo: Variable assignment and immutability
    // let message = "Name: Alfredo, Weight: ";
    // let mut message2 = String::from("Name: Alfredo, Weight: ");
    // message2.clear();
    // let weight = 190.0;
    // let mut height = 190;
    // height = 189;
    
    // let kilos = weight / 2.2;
    // println!("{}{}", message, weight);
    // println!("{}{}", message, kilos);

    // Module 2: Demo: Basics of control flow
    // let proceed = true;
    // if proceed {
    //     println!("Processing");
    // } else {
    //     println!("Not processing");
    // }

    // let mut height = 190;
    // height = height - 20;
    // let result = if height > 180 {
    //     "Tall"
    // } else if height > 170 {
    //     "Average"
    // } else {
    //     "Short"
    // };
    // println!("Result: {}", result);

    // let health = if height < 180 {"good"} else {"unknown"};
    // println!("Health: {}", health);

    // // shadowing to a different type
    // let health = if height < 180 {true} else {false};

    // let age = 18;
    // let gender = "Male";
    // if gender == "Male" {
    //     if age >= 20 {
    //         println!("Adult male");
    //     } else if age >= 10 {
    //         println!("Teenager male");
    //     } else {
    //         println!("Child male");
    //     }
    // } else {
    //     if age >= 20 {
    //         println!("Adult female");
    //     } else if age >= 10 {
    //         println!("Teenager female");
    //     } else {
    //         println!("Child female");
    //     }
    // }

    // Module 2: Loops and Control Flow: Demo: Introductionn to Loops in Rust
    // let mut x = 1;
    // loop { // continue loop until x > 5
    //     println!("x is {}", x);
    //     x += 1;
    //     if x > 5 {
    //         break;
    //     }
    // }

    // Module 2: Loops and Control Flow: Demo: Conditional statements in Rust
    // let maybe_number: Option<Option<()>> = Some(None); // --> Number is None
    // let maybe_number: Option<Option<()>> = None; // --> there is no number
    // let maybe_number = Some(42);
    // // let maybe_number = Some(Some(42));
    // if let Some(number) = maybe_number {
    //     println!("The number is {:?} of Some() type", number);
    // } else {
    //     println!("There is no number");
    // }

    // Module 2: Loops and Control Flow: Practice Internal Lab: Conditional statements
    // use std::any::Any;
    // let maybe_number = 42;
    // let value: &dyn Any = &maybe_number;

    // if let Some(number) = value.downcast_ref::<i32>() {
    //     println!("Plain number: {}", number);
    // } else if let Some(Some(number)) = value.downcast_ref::<Option<i32>>() {
    //     println!("Some(): {}", number);
    // } else if let Some(Some(Some(number))) = value.downcast_ref::<Option<Option<i32>>>() {
    //     println!("Some(Some()): {}", number);
    // } else {
    //     println!("There is no number.");
    // }

    // Module 2: Loops and Control Flow: Demo: The while loop in Rust
    // let mut i = 0;
    // while i < 5 {
    //     println!("i = {}", i);
    //     i += 1;
    // }

    // use std::io;
    // let mut input = String::new();
    // while input.trim() != "stop" {
    //     input.clear();
    //     println!("Please enter a word (type 'stop' to exit): ");
    //     io::stdin().read_line(&mut input).expect("failed to  read line");
    //     println!("You entered: {}", input);
    // }
    // println!("Goodbye!");

    // Module 2: Loops and Control Flow: Demo: The loop in Rust
    // for i in 1..10 {
    //     println!("i = {}", i);
    // }

    // for i in 1..=5 {
    //     println!("i = {}", i);
    // }

    // for i in (1..=5).rev() {
    //     println!("i = {}", i);
    // }

    // for i in vec!(1, 2, 4, 23, 55) {
    //     println!("i = {}", i);
    // }

    // Module 2: Loops and Control Flow: Demo: The break adn continue statements in Rust
    // for i in 1..=10 {
    //     if i % 2 == 0 {
    //         continue;
    //     }
    //     println!("i = {}", i);
    //     if i == 7 {
    //         break;
    //     }
    // }

    // Module 2: Loops and Control Flow: Demo: The match Control Flow statement in Rust
    // Module 2: Loops and Control Flow: Practice Internal Lab: Match control flow statements
    use std::io;

    println!("Please enter a greeting");
    let mut name = String::new();
    io::stdin().read_line(&mut name).expect("failed to read line");
    match name.to_lowercase().trim() {
        "good bye" => println!("Sorry to see you go."),
        "hello" => println!("Hi, nice to see you!"),
        "how are you?" => println!("I'm doing well!"),
        "good morning" => println!("Good morning too"),
        "good evening" => println!("Buenos noches"),
        "como estas" => println!("Muy bien!"),
        _ => println!("I can't find a greeting, good bye.")
    };
}
