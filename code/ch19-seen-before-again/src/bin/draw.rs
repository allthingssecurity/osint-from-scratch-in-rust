use seen_before_again::answers;

fn main() {
    let video = std::fs::read("videos/message.grey").expect("I can't open the video");
    let yes = answers(&video, 9);
    for i in 0..64 {
        if yes[i] {
            print!("# ");
        } else {
            print!(". ");
        }
        if i % 8 == 7 {
            println!();
        }
    }
}
