use seen_before::{answers, count_different};

fn main() {
    let old = std::fs::read("photos/tree.bmp").expect("I can't open the picture");
    let new = std::fs::read("photos/tree-no-lamp.bmp").expect("I can't open the picture");
    let a = answers(&old);
    let b = answers(&new);
    println!("{} of 64 differ", count_different(&a, &b));
    for i in 0..64 {
        if a[i] != b[i] {
            print!("X ");
        } else {
            print!(". ");
        }
        if i % 8 == 7 {
            println!();
        }
    }
}
