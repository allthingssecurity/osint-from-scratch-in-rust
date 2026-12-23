fn main() {
    let file = std::fs::read("photos/tree.jpg").expect("I can't open the photo");
    for i in 0..192 {
        let byte = file[i];
        if byte >= 33 && byte <= 126 {
            print!("{}", byte as char);
        } else {
            print!(".");
        }
        if i % 16 == 15 {
            println!();
        }
    }
}
