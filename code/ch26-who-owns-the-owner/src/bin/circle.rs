use who_owns_the_owner::walk;

fn main() {
    let companies = std::fs::read_to_string("circle.txt").expect("I can't open the list");
    let steps = walk(&companies, "A1");
    if steps == 10 {
        println!("I stopped after 10. Perhaps it's a circle.");
    }
}
