use the_shop::{days, made};

fn main() {
    let record = std::fs::read_to_string("data/city-wheel-bikes-record.txt").expect("I can't open the record");
    let day = made(&record);
    println!("registered: {day}");
    println!("that's {} days ago", days("2026-12-26") - days(day));
}
