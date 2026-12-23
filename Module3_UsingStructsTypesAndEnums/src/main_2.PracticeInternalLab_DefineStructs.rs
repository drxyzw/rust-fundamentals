#[derive(Debug)]
struct Person {
    first_name: String,
    last_name: String,
    age: u8,
    email: String,
    phone_number: String,
}
impl Person {
    fn fullname(&self) -> String {
        format!("{} {}", self.first_name, self.last_name) 
    }
}
fn main() {
    let person = Person {
        first_name: "John".to_string(),
        last_name: "Doe".to_string(),
        age: 25,
        email: "test@test.com".to_string(),
        phone_number: "080-1234-5678".to_string(),
    };
    println!("{:?}", person);
    println!("full name: {}", person.fullname());
}
