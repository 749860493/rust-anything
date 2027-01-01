use std::hint::black_box;

fn main() {
    let (short, long) = (black_box(700u64), black_box(1000u64));
    let mut triples = 0u64;
    for a in 1..short + 1 {
        for b in a..short + 1 {
            for c in b..long + 1 {
                triples += u64::from(a * a + b * b == c * c);
            }
        }
    }
    println!("{triples}");
}
