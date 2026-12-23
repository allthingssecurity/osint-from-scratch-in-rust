use what_happened::alike;

fn main() {
    let news = std::fs::read_to_string("data/news.txt").expect("I can't open the list");
    for limit in [60, 70, 75, 80, 90, 100] {
        let mut groups = 0;
        for n in 0..45 {
            if alike(&news, n, n, limit) == 0 {
                groups = groups + 1;
            }
        }
        println!("{limit} percent: {groups} groups");
    }
}
