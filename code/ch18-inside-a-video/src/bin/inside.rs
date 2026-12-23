use inside_a_video::{find, number, print_boxes};

fn main() {
    let file = std::fs::read("videos/message.mp4").expect("I can't open the video");
    let moov = find(&file, 0, "moov");
    print_boxes(&file, moov + 8, moov + number(&file, moov, 4));
}
