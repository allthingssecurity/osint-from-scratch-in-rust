use inside_a_video::print_boxes;

fn main() {
    let file = std::fs::read("videos/message.mp4").expect("I can't open the video");
    print_boxes(&file, 0, file.len());
}
