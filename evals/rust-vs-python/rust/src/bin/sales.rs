use std::{collections::BTreeMap, env, error::Error};

fn main() -> Result<(), Box<dyn Error>> {
    let mut rows = csv::Reader::from_path(env::args().nth(1).ok_or("no file")?)?;
    let mut totals: BTreeMap<String, f64> = BTreeMap::new();
    for row in rows.records() {
        let row = row?;
        let amount: f64 = row[4].parse()?;
        match totals.get_mut(&row[2]) {
            Some(total) => *total += amount,
            None => {
                totals.insert(row[2].to_string(), amount);
            }
        }
    }
    for (country, total) in totals {
        println!("{country} {total:.2}");
    }
    Ok(())
}
