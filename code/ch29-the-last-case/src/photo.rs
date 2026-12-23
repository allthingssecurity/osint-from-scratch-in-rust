//! Read the notes of a photo.

/// Make one big number out of a few bytes. Photos that start with II write them backwards. (From chapter 4.)
pub fn number(notes: &[u8], place: usize, how_many: usize) -> usize {
    if place + how_many > notes.len() {
        return 0;
    }
    let mut total = 0;
    for i in 0..how_many {
        if notes[0] == 73 {
            total = total * 256 + notes[place + how_many - 1 - i] as usize;
        } else {
            total = total * 256 + notes[place + i] as usize;
        }
    }
    total
}

/// Go down a list and look for a label. Give back what its last part says, or 0. (From chapter 4.)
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

/// Go down a list and look for a label. Give back the letter that is kept in the line itself. (From chapter 4.)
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

/// A fraction is two numbers of four bytes: the top and the bottom. (From chapter 4.)
pub fn fraction(notes: &[u8], place: usize) -> f64 {
    let top = number(notes, place, 4) as f64;
    let bottom = number(notes, place + 4, 4) as f64;
    top / bottom
}

/// Three fractions, for degrees, minutes and seconds, make one number. (From chapter 4.)
pub fn degrees(notes: &[u8], place: usize) -> f64 {
    let whole = fraction(notes, place);
    let minutes = fraction(notes, place + 8);
    let seconds = fraction(notes, place + 16);
    whole + minutes / 60.0 + seconds / 3600.0
}

/// Search for the word Exif and two empty bytes. Give back the place after them, or 0. (From chapter 4.)
pub fn find_notes(file: &[u8]) -> usize {
    for i in 0..file.len() {
        if file[i..].starts_with(&[69, 120, 105, 102, 0, 0]) {
            return i + 6;
        }
    }
    0
}

/// Say in one sentence where the photo was taken, or why we can't tell. (From chapter 4.)
pub fn print_spot(file: &[u8]) {
    let start = find_notes(file);
    if start == 0 {
        println!("there are no notes in this file.");
        return;
    }
    let notes = &file[start..];
    let list = find(notes, 8, 34853);
    if list == 0 {
        println!("there are notes, but they don't say where.");
        return;
    }
    let up = degrees(notes, find(notes, list, 2));
    let across = degrees(notes, find(notes, list, 4));
    if up <= 90.0 && across <= 180.0 {
        println!("{up:.4} {}, {across:.4} {}", find_letter(notes, list, 1), find_letter(notes, list, 3));
    } else {
        println!("the numbers for the spot are broken.");
    }
}

/// Print the 19 letters of a date. (From chapter 2.)
pub fn print_date(file: &[u8], place: usize) {
    for i in 0..19 {
        print!("{}", file[place + i] as char);
    }
    println!();
}
