fn phone_of(name: &str) -> Option<&'static str> {
    if name == "Ada" { Some("555-0100") } else { None }
}

fn main() {
    let name = std::env::args().nth(1).unwrap_or("Bob".to_string());
    let phone = phone_of(&name);
    println!("{} digits", phone.len());
}
