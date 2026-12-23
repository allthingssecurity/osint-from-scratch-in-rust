use flash_and_bang::brightness;

fn main() {
    let video = std::fs::read("videos/message.grey").expect("I can't open the video");
    for n in 30..36 {
        println!("picture {n}: {:.0}", brightness(&video, n));
    }
}
