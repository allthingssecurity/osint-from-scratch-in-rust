use the_shop::print_saved;

fn main() {
    let archive = std::fs::read_to_string("data/archive.txt").expect("I can't open the list");
    print_saved(&archive, "city-wheel-bikes.example");
    print_saved(&archive, "sunny-lane-cycles.example");
}
