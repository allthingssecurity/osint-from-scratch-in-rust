use inside_a_video::{find, number, print_date};

fn main() {
    let file = std::fs::read("videos/message.mp4").expect("I can't open the video");
    let moov = find(&file, 0, "moov");
    let notes = find(&file, moov + 8, "mvhd");
    let made = number(&file, notes + 12, 4);
    println!("seconds since 1904: {made}");
    print!("world time:  ");
    print_date(made);
    print!("Indian time: ");
    print_date(made + 19800);
    println!("length: {} seconds", number(&file, notes + 24, 4) / number(&file, notes + 20, 4));
}
