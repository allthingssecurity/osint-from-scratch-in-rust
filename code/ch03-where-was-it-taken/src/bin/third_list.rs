use where_was_it_taken::{find, number};

fn main() {
    let file = std::fs::read("photos/tree.jpg").expect("I can't open the photo");
    let notes = &file[30..];
    let list = find(notes, 8, 34853);
    let lines = number(notes, list, 2);
    println!("The third list has {lines} lines.");
    for i in 0..lines {
        let line = list + 2 + i * 12;
        println!("label {}, look at {}", number(notes, line, 2), number(notes, line + 8, 4));
    }
}
