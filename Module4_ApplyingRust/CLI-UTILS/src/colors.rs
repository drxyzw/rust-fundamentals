//! ANSI color codes for use in terminal output. With helper functions to wrap strings in color codes.
//! # Examples:
//! ```ignore
//! use CLI_UTILS::colors::{red, blue};
//! let red_string = red("This is a red string");
//! let blue_string = red("This is a blue string");
//! println!("{}", red_string);
//! println!("{}", blue_string);
//! ```
//! 

/// Returns a string wrapper in ANSI red color codes.
/// # Examples
/// ```
/// use CLI_UTILS::colors::red;
/// let red_string = red("This is a red string");
/// ```
pub fn red(s: &str) -> String {
    format!("\x1b[31m{}\x1b[0m", s)
}

pub fn blue(s: &str) -> String {
    format!("\x1b[34m{}\x1b[0m", s)
}

fn examples() {
    let red_string = red("This is a red string");
    let blue_string = red("This is a blue string");
}
