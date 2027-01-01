fn main() {
    let text = "the quick brown fox jumps over the lazy dog ".repeat(2000);
    let mut count = 0;
    for i in 0..text.chars().count() - 1 {
        if text.chars().nth(i) == Some('o') && text.chars().nth(i + 1) == Some('v') {
            count += 1;
        }
    }
    println!("{count}");
}
