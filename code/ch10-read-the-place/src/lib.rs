//! Ask a list of places which lake has a railway, a water tower and a metro station close by.

/// One piece of a line. The pieces stand between commas, and the first one is piece 0.
pub fn piece(line: &str, which: usize) -> &str {
    line.split(',').nth(which).expect("A piece is missing")
}

/// The same, but as a number with a decimal point.
pub fn number(line: &str, which: usize) -> f64 {
    piece(line, which).parse().expect("This piece isn't a number")
}

/// How far apart are two spots, in metres? This is good enough for one town near 13 degrees north.
pub fn metres(north_a: f64, east_a: f64, north_b: f64, east_b: f64) -> f64 {
    let up = (north_a - north_b) * 111000.0;
    let across = (east_a - east_b) * 108000.0;
    (up * up + across * across).sqrt()
}

/// How far is it from a spot to the nearest place of one kind?
pub fn nearest(places: &str, kind: &str, north: f64, east: f64) -> f64 {
    let mut best = 1000000.0;
    for line in places.lines() {
        if piece(line, 0) == kind {
            let far = metres(north, east, number(line, 1), number(line, 2));
            if far < best {
                best = far;
            }
        }
    }
    best
}

/// Ask every lake three questions, and print what is left. The three limits are in metres.
pub fn ask(places: &str, rail: f64, tower: f64, station: f64) {
    let mut one = 0;
    let mut two = 0;
    let mut three = 0;
    for line in places.lines() {
        if piece(line, 0) == "lake" {
            let north = number(line, 1);
            let east = number(line, 2);
            if nearest(places, "rail", north, east) < rail {
                one = one + 1;
                if nearest(places, "tower", north, east) < tower {
                    two = two + 1;
                    if nearest(places, "station", north, east) < station {
                        three = three + 1;
                        println!("  {}", piece(line, 3));
                    }
                }
            }
        }
    }
    println!("Railway: {one} left. Tower too: {two} left. Station too: {three} left.");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places() -> String {
        std::fs::read_to_string("places.txt").unwrap()
    }

    #[test]
    fn pieces_of_a_line() {
        let line = "lake,12.9971,77.6662,Benniganahalli Lake";
        assert_eq!(piece(line, 0), "lake");
        assert_eq!(piece(line, 3), "Benniganahalli Lake");
        assert_eq!(number(line, 1), 12.9971);
    }

    #[test]
    fn three_hundred_and_four_hundred_make_five_hundred() {
        let far = metres(0.0, 0.0, 300.0 / 111000.0, 400.0 / 108000.0);
        assert!((far - 500.0).abs() < 0.001);
        let back = metres(300.0 / 111000.0, 400.0 / 108000.0, 0.0, 0.0);
        assert!((back - 500.0).abs() < 0.001);
    }

    #[test]
    fn nearest_takes_the_smallest() {
        let small = "tower,13.0000,77.6000,far\ntower,12.9010,77.6000,close\nrail,12.9000,77.6000,here";
        assert!((nearest(small, "tower", 12.9, 77.6) - 111.0).abs() < 0.5);
        assert!(nearest(small, "rail", 12.9, 77.6) < 0.5);
        assert_eq!(nearest(small, "station", 12.9, 77.6), 1000000.0);
    }

    /// How many lakes get through all three questions?
    fn left(rail: f64, tower: f64, station: f64) -> usize {
        let places = places();
        let mut count = 0;
        for line in places.lines() {
            if piece(line, 0) == "lake" {
                let (north, east) = (number(line, 1), number(line, 2));
                if nearest(&places, "rail", north, east) < rail
                    && nearest(&places, "tower", north, east) < tower
                    && nearest(&places, "station", north, east) < station
                {
                    count = count + 1;
                }
            }
        }
        count
    }

    #[test]
    fn what_the_chapter_says_about_the_limits() {
        assert_eq!(left(900.0, 900.0, 900.0), 0);
        assert_eq!(left(1000.0, 1000.0, 1000.0), 1);
        assert_eq!(left(1010.0, 1010.0, 1010.0), 2);
        assert_eq!(left(1100.0, 1100.0, 1100.0), 2);
        for station in [300.0, 500.0, 1000.0, 1300.0] {
            for rail in [200.0, 500.0, 1000.0] {
                assert_eq!(left(rail, 1500.0, station), 1);
            }
        }
    }

    /// Two patches of water without a name lie close to the lake, and they pass too.
    #[test]
    fn the_water_without_a_name_passes_too() {
        let places = places();
        for (north, east) in [(12.9992, 77.6654), (12.9983, 77.6597)] {
            assert!(nearest(&places, "rail", north, east) < 500.0);
            assert!(nearest(&places, "tower", north, east) < 1500.0);
            assert!(nearest(&places, "station", north, east) < 1000.0);
        }
    }

    #[test]
    fn every_line_can_be_read() {
        for line in places().lines() {
            if piece(line, 0) != "credit" {
                assert!(number(line, 1) > 12.8 && number(line, 1) < 13.1);
                assert!(number(line, 2) > 77.5 && number(line, 2) < 77.8);
                assert!(piece(line, 3).len() > 0);
            }
        }
    }
}
