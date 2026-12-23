use std::fs::File;
use std::io::{BufRead, BufReader};
use std::io::{BufWriter, Write};
fn main() {
    let file = File::open("nun_existent_file.txt");
    let file = match file {
        Ok(file) => file,
        Err(error) => {
            match error.kind() {
                std::io::ErrorKind::NotFound => {
                    panic!("File not found: {}", error);
                },
                std::io::ErrorKind::PermissionDenied => {
                    panic!("Permission error in a file: {}", error)
                },
                _ => {
                    panic!("Error opening the file: {}", error);
                }
            }
        }
    };
    let reader = BufReader::new(file);
    for line in reader.lines() {
        match line {
            Ok(line) => println!("{}", line),
            Err(error) => {
                panic!("Error reading lines {}", error)
            }
        }
    }

    // Write a file
    let output_file = File::create("non_existent_output_file.txt").unwrap();
    let mut writer = BufWriter::new(output_file);
    let reader2 = BufReader::new(File::open("nun_existent_file.txt").unwrap());
    for line in reader2.lines() {
        writeln!(writer, "{}", line.unwrap()).unwrap();
    }
    writer.flush().unwrap();
}
