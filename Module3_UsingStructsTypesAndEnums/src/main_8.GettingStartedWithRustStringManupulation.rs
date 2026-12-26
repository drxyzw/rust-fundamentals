fn main() {
    let sentence = "the quick brown fox for jumps over thhe lazy dog".to_string();
    // println!("{}", &sentence[0..4]); // first 3 characters (0, 1, 2, 3)

    // // concatenate
    // let description = format!("Title: Quick story\n{}", sentence);
    // print!("{}", description);

    // iterate over the characters in the sentence
    // for c in sentence.chars() {
    //     match c {
    //         'a' | 'e' | 'i' | 'o' | 'u' => println!("Got a vowel!"),
    //         _ => continue,
    //     }
    // }

    // split and collect into a vector
    // let words: Vec<&str> = sentence.split_whitespace().collect();
    let words = sentence.split(' ').collect::<Vec<&str>>();
    println!("{:?}", words);

    // reverse
    let reversed = sentence.chars().rev().collect::<String>();
    println!("{}", reversed);
}
