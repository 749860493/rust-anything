use regex::Regex;
use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

fn main() -> Result<(), Box<dyn Error>> {
    let request = Regex::new(r#""(\w+) (\S+) HTTP/[\d.]+" (\d{3}) (\d+)"#)?;
    let mut log = BufReader::new(File::open(env::args().nth(1).ok_or("no file")?)?);
    let mut paths: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    let mut line = String::new();
    while log.read_line(&mut line)? > 0 {
        let found = request.captures(&line).ok_or("not a request")?;
        let size: u64 = found[4].parse()?;
        let failed = u64::from(&found[3] >= "500");
        match paths.get_mut(&found[2]) {
            Some((sent, errors)) => {
                *sent += size;
                *errors += failed;
            }
            None => {
                paths.insert(found[2].to_string(), (size, failed));
            }
        }
        line.clear();
    }
    for (path, (sent, errors)) in paths {
        println!("{path} {sent} {errors}");
    }
    Ok(())
}
