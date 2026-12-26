fn longest_word(sentence: String) -> Vec<String> {
    let words = sentence.split_whitespace().collect::<Vec<&str>>();
    let mut longest_words = Vec::<String>::new();
    let mut longest_word_count = 0;
    for word in words {
        let word_count = word.len();
        if word_count > longest_word_count {
            longest_words.clear();

            longest_word_count = word_count;
            longest_words.push(word.to_string());
        } else if word_count == longest_word_count {
            longest_words.push(word.to_string());
        }
    }
    return longest_words;
}

fn main() {
    let sentence = "the quick brown fox for jumps over thhe lazy dog".to_string();
    // println!("{}", &sentence[0..4]); // first 3 characters (0, 1, 2, 3)
    println!("{}", &sentence[1..4]); // characters  at (1, 2, 3)

    // concatenate
    // let description = format!("Title: Quick story\n{}", sentence);
    // println!("{}", description);
    // // "+" needs to be followed by &str
    // let descriptionPlus = "Title: Quick story\n".to_string() + &sentence;
    // println!("{}", descriptionPlus);

    // iterate over the characters in the sentence
    let mut n_vow = 0;
    for c in sentence.chars() {
        match c {
            'a' | 'e' | 'i' | 'o' | 'u' => {
                n_vow += 1;
                println!("Got a vowel!: {}", c)
            },
            _ => continue,
        }
    }
    println!("There are {} vowels.", n_vow);

    // // split and collect into a vector
    // // let words: Vec<&str> = sentence.split_whitespace().collect();
    // let words = sentence.split(' ').collect::<Vec<&str>>();
    // println!("{:?}", words);

    // // reverse
    // let reversed = sentence.chars().rev().collect::<String>();
    // println!("{}", reversed);

    println!("Longest word is {:?}", longest_word(sentence));
}
