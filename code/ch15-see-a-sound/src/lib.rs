//! Turn a recording into a picture.

/// Make one big number out of a few bytes that are written backwards. (From chapter 6.)
pub fn number_backwards(file: &[u8], place: usize, how_many: usize) -> usize {
    let mut total = 0;
    for i in 0..how_many {
        total = total * 256 + file[place + how_many - 1 - i] as usize;
    }
    total
}

/// The place in the file where dot (x, y) starts. (From chapter 6.)
pub fn dot(file: &[u8], x: usize, y: usize) -> usize {
    let start = number_backwards(file, 10, 4);
    let width = number_backwards(file, 18, 4);
    let height = number_backwards(file, 22, 4);
    let rows_below = height - 1 - y;
    start + rows_below * width * 3 + x * 3
}

/// Number i of the sound. It can be below zero.
pub fn number(sound: &[u8], i: usize) -> f64 {
    let value = number_backwards(sound, 44 + i * 2, 2) as f64;
    if value > 32767.0 {
        value - 65536.0
    } else {
        value
    }
}

/// How much of one pitch is in the 320 numbers from `start` on?
pub fn how_much(sound: &[u8], start: usize, pitch: usize) -> f64 {
    let mut a = 0.0;
    let mut b = 0.0;
    for i in 0..320 {
        let degrees = (i * pitch * 360) as f64 / 8000.0;
        let turn = degrees.to_radians();
        a = a + number(sound, start + i) * turn.cos();
        b = b + number(sound, start + i) * turn.sin();
    }
    (a * a + b * b).sqrt() / 160.0
}

/// Draw the picture of a sound: time goes to the right, pitch goes up, and dark means loud.
pub fn draw(name: &str) {
    let sound = std::fs::read(format!("sounds/{name}.wav")).expect("I can't open the sound");
    let mut picture = std::fs::read("pictures/paper.bmp").expect("I can't open the paper");
    for piece in 0..300 {
        for step in 1..65 {
            let dark = how_much(&sound, piece * 320, step * 50) / 2.0;
            let mut shade = 0;
            if dark < 255.0 {
                shade = 255 - dark as u8;
            }
            for y in 256 - step * 4..260 - step * 4 {
                for x in piece * 3..piece * 3 + 3 {
                    let place = dot(&picture, x, y);
                    picture[place] = shade;
                    picture[place + 1] = shade;
                    picture[place + 2] = shade;
                }
            }
        }
    }
    std::fs::write(format!("pictures/{name}.bmp"), picture).expect("I can't save the picture");
    println!("Done. The new picture is {name}.bmp.");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sound file with these numbers: 44 empty bytes, then two bytes for each number.
    fn sound(numbers: &[i16]) -> Vec<u8> {
        let mut file = vec![0; 44];
        for n in numbers {
            file.extend(n.to_le_bytes());
        }
        file
    }

    fn close(a: f64, b: f64, by: f64) {
        assert!((a - b).abs() < by, "{a} is not close to {b}");
    }

    #[test]
    fn numbers_above_and_below_zero() {
        let numbers = [0, 1, -1, 300, -300, 32767, -32768];
        let file = sound(&numbers);
        for i in 0..7 {
            assert_eq!(number(&file, i), numbers[i] as f64);
        }
    }

    #[test]
    fn all_sounds_have_44_bytes_of_notes_and_12_seconds() {
        for name in ["message", "tone", "bell", "rain"] {
            let file = std::fs::read(format!("sounds/{name}.wav")).unwrap();
            assert_eq!(&file[0..4], b"RIFF");
            assert_eq!(&file[36..40], b"data");
            assert_eq!(number_backwards(&file, 22, 2), 1); // one channel
            assert_eq!(number_backwards(&file, 24, 4), 8000);
            assert_eq!(number_backwards(&file, 34, 2), 16); // bits in a number
            assert_eq!(number_backwards(&file, 40, 4), 192000);
            assert_eq!(file.len(), 192044);
        }
    }

    /// Nothing is cut off, and the message begins softly.
    #[test]
    fn no_sound_is_too_loud() {
        for name in ["message", "tone", "bell", "rain"] {
            let file = std::fs::read(format!("sounds/{name}.wav")).unwrap();
            for i in 0..96000 {
                assert!(number(&file, i).abs() <= 18000.0);
            }
        }
        let file = std::fs::read("sounds/message.wav").unwrap();
        for i in 0..4000 {
            assert!(number(&file, i).abs() < 1500.0);
        }
    }

    #[test]
    fn a_tone_has_one_pitch() {
        let file = std::fs::read("sounds/tone.wav").unwrap();
        for step in 1..65 {
            let much = how_much(&file, 8000, step * 50);
            close(much, if step == 20 { 10000.0 } else { 0.0 }, 1.0);
        }
        close(how_much(&file, 8002, 1000), 10000.0, 1.0);
        close(how_much(&file, 8003, 1000), 10000.0, 1.0);
    }

    /// The first whistle rises: the loudest pitch goes up from piece to piece.
    #[test]
    fn the_whistle_rises() {
        let file = std::fs::read("sounds/message.wav").unwrap();
        let mut last = 0;
        for piece in 26..46 {
            let mut best = 0.0;
            let mut winner = 0;
            for step in 5..65 {
                let much = how_much(&file, piece * 320, step * 50);
                if much > best {
                    best = much;
                    winner = step;
                }
            }
            assert!(winner >= last);
            last = winner;
        }
        assert!(last * 50 > 2000);
    }
}
