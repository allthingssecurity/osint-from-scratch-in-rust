use two_phones::{bangs, pairs};

fn main() {
    let message = std::fs::read("videos/message.wav").expect("I can't open the sound");
    let second = std::fs::read("videos/second.wav").expect("I can't open the sound");
    let ours = bangs(&message);
    let theirs = bangs(&second);
    for later in 0..125 {
        let count = pairs(&theirs, &ours, later);
        if count > 0 {
            println!("{later} beats later, {:.2} seconds: {count} fit", later as f64 / 25.0);
        }
    }
}
