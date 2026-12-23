use who_owns_the_owner::print_names;

fn main() {
    let companies = std::fs::read_to_string("companies.txt").expect("I can't open the list");
    print_names(&companies, "TATA MOTORS PASSENGER VEHICLES LIMITED");
    print_names(&companies, "TATA MOTORS LIMITED");
}
