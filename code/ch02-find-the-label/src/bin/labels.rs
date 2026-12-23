use find_the_label::{number, START};

fn main() {
    let file = std::fs::read("photos/tree.jpg").expect("I can't open the photo");
    let list = START + 8;
    let lines = number(&file, list, 2);
    println!("The list has {lines} lines.");
    for i in 0..lines {
        let line = list + 2 + i * 12;
        println!("label {}, look at {}", number(&file, line, 2), number(&file, line + 8, 4));
    }
}
