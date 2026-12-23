use find_the_label::{find, print_date, START};

fn main() {
    let file = std::fs::read("photos/tree.jpg").expect("I can't open the photo");
    let more = find(&file, START + 8, 34665);
    let date = find(&file, START + more, 36867);
    print!("taken: ");
    print_date(&file, START + date);
}
