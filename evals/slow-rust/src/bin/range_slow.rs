use std::hint::black_box;

fn main() {
    let (short, long) = (black_box(700u64), black_box(1000u64));
    let mut triples = 0u64;
    for a in 1..=short {
        for b in a..=short {
            for c in b..=long {
                triples += u64::from(a * a + b * b == c * c);
            }
        }
    }
    println!("{triples}");
}
