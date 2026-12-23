use join_the_dots::show_overlap;

fn main() {
    for name in ["days.txt", "with-message.txt"] {
        let windows = std::fs::read_to_string(name).expect("I can't open the list");
        print!("{name}: ");
        show_overlap(&windows);
    }
}
