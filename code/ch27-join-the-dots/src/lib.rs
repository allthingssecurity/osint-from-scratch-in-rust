//! Put many small answers together: windows that overlap, a line of time, and a count of the sources.
//! Days are written 20240814 and times 1605, so that the later one is always the bigger number. Compare them, but never subtract them.

/// One piece of a line. The pieces stand between commas, and the first one is piece 0. (From chapter 10.)
pub fn piece(line: &str, which: usize) -> &str {
    line.split(',').nth(which).expect("A piece is missing")
}

/// The same piece, but as a whole number.
pub fn whole(line: &str, which: usize) -> usize {
    piece(line, which).parse().expect("This piece isn't a whole number")
}

/// Each line is one window: name,from,to. Which one starts last?
pub fn latest_start(windows: &str) -> usize {
    let mut latest = 0;
    for line in windows.lines() {
        if whole(line, 1) > latest {
            latest = whole(line, 1);
        }
    }
    latest
}

/// Each line is one window: name,from,to. Which one ends first?
pub fn earliest_end(windows: &str) -> usize {
    let mut earliest = NEVER;
    for line in windows.lines() {
        if whole(line, 2) < earliest {
            earliest = whole(line, 2);
        }
    }
    earliest
}

/// Later than anything in our files.
pub const NEVER: usize = 999999999999;

/// Print the time that is in all the windows, if there is one.
pub fn show_overlap(windows: &str) {
    let from = latest_start(windows);
    let to = earliest_end(windows);
    if from <= to {
        println!("all fit from {from} to {to}");
    } else {
        println!("they can't all be right: {from} comes after {to}");
    }
}

/// The start of the next event after `last`. Each line is one event: from,to,what,who says so.
pub fn next_start(events: &str, last: usize) -> usize {
    let mut best = NEVER;
    for line in events.lines() {
        if whole(line, 0) > last && whole(line, 0) < best {
            best = whole(line, 0);
        }
    }
    best
}

/// Turn 202408141605 into 2024-08-14 16:05.
pub fn nice(when: &str) -> String {
    format!("{}-{}-{} {}:{}", &when[0..4], &when[4..6], &when[6..8], &when[8..10], &when[10..12])
}

/// How many clues say something about this question? Each line is one clue: source,question,what it says.
pub fn count_clues(clues: &str, question: &str) -> usize {
    let mut count = 0;
    for line in clues.lines() {
        if piece(line, 1) == question {
            count = count + 1;
        }
    }
    count
}

/// How many different sources say something about this question?
pub fn count_sources(clues: &str, question: &str) -> usize {
    let mut seen = "".to_string();
    let mut count = 0;
    for line in clues.lines() {
        let source = piece(line, 0);
        if piece(line, 1) == question && seen.contains(source) == false {
            count = count + 1;
            seen = format!("{seen}{source},");
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(name: &str) -> String {
        std::fs::read_to_string(name).unwrap()
    }

    #[test]
    fn the_tin_was_emptied_between_half_past_three_and_five() {
        let tin = open("tin.txt");
        assert_eq!((latest_start(&tin), earliest_end(&tin)), (1530, 1700));
    }

    #[test]
    fn without_the_message_only_one_day_is_left() {
        let days = open("days.txt");
        assert_eq!((latest_start(&days), earliest_end(&days)), (20240814, 20240814));
    }

    #[test]
    fn the_message_is_the_only_one_that_stands_in_the_way() {
        let all = open("with-message.txt");
        assert!(latest_start(&all) > earliest_end(&all));
        for line in all.lines() {
            let others = all.replace(&format!("{line}\n"), "");
            assert_eq!(others.lines().count(), 3);
            assert_eq!(latest_start(&others) <= earliest_end(&others), piece(line, 0) == "the message");
        }
    }

    /// The answer to 27.Y1.
    #[test]
    fn the_time_of_the_day() {
        let clocks = "the notes,1605,1605\nthe shadow,1550,1610\n";
        assert_eq!((latest_start(clocks), earliest_end(clocks)), (1605, 1605));
        let message = format!("{clocks}the message,0,810\n");
        assert_eq!((latest_start(&message), earliest_end(&message)), (1605, 810));
    }

    #[test]
    fn every_event_comes_once_and_in_order() {
        let events = open("events.txt");
        let mut when = next_start(&events, 0);
        let mut found = 0;
        while when != NEVER {
            found += events.lines().filter(|line| whole(line, 0) == when).count();
            let next = next_start(&events, when);
            assert!(next > when);
            when = next;
        }
        assert_eq!(found, events.lines().count());
        assert_eq!(nice("202408141605"), "2024-08-14 16:05");
    }

    #[test]
    fn clues_and_sources() {
        let clues = open("clues.txt");
        assert_eq!((count_clues(&clues, "day"), count_sources(&clues, "day")), (4, 3));
        assert_eq!((count_clues(&clues, "time"), count_sources(&clues, "time")), (2, 2));
        assert_eq!((count_clues(&clues, "place"), count_sources(&clues, "place")), (2, 2));
    }

    /// The answer to 27.Y2: without the notes, each question still has a source.
    #[test]
    fn cover_the_notes() {
        let mut left = String::new();
        for line in open("clues.txt").lines().filter(|line| piece(line, 0) != "the notes") {
            left = format!("{left}{line}\n");
        }
        assert_eq!((count_clues(&left, "day"), count_sources(&left, "day")), (3, 2));
        assert_eq!((count_clues(&left, "time"), count_sources(&left, "time")), (1, 1));
        assert_eq!((count_clues(&left, "place"), count_sources(&left, "place")), (1, 1));
    }
}
