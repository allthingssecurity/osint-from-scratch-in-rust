//! Measure the hum of a recording, and find it in the true record of the British grid.

/// Make one big number out of a few bytes that are written backwards. (From chapter 6.)
pub fn number_backwards(file: &[u8], place: usize, how_many: usize) -> usize {
    let mut total = 0;
    for i in 0..how_many {
        total = total * 256 + file[place + how_many - 1 - i] as usize;
    }
    total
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

/// How much of one pitch is in the 4000 numbers from `start` on? That's 10 seconds. (From chapter 15, with other numbers.)
pub fn how_much(sound: &[u8], start: usize, pitch: f64) -> f64 {
    let mut a = 0.0;
    let mut b = 0.0;
    for i in 0..4000 {
        let degrees = i as f64 * pitch * 360.0 / 400.0;
        let turn = degrees.to_radians();
        a = a + number(sound, start + i) * turn.cos();
        b = b + number(sound, start + i) * turn.sin();
    }
    (a * a + b * b).sqrt() / 2000.0
}

/// The pitch of the hum in one piece of 10 seconds: the strongest one between 49.7 and 50.3.
pub fn hum(sound: &[u8], piece: usize) -> f64 {
    let mut best = 0.0;
    let mut winner = 0.0;
    for step in 0..61 {
        let pitch = 49.7 + step as f64 * 0.01;
        let much = how_much(sound, piece * 4000, pitch);
        if much > best {
            best = much;
            winner = pitch;
        }
    }
    winner
}

/// The hum of all 35 pieces of the long recording.
pub fn all_hums() -> [f64; 35] {
    let sound = std::fs::read("sounds/long.wav").expect("I can't open the sound");
    let mut row = [0.0; 35];
    for piece in 0..35 {
        row[piece] = hum(&sound, piece);
    }
    row
}

/// One piece of a line. The pieces stand between commas, and the first one is piece 0. (From chapter 10.)
pub fn piece(line: &str, which: usize) -> &str {
    line.split(',').nth(which).expect("A piece is missing")
}

/// The true record as a row of numbers, one for each second from 19:00:00 to 21:59:59.
pub fn read_record(text: &str) -> [f64; 10800] {
    let mut row = [0.0; 10800];
    let mut i = 0;
    for line in text.lines() {
        row[i] = piece(line, 1).parse().expect("This piece isn't a number");
        i = i + 1;
    }
    row
}

/// The time that stands in one line of the record.
pub fn time(text: &str, place: usize) -> &str {
    piece(text.lines().nth(place).expect("There is no such line"), 0)
}

/// Lay our row on the record, from `start` on. How far apart are the numbers, on average?
/// `step` says how many numbers of the record belong to one of ours.
pub fn miss(ours: &[f64], record: &[f64], start: usize, step: usize) -> f64 {
    let mut total = 0.0;
    for i in 0..ours.len() {
        let apart = ours[i] - record[start + i * step + step / 2];
        total = total + apart.abs();
    }
    total / ours.len() as f64
}

/// Try every place. Where is the miss the smallest?
pub fn best_place(ours: &[f64], record: &[f64], step: usize) -> usize {
    let mut best = 1000.0;
    let mut place = 0;
    for start in 0..record.len() - ours.len() * step + 1 {
        let now = miss(ours, record, start, step);
        if now < best {
            best = now;
            place = start;
        }
    }
    place
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sound file with a hum of this pitch, 10 seconds long, and some noise that a simple rule makes.
    fn sound(pitch: f64, noise: f64) -> Vec<u8> {
        let mut file = vec![0; 44];
        let mut dice: u64 = 17;
        for i in 0..4000 {
            dice = dice * 48271 % 2147483647;
            let extra = (dice as f64 / 2147483647.0 - 0.5) * 2.0 * noise;
            let value = 3000.0 * (i as f64 * pitch * 360.0 / 400.0 + 25.0).to_radians().sin() + extra;
            file.extend((value as i16).to_le_bytes());
        }
        file
    }

    #[test]
    fn a_hum_that_we_know() {
        for (pitch, noise) in [(50.07, 0.0), (49.9, 0.0), (50.07, 6000.0), (49.93, 6000.0)] {
            assert!((hum(&sound(pitch, noise), 0) - pitch).abs() < 0.011);
        }
        assert!((how_much(&sound(50.07, 0.0), 0, 50.07) - 3000.0).abs() < 5.0);
    }

    #[test]
    fn the_rows_from_the_book() {
        let ours = [50.0, 50.2, 50.3, 50.1, 50.0];
        let record = [50.1, 50.0, 49.9, 50.0, 50.2, 50.3, 50.0, 50.0, 49.9, 49.8, 50.0, 50.1];
        assert_eq!(best_place(&ours, &record, 1), 3);
        assert!((miss(&ours, &record, 3, 1) - 0.02).abs() < 0.0001);
        assert!((miss(&ours, &record, 0, 1) - 0.20).abs() < 0.0001);
    }

    #[test]
    fn the_record_has_every_second_of_three_hours() {
        let text = std::fs::read_to_string("evening.txt").unwrap();
        assert_eq!(text.lines().count(), 10800);
        for i in 0..10800 {
            let second = 19 * 3600 + i;
            if i % 97 == 0 || i == 10799 {
                assert_eq!(time(&text, i), format!("{:02}:{:02}:{:02}", second / 3600, second / 60 % 60, second % 60));
            }
        }
        assert!(read_record(&text).iter().all(|v| *v > 49.7 && *v < 50.3));
    }

    /// Our script started at 20:08:24, and it took out 94 seconds after 176 seconds.
    #[test]
    fn both_parts_find_their_place() {
        let text = std::fs::read_to_string("evening.txt").unwrap();
        let record = read_record(&text);
        let ours = all_hums();
        let first = best_place(&ours[0..17], &record, 10);
        let second = best_place(&ours[18..35], &record, 10);
        assert!(first.abs_diff(3600 + 8 * 60 + 24) <= 3);
        assert!(second.abs_diff(3600 + 8 * 60 + 24 + 180 + 94) <= 3);
        assert!(miss(&ours[0..17], &record, first, 10) < 0.003);
        assert!(miss(&ours, &record, best_place(&ours, &record, 10), 10) > 0.01);
    }

    #[test]
    fn the_sound_is_a_wav_file_with_400_numbers_a_second() {
        let file = std::fs::read("sounds/long.wav").unwrap();
        assert_eq!(&file[36..40], b"data");
        assert_eq!(number_backwards(&file, 24, 4), 400);
        assert_eq!((file.len() - 44) / 2, 350 * 400);
    }
}
