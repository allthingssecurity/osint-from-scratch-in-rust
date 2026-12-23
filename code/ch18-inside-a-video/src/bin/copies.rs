use inside_a_video::{find, number, print_date};

fn main() {
    for name in ["message", "message-saved", "message-sent"] {
        let file = std::fs::read(format!("videos/{name}.mp4")).expect("I can't open the video");
        let moov = find(&file, 0, "moov");
        let notes = find(&file, moov + 8, "mvhd");
        let made = number(&file, notes + 12, 4);
        print!("{name}: {made}, so ");
        print_date(made);
    }
}
