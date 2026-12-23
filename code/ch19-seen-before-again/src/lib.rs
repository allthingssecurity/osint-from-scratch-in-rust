//! Find a piece of an old video again. All videos are plain grey pictures: 80 x 45 dots, one byte a dot, 5 pictures a second.

/// How bright is dot (x, y) of picture n?
pub fn grey(video: &[u8], n: usize, x: usize, y: usize) -> usize {
    video[n * 3600 + y * 80 + x] as usize
}

/// The average grey of one square, when picture n is cut into 8 columns and 8 rows. (From chapter 7.)
pub fn square(video: &[u8], n: usize, column: usize, row: usize) -> usize {
    let mut total = 0;
    let mut dots = 0;
    for y in row * 45 / 8..(row + 1) * 45 / 8 {
        for x in column * 80 / 8..(column + 1) * 80 / 8 {
            total = total + grey(video, n, x, y);
            dots = dots + 1;
        }
    }
    total / dots
}

/// Is each of the 64 squares brighter than the average of them all? (From chapter 7.)
pub fn answers(video: &[u8], n: usize) -> [bool; 64] {
    let mut small = [0; 64];
    let mut total = 0;
    for i in 0..64 {
        small[i] = square(video, n, i % 8, i / 8);
        total = total + small[i];
    }
    let average = total / 64;
    let mut yes = [false; 64];
    for i in 0..64 {
        yes[i] = small[i] > average;
    }
    yes
}

/// Count the answers that are not the same. (From chapter 7.)
pub fn count_different(a: &[bool; 64], b: &[bool; 64]) -> usize {
    let mut count = 0;
    for i in 0..64 {
        if a[i] != b[i] {
            count = count + 1;
        }
    }
    count
}

/// The 64 answers of every picture. If a video is shorter than 18 seconds, the rest stays "no".
pub fn keep(name: &str) -> [[bool; 64]; 90] {
    let video = std::fs::read(format!("videos/{name}.grey")).expect("I can't open the video");
    let pictures = video.len() / 3600;
    let mut all = [[false; 64]; 90];
    for n in 0..pictures {
        all[n] = answers(&video, n);
    }
    all
}

/// Put the first picture of `new` under picture `start` of `old`. How many answers differ in one pair, on average?
pub fn miss(new: &[[bool; 64]], old: &[[bool; 64]], start: usize, how_many: usize) -> f64 {
    let mut total = 0;
    for i in 0..how_many {
        total = total + count_different(&new[i], &old[start + i]);
    }
    total as f64 / how_many as f64
}

/// Try every place. Which one has the smallest miss?
pub fn best_place(new: &[[bool; 64]], old: &[[bool; 64]], how_many: usize) -> usize {
    let mut best = 65.0;
    let mut place = 0;
    for start in 0..old.len() - how_many + 1 {
        let now = miss(new, old, start, how_many);
        if now < best {
            best = now;
            place = start;
        }
    }
    place
}

/// Four answers, for the tiny pictures in the book. The other 60 stay "no" in all of them, so they never differ.
pub fn tiny(a: bool, b: bool, c: bool, d: bool) -> [bool; 64] {
    let mut all = [false; 64];
    all[0] = a;
    all[1] = b;
    all[2] = c;
    all[3] = d;
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_videos_have_whole_pictures() {
        for (name, pictures) in [("message", 50), ("paler", 50), ("strip", 50), ("mirrored", 50), ("still", 50), ("box-1", 90), ("box-2", 90), ("box-3", 90), ("box-4", 90)] {
            assert_eq!(std::fs::read(format!("videos/{name}.grey")).unwrap().len(), pictures * 3600);
        }
    }

    /// A picture that is bright only in its upper half, second in a video.
    #[test]
    fn a_picture_that_we_know() {
        let mut video = vec![0; 7200];
        for y in 0..22 {
            for x in 0..80 {
                video[3600 + y * 80 + x] = 200;
            }
        }
        let yes = answers(&video, 1);
        for i in 0..64 {
            assert_eq!(yes[i], i < 32);
        }
        assert_eq!(answers(&video, 0), [false; 64]);
    }

    #[test]
    fn only_box_3_passes_the_limit() {
        let new = keep("message");
        for number in 1..5 {
            let old = keep(&format!("box-{number}"));
            let place = best_place(&new, &old, 50);
            assert_eq!(miss(&new, &old, place, 50) < 3.0, number == 3);
            if number == 3 {
                assert_eq!(place, 15);
            }
        }
    }

    #[test]
    fn wrong_videos_stay_above_5() {
        for a in 1..5 {
            for b in 1..5 {
                if a != b {
                    let new = keep(&format!("box-{a}"));
                    let old = keep(&format!("box-{b}"));
                    assert!(miss(&new, &old, best_place(&new, &old, 50), 50) > 5.0);
                }
            }
        }
    }

    /// The answer to 19.Y2: black tape over the same strip of both videos, and the match is back.
    #[test]
    fn tape_over_the_strip() {
        let tape = |name: &str| {
            let mut video = std::fs::read(format!("videos/{name}.grey")).unwrap();
            for i in 0..video.len() {
                if i % 3600 / 80 >= 37 {
                    video[i] = 0;
                }
            }
            let mut all = vec![];
            for n in 0..video.len() / 3600 {
                all.push(answers(&video, n));
            }
            all
        };
        let (new, old) = (tape("strip"), tape("box-3"));
        assert_eq!(best_place(&new, &old, 50), 15);
        assert!(miss(&new, &old, 15, 50) < 0.1);
    }
}
