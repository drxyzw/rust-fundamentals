fn get_item(index: usize) {
    // let index = 3;
    let vec = vec![1, 2, 3, 4, 5];
    let value = vec.get(index).unwrap();
    println!("Value at index {} is {:?}", index, value);
}
fn main () {
    let vec = vec![1, 2, 3, 4, 5];
    get_item(3);

    let third_value = vec[2];
    println!("3rd value is: {}", third_value);

    let last_value = vec.last().unwrap();
    println!("Last value is: {}", last_value);

    // get the first value to match the patter
    match vec.first() {
        Some(first_value) => println!("First value in the vector is: {}", first_value),
        None => println!("The vector is empty!"),
    }
}