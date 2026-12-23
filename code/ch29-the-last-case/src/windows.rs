//! Which time is in all the windows? Times are written 1432, so that the later one is always the bigger number.

/// One piece of a line. The pieces stand between commas, and the first one is piece 0. (From chapter 10.)
pub fn piece(line: &str, which: usize) -> &str {
    line.split(',').nth(which).expect("A piece is missing")
}

/// The same piece, but as a whole number. (From chapter 27.)
pub fn whole(line: &str, which: usize) -> usize {
    piece(line, which).parse().expect("This piece isn't a whole number")
}

/// Each line is one window: name,from,to. Which one starts last? (From chapter 27.)
pub fn latest_start(windows: &str) -> usize {
    let mut latest = 0;
    for line in windows.lines() {
        if whole(line, 1) > latest {
            latest = whole(line, 1);
        }
    }
    latest
}

/// Each line is one window: name,from,to. Which one ends first? (From chapter 27.)
pub fn earliest_end(windows: &str) -> usize {
    let mut earliest = NEVER;
    for line in windows.lines() {
        if whole(line, 2) < earliest {
            earliest = whole(line, 2);
        }
    }
    earliest
}

/// Later than anything in our files. (From chapter 27.)
pub const NEVER: usize = 999999999999;

/// Print the time that is in all the windows, if there is one. (From chapter 27.)
pub fn show_overlap(windows: &str) {
    let from = latest_start(windows);
    let to = earliest_end(windows);
    if from <= to {
        println!("all fit from {from} to {to}");
    } else {
        println!("they can't all be right: {from} comes after {to}");
    }
}
