use any_photo::print_spot;

fn main() {
    let names = [
        "photos/tree.jpg",
        "photos/tree-backwards.jpg",
        "photos/tree-no-spot.jpg",
        "photos/tree-sent.jpg",
        "photos/tree-cut.jpg",
    ];
    for name in names {
        let file = std::fs::read(name).expect("I can't open the photo");
        print!("{name}: ");
        print_spot(&file);
    }
}
