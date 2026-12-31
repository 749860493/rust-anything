use rayon::prelude::*;
use rust_vs_python::closest;
use std::{env, error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    let words = fs::read_to_string(&args[1])?;
    let words: Vec<&str> = words.split_whitespace().collect();
    let typos = fs::read_to_string(&args[2])?;
    let typos: Vec<&str> = typos.split_whitespace().collect();
    let found: Vec<&str> = typos.par_iter().map(|typo| closest(typo, &words)).collect();
    for (typo, word) in typos.iter().zip(found) {
        println!("{typo} {word}");
    }
    Ok(())
}
