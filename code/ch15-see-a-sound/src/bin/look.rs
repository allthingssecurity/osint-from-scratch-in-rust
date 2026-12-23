use see_a_sound::{number, number_backwards};

fn main() {
    let sound = std::fs::read("sounds/message.wav").expect("I can't open the sound");
    println!("Numbers in one second: {}", number_backwards(&sound, 24, 4));
    println!("Bytes after the notes: {}", number_backwards(&sound, 40, 4));
    for i in 12000..12008 {
        println!("bytes {} {}: number {}", sound[44 + i * 2], sound[45 + i * 2], number(&sound, i));
    }
}
