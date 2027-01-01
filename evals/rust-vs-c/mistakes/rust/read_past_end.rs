struct Server {
    message: [u8; 8],
    password: [u8; 16],
}

fn main() {
    let server = Server { message: *b"hello\0\0\0", password: *b"hunter2\0\0\0\0\0\0\0\0\0" };
    let asked: usize = std::env::args().nth(1).map_or(16, |text| text.parse().unwrap());
    println!("{}", String::from_utf8_lossy(&server.message[..asked]));
    assert_eq!(server.password.len(), 16);
}
