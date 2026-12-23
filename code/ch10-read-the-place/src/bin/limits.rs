use read_the_place::ask;

fn main() {
    let places = std::fs::read_to_string("places.txt").expect("I can't open the list");
    for limit in [900.0, 1000.0, 1100.0] {
        println!("Everything within {limit} metres:");
        ask(&places, limit, limit, limit);
    }
    println!("Railway 500, tower 1500, station 1000:");
    ask(&places, 500.0, 1500.0, 1000.0);
}
