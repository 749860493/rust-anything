use std::hint::black_box;

#[inline(never)]
fn mix(out: &mut [f32], left: &[f32], right: &[f32]) {
    for ((out, left), right) in out.iter_mut().zip(left).zip(right) {
        *out = left * 0.75 + right * 0.25;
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
