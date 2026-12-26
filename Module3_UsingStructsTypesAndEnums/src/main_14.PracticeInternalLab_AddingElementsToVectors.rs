fn push_first(v_org: &mut Vec<i32>, value: i32) -> &mut Vec<i32> {
    v_org.insert(0, value);
    return v_org;
}
fn extend_vector(v_org: &mut Vec<i32>, v_add: Vec<i32>) -> &mut Vec<i32> {
    v_org.extend(v_add);
    return v_org;
} 

fn main() {
    let mut v = vec![1, 2, 3];
    v.push(4);
    println!("{:?}", v);

    let more_numbers = vec![5, 6];
    v.extend(more_numbers);
    println!("{:?}", v);

    // append needs mutable adding vector
    let mut other_numbers = vec![7, 8];
    v.append(&mut other_numbers);
    println!("{:?}", v);
    println!("{:?}", other_numbers); // empty!

    v.insert(0, 0);
    println!("{:?}", v);

    push_first(&mut v, -1);
    println!("{:?}", v);

    extend_vector(&mut v, vec![9, 10, 11, 12]);
    println!("{:?}", v);

}