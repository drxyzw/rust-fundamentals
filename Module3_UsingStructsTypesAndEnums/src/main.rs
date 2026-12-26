fn main () {
    use std::collections::HashMap;

    let field_name = String::from("Favorite color");
    let field_value = String::from("Blue");

    let mut map = HashMap::new();
    map.insert(field_name, field_value);
    println!("{:?}", map);
    // println!("{:?}", field_name); // error because the owner of field_name is now 'map'

    //----------------
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 14);

    scores.entry(String::from("Yellow")).or_insert(50);
    scores.entry(String::from("Blue")).or_insert(50);

    println!("{:?}", scores);

    //----------------
    let text = "Hello world wonderful world";
    let mut map_word = HashMap::new();
    for word in text.split_whitespace() {
        let count = map_word.entry(word).or_insert(0);
        *count += 1;
    }
    println!("{map_word:?}");
}