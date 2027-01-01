#[derive(Default)]
struct User {
    scores: [i32; 4],
    admin: i32,
}

fn main() {
    let mut user = User::default();
    let count: usize = std::env::args().nth(1).map_or(5, |text| text.parse().unwrap());
    for i in 0..count {
        user.scores[i] = 1;
    }
    println!("{}", if user.admin != 0 { "admin" } else { "guest" });
}
