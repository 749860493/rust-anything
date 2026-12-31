use serde::{Deserialize, Serialize};
use std::{
    env,
    error::Error,
    fs::File,
    io::{BufRead, BufReader, BufWriter, Write, stdout},
};

#[derive(Deserialize, Serialize)]
struct Item {
    name: String,
    cents: u64,
    count: u64,
}

#[derive(Deserialize, Serialize)]
struct Order {
    id: u64,
    customer: String,
    country: String,
    items: Vec<Item>,
    #[serde(default)]
    total: u64,
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut orders = BufReader::new(File::open(env::args().nth(1).ok_or("no file")?)?);
    let mut out = BufWriter::new(stdout().lock());
    let mut line = String::new();
    while orders.read_line(&mut line)? > 0 {
        let mut order: Order = serde_json::from_str(&line)?;
        order.total = order.items.iter().map(|item| item.cents * item.count).sum();
        if order.total >= 10000 {
            serde_json::to_writer(&mut out, &order)?;
            out.write_all(b"\n")?;
        }
        line.clear();
    }
    out.flush()?;
    Ok(())
}
