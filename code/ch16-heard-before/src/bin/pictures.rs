use heard_before::{dot, how_much};

// The pictures of the six recordings, made as in chapter 15: time to the right, pitch upwards, dark means loud.
fn main() {
    for number in 1..7 {
        let sound = std::fs::read(format!("sounds/box-{number}.wav")).expect("I can't open the sound");
        let mut picture = std::fs::read("pictures/paper-long.bmp").expect("I can't open the paper");
        for piece in 0..500 {
            for step in 1..65 {
                let dark = how_much(&sound, piece * 320, step * 50) / 4.0;
                let mut shade = 0;
                if dark < 255.0 {
                    shade = 255 - dark as u8;
                }
                for y in 256 - step * 4..260 - step * 4 {
                    for x in piece * 2..piece * 2 + 2 {
                        let place = dot(&picture, x, y);
                        picture[place] = shade;
                        picture[place + 1] = shade;
                        picture[place + 2] = shade;
                    }
                }
            }
        }
        std::fs::write(format!("pictures/box-{number}.bmp"), picture).expect("I can't save the picture");
        println!("Done. The new picture is box-{number}.bmp.");
    }
}
