//! Line up two videos of one show, and find the spot of the show on a map.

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

/// The average brightness of picture n. A picture has 80 x 45 = 3600 dots, and each dot is one byte. (From chapter 20.)
pub fn brightness(video: &[u8], n: usize) -> f64 {
    let mut total = 0;
    for i in n * 3600..(n + 1) * 3600 {
        total = total + video[i] as usize;
    }
    total as f64 / 3600.0
}

/// How loud is piece n of the sound? The number that is furthest from 0. A piece has 320 numbers. (From chapter 20.)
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

/// Where does the row jump up by more than `limit`, from one number to the next? (From chapter 20.)
pub fn jumps(row: &[f64], limit: f64) -> [bool; 250] {
    let mut found = [false; 250];
    for n in 1..250 {
        if row[n] > row[n - 1] + limit {
            found[n] = true;
        }
    }
    found
}

/// The flashes of a video of 250 pictures. (From chapter 20.)
pub fn flashes(video: &[u8]) -> [bool; 250] {
    let mut row = [0.0; 250];
    for n in 0..250 {
        row[n] = brightness(video, n);
    }
    jumps(&row, 20.0)
}

/// The bangs in 250 pieces of a sound. (From chapter 20.)
pub fn bangs(sound: &[u8]) -> [bool; 250] {
    let mut row = [0.0; 250];
    for n in 0..250 {
        row[n] = loudness(sound, n);
    }
    jumps(&row, 5000.0)
}

/// How often does the second row say yes, `later` beats after the first one? (From chapter 20.)
pub fn pairs(first: &[bool], second: &[bool], later: usize) -> usize {
    let mut count = 0;
    for n in 0..250 - later {
        if first[n] && second[n + later] {
            count = count + 1;
        }
    }
    count
}

/// How far apart are two spots on our map, in metres? (The rule from chapter 10.)
pub fn apart(right_a: f64, up_a: f64, right_b: f64, up_b: f64) -> f64 {
    let across = right_a - right_b;
    let up = up_a - up_b;
    (across * across + up * up).sqrt()
}

/// Is this spot as far from a camera as we measured, give or take 40 metres?
pub fn fits(right: f64, up: f64, camera_right: f64, camera_up: f64, metres: f64) -> bool {
    let miss = apart(right, up, camera_right, camera_up) - metres;
    miss.abs() < 40.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(name: &str) -> Vec<u8> {
        std::fs::read(format!("videos/{name}")).unwrap()
    }

    /// The beats where a row says yes.
    fn places(row: &[bool]) -> Vec<usize> {
        (0..row.len()).filter(|n| row[*n]).collect()
    }

    #[test]
    fn flashes_and_bangs_of_both_videos() {
        assert_eq!(places(&flashes(&read("message.grey"))), [33, 103, 155, 248]);
        assert_eq!(places(&flashes(&read("second.grey"))), [58, 110, 203]);
        assert_eq!(places(&bangs(&read("message.wav"))), [26, 94, 164, 216]);
        assert_eq!(places(&bangs(&read("second.wav"))), [9, 79, 131, 224]);
    }

    /// The script starts the second video 1.8 seconds later. Its camera is 550 metres closer.
    #[test]
    fn light_and_sound_give_different_answers() {
        let light = (flashes(&read("second.grey")), flashes(&read("message.grey")));
        let sound = (bangs(&read("second.wav")), bangs(&read("message.wav")));
        for later in 0..125 {
            assert_eq!(pairs(&light.0, &light.1, later) == 3, later == 45);
            assert_eq!(pairs(&sound.0, &sound.1, later) == 3, later == 85);
        }
        assert!((40.0_f64 / 25.0 * 343.0 - 550.0).abs() < 14.0);
    }

    /// The second camera is 300 metres away: 21 beats, and the true gap is a little longer.
    #[test]
    fn the_second_camera_is_closer() {
        let (flash, bang) = (flashes(&read("second.grey")), bangs(&read("second.wav")));
        for gap in 0..125 {
            assert_eq!(pairs(&flash, &bang, gap) == 3, gap == 21);
        }
        assert!(21.0 / 25.0 * 343.0 < 300.0 && 23.0 / 25.0 * 343.0 > 300.0);
    }

    #[test]
    fn the_spot_of_the_show_fits_and_so_does_its_twin() {
        assert_eq!(apart(100.0, 300.0, 850.0, 700.0), 850.0);
        assert_eq!(apart(850.0, 400.0, 850.0, 700.0), 300.0);
        for (right, up) in [(850.0, 700.0), (928.0, 111.0)] {
            assert!(fits(right, up, 100.0, 300.0, 850.0) && fits(right, up, 850.0, 400.0, 300.0));
        }
        assert!(!fits(500.0, 700.0, 100.0, 300.0, 850.0));
    }
}
