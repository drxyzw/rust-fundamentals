fn get_item(vec: &Vec<i32>, index: usize) {
    // let index = 3;
    // let vec = vec![1, 2, 3, 4, 5];
    let value = vec.get(index);//.unwrap();
    println!("Value at index {} is {:?}", index, value);
}

fn average(v: &Vec<i32>) -> Option<f32> {
    let mut sum = 0;
    let mut c = 0;
    for x in v {
        c += 1;
        sum += x;
    }
    println!("sum is {} and count is {}", sum, c);
    match c {
        0 => return None,
        _ => return Some((sum as f32) / (c as f32)),
    }
}
fn main () {
    let vec = vec![1, 2, 3, 4, 5];
    // let vec: Vec<i32> = Vec::<i32>::new();
    get_item(&vec, 3);

    // let third_value = vec[2];
    // println!("3rd value is: {}", third_value);

    let last_value = vec.last(); //.unwrap();
    println!("Last value is: {:?}", last_value);

    // get the first value to match the patter
    match vec.first() {
        Some(first_value) => println!("First value in the vector is: {}", first_value),
        None => println!("The vector is empty!"),
    }

    println!("average is {:?}", average(&vec));

}