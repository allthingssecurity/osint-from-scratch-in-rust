use find_the_label::{find, print_date, START};

fn main() {
    let file = std::fs::read("photos/tree-saved.jpg").expect("I can't open the photo");
    let changed = find(&file, START + 8, 306);
    if changed > 0 {
        print!("last changed: ");
        print_date(&file, START + changed);
    }
    let more = find(&file, START + 8, 34665);
    let date = find(&file, START + more, 36867);
    print!("taken:        ");
    print_date(&file, START + date);
}
