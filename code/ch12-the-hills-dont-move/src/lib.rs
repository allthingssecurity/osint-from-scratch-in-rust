//! Find the spot from which a line of hills looks as it does in a picture.

/// What we measured in the picture, from left to right: metres up for each kilometre.
pub const PICTURE: [f64; 13] = [69.0, 69.0, 49.0, 56.0, 87.0, 53.0, 30.0, 27.0, 26.0, 23.0, 15.0, 14.0, 14.0];

/// Read one height from the map. Each height takes 5 bytes, and a row has 300 of them.
pub fn height(map: &[u8], column: usize, row: usize) -> f64 {
    let place = row * 1500 + column * 5;
    let mut total = 0;
    for i in 0..4 {
        total = total * 10 + (map[place + i] - 48) as usize;
    }
    total as f64
}

/// Look from one spot in one direction. How steep is the steepest climb, in metres up for each kilometre?
pub fn skyline(map: &[u8], column: usize, row: usize, direction: f64) -> f64 {
    let eye = height(map, column, row) + 2.0;
    let right = direction.to_radians().sin();
    let up = direction.to_radians().cos();
    let mut best = -1000.0;
    for step in 3..151 {
        let far = step as f64;
        let x = column as f64 + far * right;
        let y = row as f64 - far * up;
        if x >= 0.0 && x < 299.0 && y >= 0.0 && y < 274.0 {
            let there = height(map, (x + 0.5) as usize, (y + 0.5) as usize);
            let climb = (there - eye) / far * 10.0;
            if climb > best {
                best = climb;
            }
        }
    }
    best
}

/// By how much does the skyline of a spot miss the picture, on average?
pub fn miss(map: &[u8], column: usize, row: usize) -> f64 {
    let mut total = 0.0;
    for i in 0..13 {
        let direction = 300.0 + 5.0 * i as f64;
        let apart = skyline(map, column, row, direction) - PICTURE[i];
        total = total + apart.abs();
    }
    total / 13.0
}

/// Try every spot within 1 kilometre of a first guess, and print the best one.
pub fn closer(map: &[u8], column: usize, row: usize) {
    let mut best = 1000.0;
    let mut best_column = 0;
    let mut best_row = 0;
    for y in row - 10..row + 11 {
        for x in column - 10..column + 11 {
            let now = miss(map, x, y);
            if now < best {
                best = now;
                best_column = x;
                best_row = y;
            }
        }
    }
    println!("column {best_column}, row {best_row}: miss {best:.1}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> Vec<u8> {
        std::fs::read("heights.txt").unwrap()
    }

    #[test]
    fn the_map_has_the_size_that_we_count_on() {
        let map = map();
        assert_eq!(map.len(), 275 * 1500);
        for row in 0..275 {
            assert_eq!(map[row * 1500 + 1499], b'\n');
            for column in 0..300 {
                let h = height(&map, column, row);
                assert!(h > 700.0 && h < 1480.0);
            }
        }
    }

    /// A flat map at 900 metres, with a few hills that we put there.
    fn flat(hills: &[(usize, usize, usize)]) -> Vec<u8> {
        let mut map = Vec::new();
        for row in 0..275 {
            for column in 0..300 {
                let mut h = 900;
                for hill in hills {
                    if hill.0 == column && hill.1 == row {
                        h = hill.2;
                    }
                }
                map.extend(format!("{h:04} ").bytes());
            }
        }
        map
    }

    #[test]
    fn the_steepest_wins_and_not_the_highest() {
        // 3 km to the north 122 metres up: 40 for each kilometre. 6 km to the north 182 metres up: 30.
        let map = flat(&[(100, 170, 1022), (100, 140, 1082)]);
        assert!((skyline(&map, 100, 200, 0.0) - 40.0).abs() < 0.001);
    }

    #[test]
    fn the_four_directions() {
        // A hill 2 km away on each side, each one with its own height.
        let map = flat(&[(100, 80, 1002), (120, 100, 1102), (100, 120, 1202), (80, 100, 1302)]);
        assert!((skyline(&map, 100, 100, 0.0) - 50.0).abs() < 0.001); // north
        assert!((skyline(&map, 100, 100, 90.0) - 100.0).abs() < 0.001); // east
        assert!((skyline(&map, 100, 100, 180.0) - 150.0).abs() < 0.001); // south
        assert!((skyline(&map, 100, 100, 270.0) - 200.0).abs() < 0.001); // west
    }

    #[test]
    fn the_right_spot_beats_its_neighbours_and_the_other_side_of_the_hills() {
        let map = map();
        let here = miss(&map, 188, 195);
        assert!(here < 1.5);
        for (column, row) in [(178, 195), (198, 195), (188, 185), (188, 205), (80, 70)] {
            assert!(miss(&map, column, row) > here + 5.0);
        }
    }

    /// This one looks at all 82,500 spots and takes some seconds: cargo test -- --ignored
    #[test]
    #[ignore]
    fn nothing_further_away_comes_close() {
        let map = map();
        for row in 0..275_usize {
            for column in 0..300_usize {
                if row.abs_diff(195) > 10 || column.abs_diff(188) > 10 {
                    assert!(miss(&map, column, row) > 5.2);
                }
            }
        }
    }
}
