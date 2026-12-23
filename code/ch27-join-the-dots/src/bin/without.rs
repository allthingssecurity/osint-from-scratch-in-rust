use join_the_dots::{piece, show_overlap};

fn main() {
    let windows = std::fs::read_to_string("with-message.txt").expect("I can't open the list");
    for line in windows.lines() {
        let others = windows.replace(&format!("{line}\n"), "");
        print!("without {}: ", piece(line, 0));
        show_overlap(&others);
    }
}
