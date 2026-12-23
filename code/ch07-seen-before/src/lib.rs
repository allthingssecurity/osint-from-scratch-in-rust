//! Turn a picture into 64 yes/no answers, and count how many differ.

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

/// How bright dot (x, y) is, from 0 to 255.
pub fn grey(file: &[u8], x: usize, y: usize) -> usize {
    let place = dot(file, x, y);
    let total = file[place] as usize + file[place + 1] as usize + file[place + 2] as usize;
    total / 3
}

/// The average grey of one square, when the picture is cut into 8 columns and 8 rows.
pub fn square(file: &[u8], column: usize, row: usize) -> usize {
    let width = number_backwards(file, 18, 4);
    let height = number_backwards(file, 22, 4);
    let mut total = 0;
    let mut dots = 0;
    for y in row * height / 8..(row + 1) * height / 8 {
        for x in column * width / 8..(column + 1) * width / 8 {
            total = total + grey(file, x, y);
            dots = dots + 1;
        }
    }
    total / dots
}

/// The whole picture as 64 grey numbers.
pub fn shrink(file: &[u8]) -> [usize; 64] {
    let mut small = [0; 64];
    for row in 0..8 {
        for column in 0..8 {
            small[row * 8 + column] = square(file, column, row);
        }
    }
    small
}

/// Is each of the 64 squares brighter than the average of them all?
pub fn answers(file: &[u8]) -> [bool; 64] {
    let small = shrink(file);
    let mut total = 0;
    for i in 0..64 {
        total = total + small[i];
    }
    let average = total / 64;
    let mut yes = [false; 64];
    for i in 0..64 {
        yes[i] = small[i] > average;
    }
    yes
}

/// Count the answers that are not the same.
pub fn count_different(a: &[bool; 64], b: &[bool; 64]) -> usize {
    let mut count = 0;
    for i in 0..64 {
        if a[i] != b[i] {
            count = count + 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(name: &str) -> [bool; 64] {
        answers(&std::fs::read(format!("photos/{name}.bmp")).unwrap())
    }

    #[test]
    fn changed_copies() {
        let tree = picture("tree");
        for (name, count) in [("smaller", 0), ("brighter", 0), ("poor", 0), ("cut-a-little", 1), ("cut-a-lot", 7), ("mirror", 4), ("tree-no-lamp", 4)] {
            assert_eq!(count_different(&tree, &picture(name)), count, "{name}");
        }
        assert_eq!(count_different(&picture("box-10"), &picture("kite-mirror")), 19);
    }

    #[test]
    fn the_covered_piece_is_an_exact_copy() {
        let old = std::fs::read("photos/tree.bmp").unwrap();
        let new = std::fs::read("photos/tree-no-lamp.bmp").unwrap();
        for y in 0..400 {
            for x in 0..600 {
                let here = dot(&new, x, y);
                let covered = x >= 220 && x < 380 && y >= 80 && y < 260;
                let from = if covered { dot(&old, x - 220, y) } else { here };
                assert_eq!(new[here..here + 3], old[from..from + 3]);
            }
        }
    }
}
