use join_the_dots::{earliest_end, latest_start};

fn main() {
    let windows = std::fs::read_to_string("tin.txt").expect("I can't open the list");
    println!("latest start: {}", latest_start(&windows));
    println!("earliest end: {}", earliest_end(&windows));
}
