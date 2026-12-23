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

/// How bright dot (x, y) is, from 0 to 255. (From chapter 7.)
pub fn grey(file: &[u8], x: usize, y: usize) -> usize {
    let place = dot(file, x, y);
    let total = file[place] as usize + file[place + 1] as usize + file[place + 2] as usize;
    total / 3
}

/// The average grey of one square, when the picture is cut into 8 columns and 8 rows. (From chapter 7.)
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

/// The whole picture as 64 grey numbers. (From chapter 7.)
pub fn shrink(file: &[u8]) -> [usize; 64] {
    let mut small = [0; 64];
    for row in 0..8 {
        for column in 0..8 {
            small[row * 8 + column] = square(file, column, row);
        }
    }
    small
}

/// Is each of the 64 squares brighter than the average of them all? (From chapter 7.)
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
