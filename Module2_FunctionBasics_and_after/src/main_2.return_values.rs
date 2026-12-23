fn split_string(s: String, deliminter: char, field: usize) -> String {
    let parts: Vec<&str> = s.split(deliminter).collect();
    let result = parts.get(field);
    result.expect("Oops! sth is wrong here").to_string()
}
fn main() {
    let chunk = split_string("hello,world".to_string(), ',', 1);
    println!("Split string: {}", chunk);
}
