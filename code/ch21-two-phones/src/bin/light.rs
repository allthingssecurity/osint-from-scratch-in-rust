use two_phones::{flashes, pairs};

fn main() {
    let message = std::fs::read("videos/message.grey").expect("I can't open the video");
    let second = std::fs::read("videos/second.grey").expect("I can't open the video");
    let ours = flashes(&message);
    let theirs = flashes(&second);
    for later in 0..125 {
        let count = pairs(&theirs, &ours, later);
        if count > 0 {
            println!("{later} beats later, {:.2} seconds: {count} fit", later as f64 / 25.0);
        }
    }
}
