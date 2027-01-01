//! This is a library ahta provides utilities for command-line tools.
//! So far it only provides a functionn to read a line from stdio.
//! # Examples:
//! ```
//! use CLI_UTILS::read_stdin;
//! let input = read_stdin();
//! ```
//! # Panics:
//! The 'read_stdio' function will panic if it fails to read a line with a message "Failed to read input line".
use std::io::{BufRead, BufReader};
// #[cfg(not(doctest))]
pub mod colors;
pub mod config;

/// This function reads a line from stdin and returns it as a String
/// It will panic if it fails to read a line with a message "Failed to read input line".
/// # Examples:
/// ```
/// use CLI_UTILS::read_stdin;
/// let input = read_stdin();
/// ```
pub fn read_stdin() -> String {
    // let red_string = colors::red("This is a red string");
    let stdin = std::io::stdin();
    let mut reader = BufReader::new(stdin.lock());
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .expect("Failed to read input line");
    line.trim().to_string()
}
