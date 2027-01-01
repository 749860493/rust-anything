enum Plan {
    Free,
    Pro,
    Team,
}

fn price(plan: Plan) -> i32 {
    match plan {
        Plan::Free => 0,
        Plan::Pro => 19,
    }
}

fn main() {
    println!("{} {} {}", price(Plan::Free), price(Plan::Pro), price(Plan::Team));
}
