use flash_and_bang::flashes;

fn main() {
    let video = std::fs::read("videos/message.grey").expect("I can't open the video");
    let flash = flashes(&video);
    for n in 0..250 {
        if flash[n] {
            println!("flash at beat {n}, that's {:.2} seconds", n as f64 / 25.0);
        }
    }
}
