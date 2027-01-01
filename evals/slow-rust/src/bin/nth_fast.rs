fn main() {
    let text = "the quick brown fox jumps over the lazy dog ".repeat(2000);
    let letters: Vec<char> = text.chars().collect();
    let mut count = 0;
    for i in 0..letters.len() - 1 {
        if letters[i] == 'o' && letters[i + 1] == 'v' {
            count += 1;
        }
    }
    println!("{count}");
}
