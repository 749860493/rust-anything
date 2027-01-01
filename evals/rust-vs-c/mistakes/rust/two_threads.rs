fn main() {
    let mut votes = [0; 2];
    let ballots = "abbabaabbabaabbabaab";
    let mut count = || {
        for ballot in ballots.bytes() {
            for i in 0..100000 {
                votes[(ballot as usize + i) % 2] += 1;
            }
        }
    };
    std::thread::scope(|threads| {
        threads.spawn(&mut count);
        threads.spawn(&mut count);
    });
    println!("{} votes", votes[0] + votes[1]);
}
