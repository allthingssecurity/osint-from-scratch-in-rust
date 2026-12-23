use who_owns_the_owner::print_card;

fn main() {
    let companies = std::fs::read_to_string("companies.txt").expect("I can't open the list");
    print_card(&companies, "213800EQUW8VNXC86H19");
}
