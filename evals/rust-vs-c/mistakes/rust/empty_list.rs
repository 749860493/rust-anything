fn main() {
    let grades: Vec<i32> = std::env::args().skip(1).map(|text| text.parse().unwrap()).collect();
    println!("average {}", grades.iter().sum::<i32>() / grades.len() as i32);
}
