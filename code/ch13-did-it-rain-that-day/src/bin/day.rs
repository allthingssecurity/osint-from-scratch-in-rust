use did_it_rain_that_day::piece;

fn main() {
    let table = std::fs::read_to_string("august-2024.txt").expect("I can't open the table");
    for line in table.lines() {
        if piece(line, 0) == "14" {
            println!("14 August: rain {}, high {}", piece(line, 1), piece(line, 2));
        }
    }
}
