use last_case::sound::bangs;
use last_case::video::splashes;

fn print_beats(name: &str, row: &[bool]) {
    print!("{name}:");
    for n in 0..250 {
        if row[n] {
            print!(" {n}");
        }
    }
    println!();
}

fn main() {
    let video = std::fs::read("evidence/video.grey").expect("I can't open the video");
    let sound = std::fs::read("evidence/video.wav").expect("I can't open the sound");
    let other = std::fs::read("evidence/sound.wav").expect("I can't open the sound");
    print_beats("splashes in the video", &splashes(&video));
    print_beats("crashes in the video ", &bangs(&sound));
    print_beats("crashes in the sound ", &bangs(&other));
}
