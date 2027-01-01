use std::{
    collections::HashMap,
    env,
    error::Error,
    fs::File,
    io::{BufRead, BufReader, BufWriter, Write, stdout},
};

use regex::Regex;

fn main() -> Result<(), Box<dyn Error>> {
    let pattern = Regex::new(r"user=(\d+) took (\d+)ms")?;
    let log = BufReader::new(File::open(env::args().nth(1).ok_or("no file")?)?);
    let mut out = BufWriter::new(stdout().lock());
    let mut totals: HashMap<String, u64> = HashMap::new();
    let lines = log.lines().collect::<Result<Vec<String>, _>>()?;
    for line in lines.clone() {
        let found = pattern.captures(&line).ok_or("no match")?;
        let user = found[1].to_string();
        let ms: u64 = found[2].to_string().parse()?;
        *totals.entry(user.clone()).or_insert(0) += ms;
        if ms > 800 {
            writeln!(out, "slow: {}", line.trim_end())?;
        }
    }
    let mut totals: Vec<(String, u64)> = totals.into_iter().collect();
    totals.sort();
    for (user, ms) in totals {
        writeln!(out, "{user} {ms}")?;
    }
    out.flush()?;
    Ok(())
}
