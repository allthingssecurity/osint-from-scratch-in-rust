use who_owns_the_owner::walk;

fn main() {
    let companies = std::fs::read_to_string("companies.txt").expect("I can't open the list");
    let steps = walk(&companies, "213800WSGIIZCXF1P572");
    println!("{steps} companies");
}
