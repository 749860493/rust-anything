fn main() {
    let mut prices = vec![10, 20];
    let first = &prices[0];
    prices.resize(10000, 0);
    println!("{first} {}", prices[0]);
}
