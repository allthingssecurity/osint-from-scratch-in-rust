use read_the_place::ask;

fn main() {
    let places = std::fs::read_to_string("places.txt").expect("I can't open the list");
    ask(&places, 1000.0, 1000.0, 1000.0);
}
