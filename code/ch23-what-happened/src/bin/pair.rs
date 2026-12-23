use what_happened::{headline, percent};

fn main() {
    let news = std::fs::read_to_string("data/news.txt").expect("I can't open the list");
    let first = headline(&news, 0);
    println!("{first}");
    for n in [42, 31] {
        let other = headline(&news, n);
        println!("{} percent: {other}", percent(first, other));
    }
}
