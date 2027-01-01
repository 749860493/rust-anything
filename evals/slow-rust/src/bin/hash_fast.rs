use std::{
    collections::HashMap,
    hash::{BuildHasherDefault, Hasher},
};

#[derive(Default)]
struct Quick(u64);

impl Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.write_u64(u64::from(*byte));
        }
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0 ^ n)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .rotate_left(26);
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

fn main() {
    let mut counts: HashMap<u64, u64, BuildHasherDefault<Quick>> = HashMap::default();
    let mut x = 1u64;
    for _ in 0..5_000_000 {
        x = (x * 1103515245 + 12345) % 2147483648;
        *counts.entry(x % 1000003).or_insert(0) += 1;
    }
    println!("{} {}", counts.len(), counts.values().max().unwrap());
}
