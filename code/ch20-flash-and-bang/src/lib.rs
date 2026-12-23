//! Find the flashes and the bangs of a video, and pair them up.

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

/// The average brightness of picture n. A picture has 80 x 45 = 3600 dots, and each dot is one byte.
pub fn brightness(video: &[u8], n: usize) -> f64 {
    let mut total = 0;
    for i in n * 3600..(n + 1) * 3600 {
        total = total + video[i] as usize;
    }
    total as f64 / 3600.0
}

/// How loud is piece n of the sound? The number that is furthest from 0. A piece has 320 numbers.
pub fn loudness(sound: &[u8], n: usize) -> f64 {
    let mut biggest = 0.0;
    for i in n * 320..(n + 1) * 320 {
        let far = number(sound, i).abs();
        if far > biggest {
            biggest = far;
        }
    }
    biggest
}

/// Where does the row jump up by more than `limit`, from one number to the next?
pub fn jumps(row: &[f64], limit: f64) -> [bool; 250] {
    let mut found = [false; 250];
    for n in 1..250 {
        if row[n] > row[n - 1] + limit {
            found[n] = true;
        }
    }
    found
}

/// The flashes of a video of 250 pictures.
pub fn flashes(video: &[u8]) -> [bool; 250] {
    let mut row = [0.0; 250];
    for n in 0..250 {
        row[n] = brightness(video, n);
    }
    jumps(&row, 20.0)
}

/// The bangs in 250 pieces of a sound.
pub fn bangs(sound: &[u8]) -> [bool; 250] {
    let mut row = [0.0; 250];
    for n in 0..250 {
        row[n] = loudness(sound, n);
    }
    jumps(&row, 5000.0)
}

/// How many flashes have a bang `gap` beats later?
pub fn pairs(flash: &[bool], bang: &[bool], gap: usize) -> usize {
    let mut count = 0;
    for n in 0..250 - gap {
        if flash[n] && bang[n + gap] {
            count = count + 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message() -> (Vec<u8>, Vec<u8>) {
        (std::fs::read("videos/message.grey").unwrap(), std::fs::read("videos/message.wav").unwrap())
    }

    /// The beats where a row says yes.
    fn places(row: &[bool]) -> Vec<usize> {
        (0..row.len()).filter(|n| row[*n]).collect()
    }

    #[test]
    fn the_files_have_ten_seconds() {
        let (video, sound) = message();
        assert_eq!(video.len(), 250 * 80 * 45);
        assert_eq!(&sound[36..40], b"data");
        assert_eq!(number_backwards(&sound, 24, 4), 8000);
        assert_eq!(sound.len(), 44 + 80000 * 2);
    }

    #[test]
    fn the_jump_from_the_book() {
        let mut row = [21.0; 250];
        for (n, value) in [21.0, 20.0, 22.0, 64.0, 63.0, 24.0].iter().enumerate() {
            row[n] = *value;
        }
        assert_eq!(places(&jumps(&row, 20.0)), [3]);
    }

    #[test]
    fn flashes_and_bangs_of_the_message() {
        let (video, sound) = message();
        assert_eq!(places(&flashes(&video)), [33, 103, 155, 248]);
        assert_eq!(places(&bangs(&sound)), [26, 94, 164, 216]);
    }

    /// The show was calculated for 850 metres.
    #[test]
    fn only_one_gap_fits_three_bursts() {
        let (video, sound) = message();
        let (flash, bang) = (flashes(&video), bangs(&sound));
        for gap in 0..125 {
            assert_eq!(pairs(&flash, &bang, gap) == 3, gap == 61);
            assert!(pairs(&flash, &bang, gap) == 3 || pairs(&flash, &bang, gap) < 2);
        }
        assert!(61.0 / 25.0 * 343.0 < 850.0 && 63.0 / 25.0 * 343.0 > 850.0);
    }

    /// Other limits find the same jumps, so nothing hangs on our choice.
    #[test]
    fn the_limits_may_move() {
        let (video, sound) = message();
        let mut bright = [0.0; 250];
        let mut loud = [0.0; 250];
        for n in 0..250 {
            bright[n] = brightness(&video, n);
            loud[n] = loudness(&sound, n);
        }
        for limit in [5.0, 10.0, 30.0, 40.0] {
            assert_eq!(places(&jumps(&bright, limit)), [33, 103, 155, 248]);
        }
        for limit in [2000.0, 3000.0, 8000.0, 9000.0] {
            assert_eq!(places(&jumps(&loud, limit)), [26, 94, 164, 216]);
        }
    }
}
