use last_case::video::{find, number, print_date};

fn main() {
    let file = std::fs::read("evidence/video.mp4").expect("I can't open the video");
    let moov = find(&file, 0, "moov");
    let notes = find(&file, moov + 8, "mvhd");
    let seconds = number(&file, notes + 12, 4);
    print!("world time:  ");
    print_date(seconds);
    print!("Indian time: ");
    print_date(seconds + 19800);
}
