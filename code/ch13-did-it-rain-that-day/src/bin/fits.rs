use did_it_rain_that_day::{both, dry, hot, piece};

fn main() {
    let table = std::fs::read_to_string("august-2024.txt").expect("I can't open the table");
    let mut out = 0;
    for line in table.lines() {
        let answer = both(dry(line), hot(line));
        if answer == 'N' {
            out = out + 1;
        } else {
            println!("{} August: dry {}, hot {} -> {answer}", piece(line, 0), dry(line), hot(line));
        }
    }
    println!("{out} days are ruled out.");
}
