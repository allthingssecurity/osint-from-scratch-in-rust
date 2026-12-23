use last_case::windows::show_overlap;

fn main() {
    let windows = std::fs::read_to_string("windows.txt").expect("I can't open the list");
    print!("{windows}");
    show_overlap(&windows);
}
