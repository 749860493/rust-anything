fn main() {
    let mut queue: Vec<u64> = (0..200_000).collect();
    let mut total = 0;
    while !queue.is_empty() {
        let n = queue.remove(0);
        total += n;
        if n % 3 == 0 && n > 0 {
            queue.push(n / 3);
        }
    }
    println!("{total}");
}
