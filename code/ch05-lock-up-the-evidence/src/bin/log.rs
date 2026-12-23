use lock_up_the_evidence::print_fingerprint;

fn main() {
    let today = "23 December 2026";
    let name = "photos/tree.jpg";
    let file = std::fs::read(name).expect("I can't open the photo");
    print!("{today} | {name} | {} bytes | ", file.len());
    print_fingerprint(&file);
}
