fn main() {
    let mut name = [0u8; 8];
    let given = std::env::args().nth(1).unwrap_or("Bartholomew the Second".to_string());
    name[..given.len()].copy_from_slice(given.as_bytes());
    println!("{}", String::from_utf8_lossy(&name));
}
