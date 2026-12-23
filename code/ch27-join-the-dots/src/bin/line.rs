use join_the_dots::{next_start, nice, piece, whole, NEVER};

fn main() {
    let events = std::fs::read_to_string("events.txt").expect("I can't open the list");
    let mut when = next_start(&events, 0);
    while when != NEVER {
        for line in events.lines() {
            if whole(line, 0) == when {
                println!("{} | {} | {}", nice(piece(line, 0)), nice(piece(line, 1)), piece(line, 2));
            }
        }
        when = next_start(&events, when);
    }
}
