use inside_a_video::{find, number};

fn main() {
    let file = std::fs::read("videos/message.mp4").expect("I can't open the video");
    let mut place = find(&file, 0, "moov");
    for name in ["trak", "mdia", "minf", "stbl", "stsz"] {
        place = find(&file, place + 8, name);
    }
    println!("{} pictures", number(&file, place + 16, 4));
}
