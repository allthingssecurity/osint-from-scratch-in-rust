fn main() {
    let mut file = std::fs::read("photos/tree.jpg").expect("I can't open the photo");
    let mut place = 134;
    for byte in "2026:12:23 08:10:00".bytes() {
        file[place] = byte;
        place = place + 1;
    }
    std::fs::write("photos/tree-today.jpg", file).expect("I can't save the photo");
    println!("Done. The new photo is tree-today.jpg.");
}
