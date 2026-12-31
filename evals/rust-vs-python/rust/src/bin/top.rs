use serde::Deserialize;
use std::{env, error::Error};

#[derive(Deserialize)]
struct Sale {
    id: u64,
    day: String,
    country: String,
    product: String,
    amount: f64,
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut rows = csv::Reader::from_path(env::args().nth(1).ok_or("no file")?)?;
    let mut sales: Vec<Sale> = rows.deserialize().collect::<Result<_, _>>()?;
    sales.sort_by(|a, b| b.amount.total_cmp(&a.amount).then(a.id.cmp(&b.id)));
    for sale in &sales[..20] {
        println!(
            "{} {} {} {} {:.2}",
            sale.id, sale.day, sale.country, sale.product, sale.amount
        );
    }
    Ok(())
}
