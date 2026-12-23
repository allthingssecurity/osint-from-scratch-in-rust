use seen_before::{answers, count_different};

fn main() {
    let tree = std::fs::read("photos/tree.bmp").expect("I can't open the picture");
    let ours = answers(&tree);
    for n in 1..13 {
        let old = std::fs::read(format!("photos/box-{n}.bmp")).expect("I can't open the picture");
        let count = count_different(&ours, &answers(&old));
        print!("box {n}: {count}");
        if count <= 5 {
            print!("  <- look at this one");
        }
        println!();
    }
}
