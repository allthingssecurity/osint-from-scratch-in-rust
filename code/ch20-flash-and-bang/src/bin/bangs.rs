use flash_and_bang::bangs;

fn main() {
    let sound = std::fs::read("videos/message.wav").expect("I can't open the sound");
    let bang = bangs(&sound);
    for n in 0..250 {
        if bang[n] {
            println!("bang at beat {n}, that's {:.2} seconds", n as f64 / 25.0);
        }
    }
}
