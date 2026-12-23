//! Find a piece of an old recording again.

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

/// Number i of the sound. It can be below zero. (From chapter 15.)
pub fn number(sound: &[u8], i: usize) -> f64 {
    let value = number_backwards(sound, 44 + i * 2, 2) as f64;
    if value > 32767.0 {
        value - 65536.0
    } else {
        value
    }
}

/// How much of one pitch is in the 320 numbers from `start` on? (From chapter 15.)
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

/// Which pitch is the loudest in one piece of the sound? 5 means 250 swings a second, 6 means 300, and so on.
pub fn loudest(sound: &[u8], piece: usize) -> usize {
    let mut best = 0.0;
    let mut winner = 0;
    for step in 5..65 {
        let much = how_much(sound, piece * 320, step * 50);
        if much > best {
            best = much;
            winner = step;
        }
    }
    winner
}

/// Keep only the loudest pitch of every piece. If the sound is shorter than 20 seconds, the rest stays 0.
pub fn keep(name: &str) -> [usize; 500] {
    let sound = std::fs::read(format!("sounds/{name}.wav")).expect("I can't open the sound");
    let pieces = (sound.len() - 44) / 640;
    let mut row = [0; 500];
    for piece in 0..pieces {
        row[piece] = loudest(&sound, piece);
    }
    row
}

/// Put the first number of `new` under number `start` of `old`. How many pairs agree?
pub fn agree(new: &[usize], old: &[usize], start: usize, how_many: usize) -> usize {
    let mut count = 0;
    for i in 0..how_many {
        let a = new[i];
        let b = old[start + i];
        if a <= b + 1 && b <= a + 1 {
            count = count + 1;
        }
    }
    count
}

/// Try every place. At which one do the most pairs agree?
pub fn best_place(new: &[usize], old: &[usize], how_many: usize) -> usize {
    let mut best = 0;
    let mut place = 0;
    for start in 0..old.len() - how_many + 1 {
        let count = agree(new, old, start, how_many);
        if count > best {
            best = count;
            place = start;
        }
    }
    place
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rows_from_the_book() {
        let new = [20, 24, 28];
        let old = [9, 21, 3, 20, 25, 28, 7];
        assert_eq!([0, 1, 2, 3, 4].map(|start| agree(&new, &old, start, 3)), [0, 1, 0, 3, 0]);
        assert_eq!(best_place(&new, &old, 3), 3);
    }

    #[test]
    fn one_step_apart_is_fine_and_two_are_not() {
        assert_eq!(agree(&[10, 10, 10, 10, 10], &[8, 9, 10, 11, 12], 0, 5), 3);
    }

    #[test]
    fn all_sounds_are_wav_files_that_we_can_read() {
        for name in ["message", "noisy", "very-noisy", "faster", "box-1", "box-2", "box-3", "box-4", "box-5", "box-6"] {
            let file = std::fs::read(format!("sounds/{name}.wav")).unwrap();
            assert_eq!(&file[36..40], b"data");
            assert_eq!(number_backwards(&file, 24, 4), 8000);
            assert_eq!(number_backwards(&file, 40, 4) + 44, file.len());
            for i in 0..(file.len() - 44) / 2 {
                assert!(number(&file, i).abs() <= 26000.0); // nothing is cut off
            }
        }
    }

    /// The message starts at 4.02 seconds of box 5, and the limit of 80 lies between the right and the wrong ones.
    #[test]
    fn only_box_5_passes_the_limit() {
        let new = keep("message");
        for number in 1..7 {
            let old = keep(&format!("box-{number}"));
            let place = best_place(&new, &old, 300);
            let count = agree(&new, &old, place, 300);
            assert_eq!(count >= 80, number == 5);
            if number == 5 {
                assert!(place == 100 || place == 101);
            }
        }
    }
}
