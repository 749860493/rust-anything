fn main() {
    let side: i32 = std::env::args().nth(1).map_or(30000, |text| text.parse().unwrap());
    let bytes = side * side * 4;
    println!("{bytes} bytes");
}
