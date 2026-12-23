use join_the_dots::{count_clues, count_sources};

fn main() {
    let clues = std::fs::read_to_string("clues.txt").expect("I can't open the list");
    for question in ["day", "time", "place"] {
        let sources = count_sources(&clues, question);
        println!("{question}: {} clues, {sources} sources", count_clues(&clues, question));
    }
}
