use std::hint::black_box;

#[inline(never)]
fn among_first(list: &[u32], count: usize, wanted: u32) -> bool {
    for &item in &list[..count] {
        if item == wanted {
            return true;
        }
    }
    false
}

fn main() {
    let n = black_box(60_000u32);
    let list: Vec<u32> = (0..n).map(|i| i.wrapping_mul(2_654_435_761)).collect();
    let twice = (0..list.len())
        .filter(|&i| among_first(&list, i, list[i]))
        .count();
    println!("{twice}");
}
