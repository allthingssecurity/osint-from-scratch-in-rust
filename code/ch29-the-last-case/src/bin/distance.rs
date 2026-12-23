use last_case::sound::{bangs, pairs};
use last_case::video::splashes;

fn main() {
    let video = std::fs::read("evidence/video.grey").expect("I can't open the video");
    let sound = std::fs::read("evidence/video.wav").expect("I can't open the sound");
    let splash = splashes(&video);
    let crash = bangs(&sound);
    for gap in 0..125 {
        let count = pairs(&splash, &crash, gap);
        if count > 0 {
            println!("gap of {gap} beats: {count} of 4 splashes, {:.0} metres", gap as f64 / 25.0 * 343.0);
        }
    }
}
