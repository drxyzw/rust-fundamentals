// fn main() {
//     let v = vec![1, 2, 3];
//     v[99];
// }
use std::fs::File;
use std::io::{self, Read};
// fn main() {
//     // let greeting_file_result = File::open("hello.txt");
//     // let greeting_file = match greeting_file_result {
//     //     Ok(file) => file,
//     //     Err(error) => panic!("Problem opening the file: {error:?}"),
//     // };

//     // let greeting_file_result = File::open("hello.txt").unwrap();

//     // let greeting_file_result = File::open("hello.txt")
//     //     .expect("hello.txt must be included in the project root");

//     // this does not compile because ? assumes the return type but main has void return
//     // let username_file = File::open("hello.txt")?;
// }

// if you set Result as a return of main, you can use "?"
use std::error::Error;
fn main() -> Result<(), Box<dyn Error>> {
    let greeting_file = File::open("hello.txt");
    Ok(())
}

// path thru (propgating)
fn read_username_from_file() -> Result<String, io::Error> {
//     let username_file_result = File::open("hello.txt");
//     let mut username_file = match username_file_result {
//         Ok(file) => file,
//         Err(error) => return Err(error),
//     };

//     let mut username = String::new();
//     match username_file.read_to_string(&mut username) {
//         Ok(_) => Ok(username),
//         Err(e) => Err(e), // pass thru
//     }

    // ? to make it shorter
    // let mut username_file = File::open("hello.txt")?;
    // let mut username = String::new();
    // username_file.read_to_string(&mut username)?;
    // Ok(username)

    // even shorter
    // let mut username = String::new();
    // File::open("hello.txt")?.read_to_string(&mut username)?;
    // Ok(username)

    // further shorter
    use std::fs;
    fs::read_to_string("hello.txt")
}

// ? can also used wiith Option to accept Some and None
fn last_char_of_first_line(text: &str) -> Option<char> {
    text.lines().next()?.chars().last()
}
