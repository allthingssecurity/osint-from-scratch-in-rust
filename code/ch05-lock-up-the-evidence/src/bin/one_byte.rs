use lock_up_the_evidence::{print_fingerprint, print_time};

fn main() {
    let mut file = std::fs::read("photos/tree.jpg").expect("I can't open the photo");
    print_time(&file);
    println!();
    print_fingerprint(&file);
    file[152] = 49;
    print_time(&file);
    println!();
    print_fingerprint(&file);
}
