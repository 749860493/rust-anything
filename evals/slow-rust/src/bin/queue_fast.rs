use std::collections::VecDeque;

fn main() {
    let mut queue: VecDeque<u64> = (0..200_000).collect();
    let mut total = 0;
    while let Some(n) = queue.pop_front() {
        total += n;
        if n % 3 == 0 && n > 0 {
            queue.push_back(n / 3);
        }
    }
    println!("{total}");
}
