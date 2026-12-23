use see_a_sound::how_much;

fn main() {
    let sound = std::fs::read("sounds/tone.wav").expect("I can't open the sound");
    for pitch in [500, 950, 1000, 1050, 2000] {
        println!("{pitch} swings a second: {:.0}", how_much(&sound, 8000, pitch));
    }
    println!("1000 again, two numbers later: {:.0}", how_much(&sound, 8002, 1000));
}
