use my_own_door::{ask, PORT};

fn main() {
    let names = [
        "index.html",
        "nothing.html",
        "photos/nest.jpg",
        "notes.txt",
        "index.html.bak",
        "photos/",
    ];
    for name in names {
        let answer = ask(PORT, name);
        if answer[9..].starts_with("200".as_bytes()) {
            println!("open:   {name}");
        } else {
            println!("closed: {name}");
        }
    }
}
