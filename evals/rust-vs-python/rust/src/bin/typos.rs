use rust_vs_python::closest;
use std::{env, error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    let words = fs::read_to_string(&args[1])?;
    let words: Vec<&str> = words.split_whitespace().collect();
    for typo in fs::read_to_string(&args[2])?.split_whitespace() {
        println!("{typo} {}", closest(typo, &words));
    }
    Ok(())
}
