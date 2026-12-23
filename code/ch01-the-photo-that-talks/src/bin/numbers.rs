fn main() {
    let file = std::fs::read("photos/tree.jpg").expect("I can't open the photo");
    println!("This photo is {} bytes long.", file.len());
    for i in 0..16 {
        print!("{} ", file[i]);
    }
    println!();
}
