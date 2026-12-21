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
    let proceed = true;
    if proceed {
        println!("Processing");
    } else {
        println!("Not processing");
    }

    let mut height = 190;
    height = height - 20;
    let result = if height > 180 {
        "Tall"
    } else if height > 170 {
        "Average"
    } else {
        "Short"
    };
    println!("Result: {}", result);

    let health = if height < 180 {"good"} else {"unknown"};
    println!("Health: {}", health);

    // shadowing to a different type
    let health = if height < 180 {true} else {false};
    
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
}
