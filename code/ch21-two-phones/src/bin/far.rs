use two_phones::{bangs, flashes, pairs};

fn main() {
    let video = std::fs::read("videos/second.grey").expect("I can't open the video");
    let sound = std::fs::read("videos/second.wav").expect("I can't open the sound");
    let flash = flashes(&video);
    let bang = bangs(&sound);
    for gap in 0..125 {
        let count = pairs(&flash, &bang, gap);
        if count > 0 {
            println!("gap of {gap} beats: {count} of 3 flashes, {:.0} metres", gap as f64 / 25.0 * 343.0);
        }
    }
}
