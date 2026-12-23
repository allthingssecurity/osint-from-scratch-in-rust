//! How old is a website, where do its links go, and whose words does it use?

/// One of the three numbers of a date like 2026-12-04. Number 0 is the year.
pub fn number(date: &str, which: usize) -> usize {
    date.split('-').nth(which).expect("A piece is missing").parse().expect("This isn't a number")
}

/// How many days does this year have? (From chapter 18.)
pub fn year_length(year: usize) -> usize {
    if year % 4 == 0 {
        366
    } else {
        365
    }
}

/// How many days is this date after 1 January 1998?
pub fn days(date: &str) -> usize {
    let mut total = 0;
    for year in 1998..number(date, 0) {
        total = total + year_length(year);
    }
    let february = year_length(number(date, 0)) - 337;
    let months = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    for month in 1..number(date, 1) {
        total = total + months[month - 1];
    }
    total + number(date, 2) - 1
}

/// Go down a record, and find the day when the name was registered.
pub fn made(record: &str) -> &str {
    for line in record.lines() {
        if line.starts_with("Creation Date: ") {
            return &line[15..];
        }
    }
    "nothing found"
}

/// Print every line of the archive's list that starts with this name.
pub fn print_saved(archive: &str, name: &str) {
    for line in archive.lines() {
        if line.starts_with(name) {
            println!("{line}");
        }
    }
}

/// Print what is between quotes, whenever `word` stands just before the first quote.
pub fn print_after(page: &str, word: &str) {
    let mut wanted = false;
    for part in page.split('"') {
        if wanted {
            println!("  {part}");
        }
        wanted = part.ends_with(word);
    }
}

/// Is this word in the sentence? Big and small letters count as the same. (From chapter 23.)
pub fn has(sentence: &str, word: &str) -> bool {
    for other in sentence.split(' ') {
        if other.to_lowercase() == word.to_lowercase() {
            return true;
        }
    }
    false
}

/// How many of 100 words of the longer sentence are also in the other one? (From chapter 23.)
pub fn percent(a: &str, b: &str) -> usize {
    let mut same = 0;
    for word in a.split(' ') {
        if has(b, word) {
            same = same + 1;
        }
    }
    let mut longer = a.split(' ').count();
    if b.split(' ').count() > longer {
        longer = b.split(' ').count();
    }
    same * 100 / longer
}

/// The best match for one sentence in a whole text, in percent.
pub fn best(sentence: &str, text: &str) -> usize {
    let mut best = 0;
    for other in text.lines() {
        if percent(sentence, other) > best {
            best = percent(sentence, other);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(name: &str) -> String {
        std::fs::read_to_string(format!("data/{name}")).unwrap()
    }

    #[test]
    fn days_that_we_can_count_by_hand() {
        assert_eq!(days("1998-01-01"), 0);
        assert_eq!(days("1999-01-01"), 365);
        assert_eq!(days("2000-03-01"), 365 + 365 + 31 + 29);
        assert_eq!(days("2026-12-26") - days("2026-12-04"), 22);
        // 10,220 are 28 years of 365 days, and 7 of them had a 29 February
        assert_eq!(days("2026-01-01"), 28 * 365 + 7);
    }

    #[test]
    fn the_records_and_the_archive_fit_together() {
        let archive = read("archive.txt");
        for name in ["city-wheel-bikes", "sunny-lane-cycles"] {
            let record = read(&format!("{name}-record.txt"));
            let mut last = days(made(&record));
            for line in archive.lines().filter(|l| l.starts_with(name)) {
                let saved = days(line.split(',').nth(1).unwrap());
                assert!(saved > last && saved < days("2026-12-26"));
                last = saved;
            }
        }
        assert_eq!(made("Domain Name: a.example"), "nothing found");
    }

    #[test]
    fn the_text_files_hold_the_sentences_of_the_pages() {
        for name in ["city-wheel", "sunny-lane-2019"] {
            let page = read(&format!("{name}.html"));
            for line in read(&format!("{name}.txt")).lines() {
                assert!(page.contains(line));
            }
        }
    }

    #[test]
    fn five_of_eight_sentences_are_the_same() {
        let new = read("city-wheel.txt");
        let count = |text: &str| new.lines().filter(|s| best(s, text) >= 75).count();
        assert_eq!(new.lines().count(), 8);
        assert_eq!(count(&read("sunny-lane-2019.txt")), 5);
        assert_eq!(count(&read("pedal-house.txt")), 0);
    }
}
