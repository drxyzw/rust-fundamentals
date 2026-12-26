fn ownership() {
    let numbers = vec![1, 2, 3];
    let slice = &numbers[..];
    println!("slice = {:?}", slice);
}

fn modifiable() {
    let mut numbers = vec![1, 2, 3];
    let slice = &mut numbers[..];
    slice[0] =10;
    // This will fail
    // let other_slice = &numbers[..];
    println!("slice = {:?}", slice);

    // Solutions
    // 1. remove the first borrowing
    // 2. change the first borrowing to immutable
}

fn main() {
    // slice is immutable depending on how it is borrowed
    // ownership();
    modifiable();
}