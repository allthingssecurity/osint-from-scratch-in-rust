use my_own_door::photo::print_spot;
use my_own_door::{ask, PORT};

fn main() {
    let answer = ask(PORT, "photos/nest.jpg");
    print_spot(&answer);
}
