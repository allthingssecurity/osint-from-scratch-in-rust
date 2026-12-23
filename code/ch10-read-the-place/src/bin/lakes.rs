use read_the_place::piece;

fn main() {
    let places = std::fs::read_to_string("places.txt").expect("I can't open the list");
    let mut count = 0;
    for line in places.lines() {
        if piece(line, 0) == "lake" {
            count = count + 1;
            println!("{}", piece(line, 3));
        }
    }
    println!("There are {count} lakes.");
}
