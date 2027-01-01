fn main() {
    let discount: i32;
    if std::env::args().len() > 1 {
        discount = 10;
    }
    println!("Ada pays {}", 100 - discount);
}
