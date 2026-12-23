use a_picture_is_dots::show;

fn main() {
    let small = std::fs::read("photos/small.bmp").expect("I can't open the picture");
    show(&small, 1, 1);
    let tree = std::fs::read("photos/tree.bmp").expect("I can't open the picture");
    show(&tree, 296, 120);
}
