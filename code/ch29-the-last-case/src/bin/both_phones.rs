use last_case::sound::{bangs, pairs};

fn main() {
    let video = std::fs::read("evidence/video.wav").expect("I can't open the sound");
    let other = std::fs::read("evidence/sound.wav").expect("I can't open the sound");
    let first = bangs(&video);
    let second = bangs(&other);
    for later in 0..125 {
        let count = pairs(&first, &second, later);
        if count > 0 {
            println!("{later} beats later: {count} of 4 crashes fit");
        }
    }
}
