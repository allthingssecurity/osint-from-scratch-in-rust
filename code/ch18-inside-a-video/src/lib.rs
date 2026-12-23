//! Open the boxes of an MP4 file and read its notes.

/// Make one big number out of a few bytes, big part first. (From chapter 2.)
pub fn number(file: &[u8], place: usize, how_many: usize) -> usize {
    let mut total = 0;
    for i in 0..how_many {
        total = total * 256 + file[place + i] as usize;
    }
    total
}

/// Print the name and the size of every box between `start` and `end`.
pub fn print_boxes(file: &[u8], start: usize, end: usize) {
    let mut place = start;
    while place < end {
        let size = number(file, place, 4);
        print!("place {place}: ");
        for i in 4..8 {
            print!("{}", file[place + i] as char);
        }
        println!(", {size} bytes");
        place = place + size;
    }
}

/// Go from box to box, beginning at `start`, until we see the right name. 0 means that it isn't there.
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

/// How many days does this year have? (Good for the years 1904 to 2099.)
pub fn year_length(year: usize) -> usize {
    if year % 4 == 0 {
        366
    } else {
        365
    }
}

/// Which day and time is it, so many seconds after 1 January 1904? The answer is [day, month, year, hour, minute].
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

/// Print a date like 24/12/2026 21:40.
pub fn print_date(seconds: usize) {
    let d = date(seconds);
    println!("{:02}/{:02}/{} {:02}:{:02}", d[0], d[1], d[2], d[3], d[4]);
}

/// The place in the file where dot (x, y) of a BMP picture starts. (From chapter 6.)
pub fn dot(file: &[u8], x: usize, y: usize) -> usize {
    let start = number_backwards(file, 10, 4);
    let width = number_backwards(file, 18, 4);
    let height = number_backwards(file, 22, 4);
    let rows_below = height - 1 - y;
    start + rows_below * width * 3 + x * 3
}

/// Make one big number out of a few bytes that are written backwards. (From chapter 6.)
pub fn number_backwards(file: &[u8], place: usize, how_many: usize) -> usize {
    let mut total = 0;
    for i in 0..how_many {
        total = total * 256 + file[place + how_many - 1 - i] as usize;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    const MADE: usize = 3880973400;

    fn open(name: &str) -> Vec<u8> {
        std::fs::read(format!("videos/{name}.mp4")).unwrap()
    }

    #[test]
    fn dates_that_we_know() {
        assert_eq!(date(0), [1, 1, 1904, 0, 0]);
        assert_eq!(date(59 * 86400), [29, 2, 1904, 0, 0]);
        assert_eq!(date(366 * 86400), [1, 1, 1905, 0, 0]);
        assert_eq!(date(2082844800), [1, 1, 1970, 0, 0]); // the first day that many computers know
        assert_eq!(date(44561 * 86400), [1, 1, 2026, 0, 0]);
        assert_eq!(date(MADE), [24, 12, 2026, 16, 10]);
        assert_eq!(date(MADE + 19800), [24, 12, 2026, 21, 40]);
    }

    /// Walk through the years day by day, with a second way to count, and compare.
    #[test]
    fn every_day_until_2099() {
        let (mut day, mut month, mut year) = (1, 1, 1904);
        for n in 0..71589 {
            assert_eq!(date(n * 86400)[..3], [day, month, year]);
            let last = match month {
                2 => if year % 4 == 0 { 29 } else { 28 },
                4 | 6 | 9 | 11 => 30,
                _ => 31,
            };
            day += 1;
            if day > last {
                day = 1;
                month += 1;
            }
            if month > 12 {
                month = 1;
                year += 1;
            }
        }
        assert_eq!(year, 2100);
    }

    #[test]
    fn the_notes_of_all_three_copies() {
        for (name, made) in [("message", MADE), ("message-saved", MADE + 12 * 60), ("message-sent", 0)] {
            let file = open(name);
            let notes = find(&file, find(&file, 0, "moov") + 8, "mvhd");
            assert_eq!(file[notes + 8], 0); // the simple form, with 4 bytes for a date
            assert_eq!(number(&file, notes + 12, 4), made);
            assert_eq!(number(&file, notes + 24, 4), 10 * number(&file, notes + 20, 4));
        }
    }

    #[test]
    fn the_boxes_fill_the_file() {
        let file = open("message");
        let mut place = 0;
        let mut boxes = 0;
        while place < file.len() {
            place += number(&file, place, 4);
            boxes += 1;
        }
        assert_eq!((place, boxes), (file.len(), 4));
        assert_eq!(find(&file, 0, "none"), 0);
    }

    #[test]
    fn there_are_250_pictures() {
        let file = open("message");
        let mut place = find(&file, 0, "moov");
        for name in ["trak", "mdia", "minf", "stbl", "stsz"] {
            place = find(&file, place + 8, name);
        }
        assert_eq!(number(&file, place + 16, 4), 250);
        assert_eq!(std::fs::read("videos/message.grey").unwrap().len(), 250 * 80 * 45);
    }
}
