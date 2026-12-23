use the_shop::print_after;

fn main() {
    let page = std::fs::read_to_string("data/city-wheel.html").expect("I can't open the page");
    println!("links:");
    print_after(&page, "href=");
    println!("pictures:");
    print_after(&page, "src=");
}
