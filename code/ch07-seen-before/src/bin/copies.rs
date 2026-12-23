use seen_before::{answers, count_different};

fn main() {
    let tree = std::fs::read("photos/tree.bmp").expect("I can't open the picture");
    let ours = answers(&tree);
    for name in ["smaller", "brighter", "poor", "cut-a-little", "cut-a-lot", "mirror"] {
        let copy = std::fs::read(format!("photos/{name}.bmp")).expect("I can't open the picture");
        println!("{name}: {} of 64 differ", count_different(&ours, &answers(&copy)));
    }
}
