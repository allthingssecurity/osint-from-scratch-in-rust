use lock_up_the_evidence::{add_up, print_time};

fn main() {
    let mut file = std::fs::read("photos/tree.jpg").expect("I can't open the photo");
    print_time(&file);
    println!(" has the sum {}", add_up(&file));
    file[146] = 53;
    file[149] = 54;
    print_time(&file);
    println!(" has the sum {}", add_up(&file));
}
