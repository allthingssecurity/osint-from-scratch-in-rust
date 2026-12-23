//! Ask a table of days: did it rain, was it hot, and what don't we know?

/// One piece of a line. The pieces stand between commas, and the first one is piece 0. (From chapter 10.)
pub fn piece(line: &str, which: usize) -> &str {
    line.split(',').nth(which).expect("A piece is missing")
}

/// The same, but as a number with a decimal point. (From chapter 10.)
pub fn number(line: &str, which: usize) -> f64 {
    piece(line, which).parse().expect("This piece isn't a number")
}

/// The wrong way: a missing value counts as no rain. We keep it to show what happens.
pub fn rain_or_zero(line: &str) -> f64 {
    if piece(line, 1) == "-" {
        return 0.0;
    }
    number(line, 1)
}

/// Was the day dry? 'Y' is yes, 'N' is no, and '?' means that nobody wrote it down.
pub fn dry(line: &str) -> char {
    if piece(line, 1) == "-" {
        return '?';
    }
    if number(line, 1) == 0.0 {
        return 'Y';
    }
    'N'
}

/// Was the day hot, with at least 30 degrees?
pub fn hot(line: &str) -> char {
    if piece(line, 2) == "-" {
        return '?';
    }
    if number(line, 2) >= 30.0 {
        return 'Y';
    }
    'N'
}

/// Put two answers together. One no is enough for a no. After that, one "?" is enough for a "?".
pub fn both(a: char, b: char) -> char {
    for answer in [a, b] {
        if answer == 'N' {
            return 'N';
        }
    }
    for answer in [a, b] {
        if answer == '?' {
            return '?';
        }
    }
    'Y'
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> String {
        std::fs::read_to_string("august-2024.txt").unwrap()
    }

    #[test]
    fn the_table_has_31_days_in_order() {
        let table = table();
        assert_eq!(table.lines().count(), 31);
        for (i, line) in table.lines().enumerate() {
            assert_eq!(number(line, 0), i as f64 + 1.0);
            assert_eq!(line.split(',').count(), 3);
            for which in 1..3 {
                assert!(piece(line, which) == "-" || number(line, which) >= 0.0);
            }
        }
    }

    #[test]
    fn letters_for_lines_that_we_know() {
        assert_eq!((dry("1,0.0,31.0"), hot("1,0.0,31.0")), ('Y', 'Y'));
        assert_eq!((dry("1,0.1,29.9"), hot("1,0.1,29.9")), ('N', 'N'));
        assert_eq!((dry("1,-,30.0"), hot("1,-,30.0")), ('?', 'Y'));
        assert_eq!((dry("1,0.0,-"), hot("1,0.0,-")), ('Y', '?'));
    }

    #[test]
    fn one_no_is_enough() {
        assert_eq!(both('Y', 'Y'), 'Y');
        assert_eq!(both('Y', 'N'), 'N');
        assert_eq!(both('N', '?'), 'N');
        assert_eq!(both('?', 'N'), 'N');
        assert_eq!(both('?', 'Y'), '?');
        assert_eq!(both('Y', '?'), '?');
        assert_eq!(both('?', '?'), '?');
    }

    #[test]
    fn missing_days_look_dry_if_we_do_it_wrong() {
        let table = table();
        let wrong = table.lines().filter(|line| rain_or_zero(line) == 0.0).count();
        let right = table.lines().filter(|line| dry(line) == 'Y').count();
        let missing = table.lines().filter(|line| dry(line) == '?').count();
        assert_eq!((wrong, right, missing), (21, 5, 16));
    }

    #[test]
    fn only_the_14th_fits_both() {
        for line in table().lines() {
            assert_eq!(both(dry(line), hot(line)) == 'Y', piece(line, 0) == "14");
        }
    }
}
