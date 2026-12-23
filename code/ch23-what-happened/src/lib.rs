//! Compare headlines by their words, and sort them by time.

/// One piece of a line of the news list: 0 is the time, 1 is the site, 2 is the headline.
pub fn piece(line: &str, which: usize) -> &str {
    line.split('|').nth(which).expect("A piece is missing")
}

/// Headline number n of the list. The first one is number 0.
pub fn headline(news: &str, n: usize) -> &str {
    let line = news.lines().nth(n).expect("There is no such line");
    piece(line, 2)
}

/// Is this word in the headline? Big and small letters count as the same.
pub fn has(headline: &str, word: &str) -> bool {
    for other in headline.split(' ') {
        if other.to_lowercase() == word.to_lowercase() {
            return true;
        }
    }
    false
}

/// How many of 100 words of the longer headline are also in the other one?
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

/// Look at the first `until` headlines. How many of them have at least `limit` percent in common with headline n?
pub fn alike(news: &str, n: usize, until: usize, limit: usize) -> usize {
    let mut count = 0;
    for other in 0..until {
        if percent(headline(news, n), headline(news, other)) >= limit {
            count = count + 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read() -> String {
        std::fs::read_to_string("data/news.txt").unwrap()
    }

    #[test]
    fn words_are_compared_without_big_letters() {
        assert!(has("Tsunami warning issued", "tsunami"));
        assert!(!has("Tsunami warning issued", "warn"));
        assert_eq!(percent("a b c d", "A x C"), 50);
        assert_eq!(percent("the same words", "words same the"), 100);
    }

    /// The first headline of each group, and the sizes of the groups together.
    #[test]
    fn forty_five_pages_are_eighteen_groups() {
        let news = read();
        assert_eq!(news.lines().count(), 45);
        let first: Vec<usize> = (0..45).filter(|n| alike(&news, *n, *n, 75) == 0).collect();
        assert_eq!(first.len(), 18);
        assert_eq!(first.iter().map(|n| alike(&news, *n, 45, 75)).sum::<usize>(), 45);
    }

    /// In both of the big groups, all headlines are the same.
    #[test]
    fn the_big_groups() {
        let news = read();
        let count = |text: &str| news.lines().filter(|l| piece(l, 2) == text).count();
        assert_eq!(count("No tsunami threat to B.C. after 7.4M earthquake southeast of Alaska"), 8);
        assert_eq!(count("7.4 Earthquake Near Alaska Triggers Tsunami Warning"), 8);
    }

    #[test]
    fn the_times_go_up() {
        let news = read();
        for n in 1..45 {
            assert!(piece(news.lines().nth(n).unwrap(), 0) >= piece(news.lines().nth(n - 1).unwrap(), 0));
        }
    }
}
