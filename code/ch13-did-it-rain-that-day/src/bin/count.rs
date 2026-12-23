use did_it_rain_that_day::dry;

fn main() {
    let table = std::fs::read_to_string("august-2024.txt").expect("I can't open the table");
    for letter in ['Y', 'N', '?'] {
        let mut found = 0;
        for line in table.lines() {
            if dry(line) == letter {
                found = found + 1;
            }
        }
        println!("dry {letter}: {found} days");
    }
}
