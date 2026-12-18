// error_handling_advanced.rs
// Advanced error handling: custom errors, thiserror/anyhow style, From.

use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum AppError {
    Parse(ParseIntError),
    NotFound(String),
    Other(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Parse(e) => write!(f, "parse error: {}", e),
            AppError::NotFound(s) => write!(f, "not found: {}", s),
            AppError::Other(s) => write!(f, "other: {}", s),
        }
    }
}

impl std::error::Error for AppError {}

impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self { AppError::Parse(e) }
}

fn parse_and_double(s: &str) -> Result<i32, AppError> {
    let n: i32 = s.parse()?; // uses From<ParseIntError>
    if n < 0 { return Err(AppError::Other("negative".into())); }
    Ok(n * 2)
}

fn find(id: i32) -> Result<String, AppError> {
    if id == 1 { Ok("found".into()) } else { Err(AppError::NotFound(format!("{}", id))) }
}

fn main() {
    println!("{:?}", parse_and_double("5"));
    println!("{:?}", parse_and_double("x"));
    println!("{:?}", find(2));
    // anyhow/thiserror crates simplify this boilerplate in real projects.
}
