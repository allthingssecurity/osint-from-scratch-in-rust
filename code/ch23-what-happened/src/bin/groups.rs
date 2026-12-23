use what_happened::{alike, headline};

fn main() {
    let news = std::fs::read_to_string("data/news.txt").expect("I can't open the list");
    let mut groups = 0;
    for n in 0..45 {
        if alike(&news, n, n, 75) == 0 {
            groups = groups + 1;
            println!("{} x {}", alike(&news, n, 45, 75), headline(&news, n));
        }
    }
    println!("{groups} groups");
}
