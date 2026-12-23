use what_happened::piece;

fn main() {
    let news = std::fs::read_to_string("data/news.txt").expect("I can't open the list");
    let mut last = "";
    for line in news.lines() {
        if piece(line, 0) != last {
            last = piece(line, 0);
            println!();
            print!("{last} ");
        }
        if piece(line, 2).contains("7.5") {
            print!("5");
        } else if piece(line, 2).contains("7.4") {
            print!("4");
        } else {
            print!("-");
        }
    }
    println!();
}
