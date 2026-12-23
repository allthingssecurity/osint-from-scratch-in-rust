//! Follow a chain of companies, from one number to the next.

/// One piece of a line. The pieces stand between commas, and the first one is piece 0. (From chapter 10.)
pub fn piece(line: &str, which: usize) -> &str {
    line.split(',').nth(which).expect("A piece is missing")
}

/// Look for the line that starts with this number, and give back a copy of it.
pub fn find(companies: &str, number: &str) -> String {
    for line in companies.lines() {
        if piece(line, 0) == number {
            return line.to_string();
        }
    }
    "-,not in our list,-,-,-,-,-,-,-".to_string()
}

/// Print the record with this number, one piece in each row.
pub fn print_card(companies: &str, number: &str) {
    let line = find(companies, number);
    println!("number:       {}", piece(&line, 0));
    println!("name:         {}", piece(&line, 1));
    println!("name before:  {}", piece(&line, 2));
    println!("country:      {}", piece(&line, 3));
    println!("state:        {}", piece(&line, 4));
    println!("last changed: {}", piece(&line, 5));
    println!("parent:       {}", piece(&line, 6));
    println!("reason:       {}", piece(&line, 7));
    println!("next:         {}", piece(&line, 8));
}

/// Print every record that has this name now, or had it before.
pub fn print_names(companies: &str, name: &str) {
    println!("{name}");
    for line in companies.lines() {
        if piece(line, 1) == name {
            println!("  name now:    {} {}", piece(line, 0), piece(line, 4));
        }
        if piece(line, 2) == name {
            println!("  name before: {} {}", piece(line, 0), piece(line, 4));
        }
    }
}

/// Go from a company to its parent, then to the parent's parent, and so on. Give back how many we printed.
pub fn walk(companies: &str, start: &str) -> usize {
    let mut number = start.to_string();
    let mut steps = 0;
    while number != "-" && steps < 10 {
        let line = find(companies, &number);
        println!("{}, {}", piece(&line, 1), piece(&line, 3));
        number = piece(&line, 6).to_string();
        steps = steps + 1;
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(name: &str) -> String {
        std::fs::read_to_string(name).unwrap()
    }

    #[test]
    fn every_line_has_nine_pieces_and_its_own_number() {
        let companies = open("companies.txt");
        for line in companies.lines().skip(1) {
            assert_eq!(line.split(',').count(), 9);
            assert_eq!(piece(line, 0).len(), 20);
            assert_eq!(find(&companies, piece(line, 0)), line);
        }
        assert_eq!(companies.lines().count(), 8);
    }

    /// The last two digits of such a number are a check: with A = 10 to Z = 35, the whole number leaves 1 when divided by 97.
    #[test]
    fn the_numbers_have_no_typing_mistakes() {
        for line in open("companies.txt").lines().skip(1) {
            let mut left = 0;
            for letter in piece(line, 0).chars() {
                let value = letter.to_digit(36).unwrap();
                left = if value < 10 { left * 10 + value } else { left * 100 + value } % 97;
            }
            assert_eq!(left, 1, "{line}");
        }
    }

    #[test]
    fn the_chain_has_three_companies() {
        let companies = open("companies.txt");
        assert_eq!(walk(&companies, "213800WSGIIZCXF1P572"), 3);
        assert_eq!(walk(&companies, "335800MMDKR44H523O36"), 2); // the answer to 26.Y2
        assert_eq!(walk(&companies, "nothing"), 1);
    }

    #[test]
    fn a_circle_ends_too() {
        assert_eq!(walk(&open("circle.txt"), "A1"), 10);
    }

    #[test]
    fn the_closed_record_names_the_one_that_came_after_it() {
        let companies = open("companies.txt");
        assert_eq!(piece(&find(&companies, "335800B6ZFUT9HAFC181"), 8), "335800BO2LHWJJ8TZI32");
    }
}
