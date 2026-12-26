fn print_str(s: &str) {
    // println!("{}", s);
    
    // let mut new_string = s.to_string();
    // new_string.push_str("some other string");
    let new_string = format!("{}!", s);
    println!("{}", new_string);
}

fn print_string(s: String) {
    println!("{}", s);
}

fn main() {
    let s = "hello, world";
    print_str(s);

    let salutation = String::from("hello");
    print_string(salutation);
}
