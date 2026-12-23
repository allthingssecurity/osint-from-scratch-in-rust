use last_case::sound::same_side;

fn main() {
    let video = std::fs::read("evidence/video.wav").expect("I can't open the sound");
    let other = std::fs::read("evidence/sound.wav").expect("I can't open the sound");
    println!("the video's sound and a copy of it: {} of 100", same_side(&video, 8000, &video, 8000));
    let mut best = 0;
    for start in 8000 + 35 * 320..8000 + 37 * 320 {
        let same = same_side(&video, 8000, &other, start);
        if same > best {
            best = same;
        }
    }
    println!("the video's sound and the other phone: {best} of 100, at most");
}
