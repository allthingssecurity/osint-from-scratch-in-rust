//! Read the list of labels inside a photo.

/// The place where the notes start in our photos.
pub const START: usize = 30;

/// Make one big number out of a few bytes.
pub fn number(file: &[u8], place: usize, how_many: usize) -> usize {
    let mut total = 0;
    for i in 0..how_many {
        total = total * 256 + file[place + i] as usize;
    }
    total
}

/// Go down a list and look for a label. Give back what its last part says, or 0.
pub fn find(file: &[u8], list: usize, label: usize) -> usize {
    let lines = number(file, list, 2);
    for i in 0..lines {
        let line = list + 2 + i * 12;
        if number(file, line, 2) == label {
            return number(file, line + 8, 4);
        }
    }
    0
}

/// Print the 19 letters of a date.
pub fn print_date(file: &[u8], place: usize) {
    for i in 0..19 {
        print!("{}", file[place + i] as char);
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_and_four_bytes() {
        assert_eq!(number(&[1, 16], 0, 2), 272);
        assert_eq!(number(&[0, 0, 0, 104], 0, 4), 104);
        assert_eq!(number(&[144, 3], 0, 2), 36867);
    }

    #[test]
    fn a_missing_label_gives_zero() {
        let file = std::fs::read("photos/tree.jpg").unwrap();
        assert_eq!(find(&file, START + 8, 306), 0);
        assert_eq!(find(&file, START + 8, 34665), 86);
    }
}
