use lock_up_the_evidence::{add_in_order, print_time};

fn main() {
    let mut file = std::fs::read("photos/tree.jpg").expect("I can't open the photo");
    print_time(&file);
    println!(" has the sum {}", add_in_order(&file));
    file[145] = file[145] - 1;
    file[146] = file[146] + 1;
    file[148] = file[148] + 1;
    file[149] = file[149] - 1;
    print_time(&file);
    println!(" has the sum {}", add_in_order(&file));
    std::fs::write("photos/tree-morning.jpg", file).expect("I can't save the photo");
}
