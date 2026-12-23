use my_own_door::{ask, PORT};

fn main() {
    let answer = ask(PORT, "notes.txt");
    for byte in answer {
        print!("{}", byte as char);
    }
}
