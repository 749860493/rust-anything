use std::collections::HashMap;

fn main() {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    let mut x = 1u64;
    for _ in 0..5_000_000 {
        x = (x * 1103515245 + 12345) % 2147483648;
        *counts.entry(x % 1000003).or_insert(0) += 1;
    }
    println!("{} {}", counts.len(), counts.values().max().unwrap());
}
