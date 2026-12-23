use read_the_place::{nearest, number, piece};

fn main() {
    let places = std::fs::read_to_string("places.txt").expect("I can't open the list");
    for line in places.lines() {
        if piece(line, 0) == "lake" {
            let north = number(line, 1);
            let east = number(line, 2);
            print!("{}:", piece(line, 3));
            print!(" rail {:.0}", nearest(&places, "rail", north, east));
            print!(", tower {:.0}", nearest(&places, "tower", north, east));
            println!(", station {:.0}", nearest(&places, "station", north, east));
        }
    }
}
