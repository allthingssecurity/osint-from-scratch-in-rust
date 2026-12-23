//! Find out where a photo was taken.

/// Make one big number out of a few bytes.
pub fn number(notes: &[u8], place: usize, how_many: usize) -> usize {
    let mut total = 0;
    for i in 0..how_many {
        total = total * 256 + notes[place + i] as usize;
    }
    total
}

/// Go down a list and look for a label. Give back what its last part says, or 0.
pub fn find(notes: &[u8], list: usize, label: usize) -> usize {
    let lines = number(notes, list, 2);
    for i in 0..lines {
        let line = list + 2 + i * 12;
        if number(notes, line, 2) == label {
            return number(notes, line + 8, 4);
        }
    }
    0
}

/// Go down a list and look for a label. Give back the letter that is kept in the line itself.
pub fn find_letter(notes: &[u8], list: usize, label: usize) -> char {
    let lines = number(notes, list, 2);
    for i in 0..lines {
        let line = list + 2 + i * 12;
        if number(notes, line, 2) == label {
            return number(notes, line + 8, 1) as u8 as char;
        }
    }
    '?'
}

/// A fraction is two numbers of four bytes: the top and the bottom.
pub fn fraction(notes: &[u8], place: usize) -> f64 {
    let top = number(notes, place, 4) as f64;
    let bottom = number(notes, place + 4, 4) as f64;
    top / bottom
}

/// Three fractions, for degrees, minutes and seconds, make one number.
pub fn degrees(notes: &[u8], place: usize) -> f64 {
    let whole = fraction(notes, place);
    let minutes = fraction(notes, place + 8);
    let seconds = fraction(notes, place + 16);
    whole + minutes / 60.0 + seconds / 3600.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spot_in_the_drawing() {
        let file = std::fs::read("photos/tree.jpg").unwrap();
        let notes = &file[30..];
        let list = find(notes, 8, 34853);
        assert_eq!(list, 124);
        assert_eq!(fraction(notes, find(notes, list, 2) + 16), 34.68);
        assert!((degrees(notes, find(notes, list, 2)) - 12.9763).abs() < 0.00001);
        assert!((degrees(notes, find(notes, list, 4)) - 77.5929).abs() < 0.00001);
        assert_eq!(find_letter(notes, list, 1), 'N');
        assert_eq!(find_letter(notes, list, 3), 'E');
    }
}
