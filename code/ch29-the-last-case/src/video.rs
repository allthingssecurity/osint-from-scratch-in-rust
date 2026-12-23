//! Read the notes of a video, and find the sudden jumps in its brightness.

/// Make one big number out of a few bytes, big part first. (From chapter 2.)
pub fn number(file: &[u8], place: usize, how_many: usize) -> usize {
    let mut total = 0;
    for i in 0..how_many {
        total = total * 256 + file[place + i] as usize;
    }
    total
}

/// Go from box to box, beginning at `start`, until we see the right name. 0 means that it isn't there. (From chapter 18.)
pub fn find(file: &[u8], start: usize, name: &str) -> usize {
    let mut place = start;
    while place < file.len() {
        if file[place + 4..].starts_with(name.as_bytes()) {
            return place;
        }
        place = place + number(file, place, 4);
    }
    0
}

/// How many days does this year have? (Good for the years 1904 to 2099.) (From chapter 18.)
pub fn year_length(year: usize) -> usize {
    if year % 4 == 0 {
        366
    } else {
        365
    }
}

/// Which day and time is it, so many seconds after 1 January 1904? The answer is [day, month, year, hour, minute]. (From chapter 18.)
pub fn date(seconds: usize) -> [usize; 5] {
    let mut days = seconds / 86400;
    let mut year = 1904;
    while days >= year_length(year) {
        days = days - year_length(year);
        year = year + 1;
    }
    let february = year_length(year) - 337;
    let months = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let mut month = 0;
    while days >= months[month] {
        days = days - months[month];
        month = month + 1;
    }
    let rest = seconds % 86400;
    [days + 1, month + 1, year, rest / 3600, rest % 3600 / 60]
}

/// Print a date like 24/12/2026 21:40. (From chapter 18.)
pub fn print_date(seconds: usize) {
    let d = date(seconds);
    println!("{:02}/{:02}/{} {:02}:{:02}", d[0], d[1], d[2], d[3], d[4]);
}

/// The average brightness of picture n. A picture has 80 x 45 = 3600 dots, and each dot is one byte. (From chapter 20.)
pub fn brightness(video: &[u8], n: usize) -> f64 {
    let mut total = 0;
    for i in n * 3600..(n + 1) * 3600 {
        total = total + video[i] as usize;
    }
    total as f64 / 3600.0
}

/// Where does the row jump up by more than `limit`, from one number to the next? (From chapter 20.)
pub fn jumps(row: &[f64], limit: f64) -> [bool; 250] {
    let mut found = [false; 250];
    for n in 1..250 {
        if row[n] > row[n - 1] + limit {
            found[n] = true;
        }
    }
    found
}

/// The splashes in a video of 250 pictures. This is `flashes` from chapter 20 with a much smaller limit.
pub fn splashes(video: &[u8]) -> [bool; 250] {
    let mut row = [0.0; 250];
    for n in 0..250 {
        row[n] = brightness(video, n);
    }
    jumps(&row, 1.0)
}
