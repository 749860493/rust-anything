use std::{
    env,
    error::Error,
    fs::File,
    io::{BufRead, BufReader, BufWriter, Write, stdout},
};

use regex::Regex;

fn main() -> Result<(), Box<dyn Error>> {
    let pattern = Regex::new(r"user=(\d+) took (\d+)ms")?;
    let mut log = BufReader::new(File::open(env::args().nth(1).ok_or("no file")?)?);
    let mut out = BufWriter::new(stdout().lock());
    let mut totals: Vec<(String, u64)> = Vec::new();
    let mut line = String::new();
    while log.read_line(&mut line)? > 0 {
        let found = pattern.captures(&line).ok_or("no match")?;
        let ms: u64 = found[2].parse()?;
        match totals.iter_mut().find(|(user, _)| *user == found[1]) {
            Some((_, total)) => *total += ms,
            None => totals.push((found[1].to_string(), ms)),
        }
        if ms > 800 {
            writeln!(out, "slow: {}", line.trim_end())?;
        }
        line.clear();
    }
    totals.sort();
    for (user, ms) in totals {
        writeln!(out, "{user} {ms}")?;
    }
    out.flush()?;
    Ok(())
}
