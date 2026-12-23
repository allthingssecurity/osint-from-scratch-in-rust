//! Find a dot in a picture that is saved as a BMP file.

/// Make one big number out of a few bytes that are written backwards.
pub fn number_backwards(file: &[u8], place: usize, how_many: usize) -> usize {
    let mut total = 0;
    for i in 0..how_many {
        total = total * 256 + file[place + how_many - 1 - i] as usize;
    }
    total
}

/// The place in the file where dot (x, y) starts. Its three bytes are blue, green and red.
pub fn dot(file: &[u8], x: usize, y: usize) -> usize {
    let start = number_backwards(file, 10, 4);
    let width = number_backwards(file, 18, 4);
    let height = number_backwards(file, 22, 4);
    let rows_below = height - 1 - y;
    start + rows_below * width * 3 + x * 3
}

/// Print the colours of dot (x, y).
pub fn show(file: &[u8], x: usize, y: usize) {
    let place = dot(file, x, y);
    print!("dot ({x}, {y}): ");
    println!("red {}, green {}, blue {}", file[place + 2], file[place + 1], file[place]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_picture() {
        let file = std::fs::read("photos/small.bmp").unwrap();
        assert_eq!(file.len(), 90);
        assert_eq!(dot(&file, 1, 1), 69);
        assert_eq!(dot(&file, 0, 2), 54);
        assert_eq!(dot(&file, 3, 0), 87);
        assert_eq!(file[69..72], [40, 60, 200]);
        assert_eq!(file[87..90], [0, 220, 255]);
    }

    #[test]
    fn evening_corners() {
        let file = std::fs::read("photos/evening.bmp").unwrap();
        assert_eq!(number_backwards(&file, 18, 4), 600);
        let board = dot(&file, 440, 295);
        assert_eq!(file[board..board + 3], [6, 8, 9]);
        for y in 150..400 {
            for x in 0..168 {
                let place = dot(&file, x, y);
                assert_eq!(file[place..place + 3], [0, 0, 0]);
            }
        }
    }
}
