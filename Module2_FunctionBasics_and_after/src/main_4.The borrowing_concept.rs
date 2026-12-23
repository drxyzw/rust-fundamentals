fn own_vec(v: &mut Vec<i32>) {
    v.push(10);
    println!("{:?}", v);
}

fn own_integer(x: i32) {
    x + 1;
}

fn own_string(s: &String) {
    println!("{}", s);
}

fn main() {
    let mut my_vec = vec![1, 2, 3, 4, 5];
    let my_int = 10;
    let my_string = String::from("Hello world!");

    // this creates no problem
    own_integer(my_int);
    println!("{}", my_int);

    // creates a problem
    own_string(&my_string);
    println!("{}", my_string);
    
    // creates a problem
    own_vec(&mut my_vec);
    println!("{:?}", my_vec);
    
}