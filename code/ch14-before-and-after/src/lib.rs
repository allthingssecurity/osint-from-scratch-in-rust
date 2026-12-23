//! Compare two satellite pictures of the same place.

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

/// Which of our three words fits this dot? D is dark, G is green, B is bare or dry.
pub fn kind(file: &[u8], x: usize, y: usize) -> char {
    let place = dot(file, x, y);
    let blue = file[place];
    let green = file[place + 1];
    let red = file[place + 2];
    if red < 25 && green < 25 && blue < 25 {
        'D'
    } else if green > red && green > blue {
        'G'
    } else {
        'B'
    }
}

/// How many dots of one kind are inside the lake? The lake's dots are white in the picture `lake`.
pub fn count(file: &[u8], lake: &[u8], letter: char) -> usize {
    let mut found = 0;
    for y in 0..200 {
        for x in 0..408 {
            if lake[dot(lake, x, y)] == 255 && kind(file, x, y) == letter {
                found = found + 1;
            }
        }
    }
    found
}

/// How many of the 64 dots in one square are bare or dry?
pub fn bare(file: &[u8], column: usize, row: usize) -> usize {
    let mut found = 0;
    for y in row * 8..row * 8 + 8 {
        for x in column * 8..column * 8 + 8 {
            if kind(file, x, y) == 'B' {
                found = found + 1;
            }
        }
    }
    found
}

/// How many of the 64 dots in one square belong to the lake?
pub fn lake_dots(lake: &[u8], column: usize, row: usize) -> usize {
    let mut found = 0;
    for y in row * 8..row * 8 + 8 {
        for x in column * 8..column * 8 + 8 {
            if lake[dot(lake, x, y)] == 255 {
                found = found + 1;
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(name: &str) -> Vec<u8> {
        std::fs::read(format!("photos/{name}.bmp")).unwrap()
    }

    #[test]
    fn all_three_pictures_have_the_same_size() {
        for name in ["before", "after", "lake"] {
            let file = open(name);
            assert_eq!(number_backwards(&file, 10, 4), 54);
            assert_eq!(number_backwards(&file, 18, 4), 408);
            assert_eq!(number_backwards(&file, 22, 4), 200);
            assert_eq!(file.len(), 54 + 408 * 200 * 3);
        }
    }

    #[test]
    fn a_kind_for_colours_that_we_know() {
        // Four dots in one row, written as a very small BMP: 54 bytes, then blue, green, red.
        let mut file = vec![0; 54];
        file[10] = 54;
        file[18] = 4;
        file[22] = 1;
        file.extend([4, 8, 7, 28, 47, 24, 143, 166, 176, 25, 25, 25]);
        assert_eq!(kind(&file, 0, 0), 'D');
        assert_eq!(kind(&file, 1, 0), 'G');
        assert_eq!(kind(&file, 2, 0), 'B');
        assert_eq!(kind(&file, 3, 0), 'B'); // 25 is not below 25, and green doesn't win
    }

    #[test]
    fn every_lake_dot_has_one_kind() {
        let lake = open("lake");
        for name in ["before", "after"] {
            let file = open(name);
            let all = count(&file, &lake, 'D') + count(&file, &lake, 'G') + count(&file, &lake, 'B');
            assert_eq!(all, 31531);
        }
    }

    #[test]
    fn a_picture_has_not_changed_against_itself_and_the_town_stays_below_the_limit() {
        let before = open("before");
        let after = open("after");
        for row in 21..25 {
            for column in 40..49 {
                let a = bare(&before, column, row);
                let b = bare(&after, column, row);
                assert!(a < b + 32 && b < a + 32);
            }
        }
    }

    /// The two pictures line up: if we move one of them by a dot, the town fits worse.
    #[test]
    fn the_pictures_line_up() {
        let before = open("before");
        let after = open("after");
        let differ = |right: usize, down: usize| {
            let mut total = 0;
            for y in 169..199 {
                for x in 321..391 {
                    let one = before[dot(&before, x, y) + 1] as i64;
                    let two = after[dot(&after, x + right - 1, y + down - 1) + 1] as i64;
                    total += (one - two).abs();
                }
            }
            total
        };
        for right in 0..3 {
            for down in 0..3 {
                assert!(differ(1, 1) <= differ(right, down));
            }
        }
    }
}
