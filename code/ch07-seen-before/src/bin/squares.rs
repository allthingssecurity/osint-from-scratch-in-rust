use seen_before::{dot, shrink};

fn main() {
    let mut file = std::fs::read("photos/tree.bmp").expect("I can't open the picture");
    let small = shrink(&file);
    for y in 0..400 {
        for x in 0..600 {
            let grey = small[y / 50 * 8 + x / 75] as u8;
            let place = dot(&file, x, y);
            file[place] = grey;
            file[place + 1] = grey;
            file[place + 2] = grey;
        }
    }
    std::fs::write("photos/tree-squares.bmp", file).expect("I can't save the picture");
    println!("Done. The new picture is tree-squares.bmp.");
}
