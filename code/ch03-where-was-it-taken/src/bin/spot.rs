use where_was_it_taken::{degrees, find, find_letter};

fn main() {
    let file = std::fs::read("photos/tree.jpg").expect("I can't open the photo");
    let notes = &file[30..];
    let list = find(notes, 8, 34853);
    let up = degrees(notes, find(notes, list, 2));
    let across = degrees(notes, find(notes, list, 4));
    println!("{up:.4} {}", find_letter(notes, list, 1));
    println!("{across:.4} {}", find_letter(notes, list, 3));
}
