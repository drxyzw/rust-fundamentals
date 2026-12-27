use std::env;
#[derive(Debug)]
struct FileSize {
    bytes: u64,
    kilobytes: u64,
    megabytes: u64,
    gigabytes: u64,
}

impl FileSize {
    fn new(string_size: &String) -> Self {
        let string_split = string_size.split_whitespace().collect::<Vec<&str>>();
        let number = string_split[0].parse::<u64>().unwrap();
        let unit = string_split[1].to_lowercase();

        let b = match unit {
            unit if unit == "b" => number,
            unit if unit == "kb" => number * 1000,
            unit if unit == "mb" => number * 1000_000,
            _ => number * 1000_000_000,
        };

        let kb = b / 1000;
        let mb = b / 1000_000;
        let gb = b / 1000_000_000;

        Self {
            bytes: b,
            kilobytes: kb,
            megabytes: mb,
            gigabytes: gb,
        }
    }
}

fn main () {
    let args: Vec<String> = env::args().collect();
    println!("{:?}", FileSize::new(&args[1]));
}