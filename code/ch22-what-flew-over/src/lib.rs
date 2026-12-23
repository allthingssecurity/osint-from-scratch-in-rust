//! Read two lists, one of planes and one of ships, and ask who was where at which time.

/// One piece of a line. The commas are the borders. (From chapter 10.)
pub fn piece(line: &str, which: usize) -> &str {
    line.split(',').nth(which).expect("A piece is missing")
}

/// One piece of a line, as a number. (From chapter 10.)
pub fn number(line: &str, which: usize) -> f64 {
    piece(line, which).parse().expect("This piece isn't a number")
}

/// How far apart are two spots near Bangalore, the bird's way? (From chapter 10.)
pub fn metres(north_a: f64, east_a: f64, north_b: f64, east_b: f64) -> f64 {
    let up = (north_a - north_b) * 111000.0;
    let across = (east_a - east_b) * 108000.0;
    (up * up + across * across).sqrt()
}

/// The two digits that begin at this place in a time like 20:13:38.
pub fn two(clock: &str, place: usize) -> usize {
    clock[place..place + 2].parse().expect("This isn't a time")
}

/// How many seconds after midnight is this time?
pub fn seconds(clock: &str) -> usize {
    two(clock, 0) * 3600 + two(clock, 3) * 60 + two(clock, 6)
}

/// How fast did a ship go from the spot in one line to the spot in another line? In knots.
pub fn knots(before: &str, after: &str) -> f64 {
    let up = (number(before, 2) - number(after, 2)) * 111.0;
    let across = (number(before, 3) - number(after, 3)) * 99.0;
    let km = (up * up + across * across).sqrt();
    let hours = (seconds(piece(after, 1)) - seconds(piece(before, 1))) as f64 / 3600.0;
    km / hours / 1.852
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(name: &str) -> String {
        std::fs::read_to_string(format!("data/{name}.txt")).unwrap()
    }

    #[test]
    fn a_time_becomes_seconds() {
        assert_eq!(seconds("00:00:00"), 0);
        assert_eq!(seconds("20:13:38"), 72818);
        assert_eq!(seconds("23:59:59"), 86399);
    }

    /// Only one flight is within 10 km of the lake while the light can be seen.
    #[test]
    fn one_plane_fits_the_video() {
        let planes = read("planes");
        for line in planes.lines() {
            let after = seconds(piece(line, 1)) as i64 - seconds("20:13:38") as i64;
            let far = metres(13.145, 77.580, number(line, 2), number(line, 3));
            if (0..=10).contains(&after) && far < 10000.0 {
                assert_eq!(piece(line, 0), "AXB1JC");
            }
        }
        assert!(planes.contains("AXB1JC,20:13:45,13.1906,77.5813,4725"));
    }

    /// Nautical miles: one minute of a degree to the north is 1.85 km, so 0.1 degree in an hour is 6 knots.
    #[test]
    fn a_ship_that_goes_north() {
        assert!((knots("A,01:00:00,26.0,-79.9,6", "A,02:00:00,26.1,-79.9,6") - 6.0).abs() < 0.01);
    }

    /// In the silent hours, each ship went about as fast as before and after.
    #[test]
    fn the_five_ships_sailed_on() {
        let ships = read("ships");
        for name in ["A", "B", "C", "D", "E"] {
            let lines: Vec<&str> = ships.lines().filter(|l| piece(l, 0) == name).collect();
            let gap = |i: &usize| seconds(piece(lines[i + 1], 1)) - seconds(piece(lines[*i], 1));
            let i = (0..lines.len() - 1).max_by_key(gap).unwrap();
            let speed = knots(lines[i], lines[i + 1]);
            assert!((speed - number(lines[i], 4)).abs() < 2.0 && (speed - number(lines[i + 1], 4)).abs() < 2.0);
        }
    }

    #[test]
    fn no_line_comes_from_the_strip() {
        for line in read("ships").lines() {
            let north = number(line, 2);
            assert!(north < 26.7 || north >= 27.1);
        }
    }
}
