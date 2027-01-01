use std::hint::black_box;

#[inline(never)]
fn mix(out: &mut [f32], left: &[f32], right: &[f32]) {
    for i in 0..out.len() {
        out[i] = left[i] * 0.75 + right[i] * 0.25;
    }
}

fn main() {
    let n = black_box(1_000_000);
    let left: Vec<f32> = (0..n).map(|i| (i % 100) as f32).collect();
    let right: Vec<f32> = (0..n).map(|i| (i % 77) as f32).collect();
    let mut out = vec![0.0; n];
    for _ in 0..1000 {
        mix(&mut out, &left, &right);
    }
    println!("{}", out[n - 1]);
}
