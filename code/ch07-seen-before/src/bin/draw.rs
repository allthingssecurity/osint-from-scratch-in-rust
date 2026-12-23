use seen_before::answers;

fn main() {
    let file = std::fs::read("photos/tree.bmp").expect("I can't open the picture");
    let yes = answers(&file);
    for i in 0..64 {
        if yes[i] {
            print!("# ");
        } else {
            print!(". ");
        }
        if i % 8 == 7 {
            println!();
        }
    }
}
