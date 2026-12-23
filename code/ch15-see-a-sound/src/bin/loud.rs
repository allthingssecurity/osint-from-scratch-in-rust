use see_a_sound::{dot, number};

fn main() {
    let sound = std::fs::read("sounds/message.wav").expect("I can't open the sound");
    let mut picture = std::fs::read("pictures/paper.bmp").expect("I can't open the paper");
    for piece in 0..300 {
        let mut biggest = 0.0;
        for i in piece * 320..piece * 320 + 320 {
            let far = number(&sound, i).abs();
            if far > biggest {
                biggest = far;
            }
        }
        let bar = (biggest / 50.0) as usize;
        for y in 256 - bar..256 {
            for x in piece * 3..piece * 3 + 3 {
                let place = dot(&picture, x, y);
                picture[place] = 0;
                picture[place + 1] = 0;
                picture[place + 2] = 0;
            }
        }
    }
    std::fs::write("pictures/loud.bmp", picture).expect("I can't save the picture");
    println!("Done. The new picture is loud.bmp.");
}
