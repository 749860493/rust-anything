use std::{
    collections::HashMap,
    env,
    error::Error,
    fs::File,
    io::{BufWriter, Read, Write, stdout},
};

use regex::Regex;

fn main() -> Result<(), Box<dyn Error>> {
    let pattern = Regex::new(r"user=(\d+) took (\d+)ms")?;
    let log = File::open(env::args().nth(1).ok_or("no file")?)?;
    let mut out = BufWriter::new(stdout().lock());
    let mut totals: HashMap<String, u64> = HashMap::new();
    let mut line = String::new();
    for byte in log.bytes() {
        let byte = byte?;
        if byte != b'\n' {
            line.push(byte.into());
            continue;
        }
        let found = pattern.captures(&line).ok_or("no match")?;
        let ms: u64 = found[2].parse()?;
        match totals.get_mut(&found[1]) {
            Some(total) => *total += ms,
            None => {
                totals.insert(found[1].to_string(), ms);
            }
        }
        if ms > 800 {
            writeln!(out, "slow: {}", line.trim_end())?;
        }
        line.clear();
    }
    let mut totals: Vec<(String, u64)> = totals.into_iter().collect();
    totals.sort();
    for (user, ms) in totals {
        writeln!(out, "{user} {ms}")?;
    }
    out.flush()?;
    Ok(())
}
