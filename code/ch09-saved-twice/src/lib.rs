//! Compare a picture with a copy of itself that was saved again.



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

/// Round a number to the nearest step: with step 10, 73 becomes 70.
pub fn nearest(number: usize, step: usize) -> usize {
    (number + step / 2) / step * step
}

/// How far apart are two bytes?
pub fn apart(a: u8, b: u8) -> usize {
    if a > b {
        (a - b) as usize
    } else {
        (b - a) as usize
    }
}

/// Add up how much one square of 20 by 20 dots has changed. (x, y) is its top left dot.
pub fn change(old: &[u8], new: &[u8], x: usize, y: usize) -> usize {
    let mut total = 0;
    for down in 0..20 {
        for along in 0..20 {
            let place = dot(old, x + along, y + down);
            for colour in 0..3 {
                total = total + apart(old[place + colour], new[place + colour]);
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounding_twice() {
        for number in 0..256 {
            for step in 1..40 {
                let once = nearest(number, step);
                assert_eq!(nearest(once, step), once);
            }
        }
        assert_eq!(nearest(73, 10), 70);
        assert_eq!(nearest(70, 15), 75);
    }

    #[test]
    fn the_board_stands_out_only_with_the_same_quality() {
        let old = std::fs::read("photos/board.bmp").unwrap();
        let same = std::fs::read("photos/board-again-75.bmp").unwrap();
        assert!(change(&old, &same, 180, 180) > 100 * change(&old, &same, 280, 100));
        let other = std::fs::read("photos/board-again-90.bmp").unwrap();
        assert!(change(&old, &other, 180, 180) < 10 * change(&old, &other, 280, 100));
    }
}
