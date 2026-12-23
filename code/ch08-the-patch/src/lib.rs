//! Cut a picture into 600 squares, and look for squares that are there twice.


/// Make one big number out of a few bytes that are written backwards. (From chapter 6.)
pub fn number_backwards(file: &[u8], place: usize, how_many: usize) -> usize {
    let mut total = 0;
    for i in 0..how_many {
        total = total * 256 + file[place + how_many - 1 - i] as usize;
    }
    total
}

/// The place in the file where dot (x, y) starts. (From chapter 6.)
pub fn dot(file: &[u8], x: usize, y: usize) -> usize {
    let start = number_backwards(file, 10, 4);
    let width = number_backwards(file, 18, 4);
    let height = number_backwards(file, 22, 4);
    let rows_below = height - 1 - y;
    start + rows_below * width * 3 + x * 3
}

/// How bright dot (x, y) is, from 0 to 255. (From chapter 7.)
pub fn grey(file: &[u8], x: usize, y: usize) -> usize {
    let place = dot(file, x, y);
    let total = file[place] as usize + file[place + 1] as usize + file[place + 2] as usize;
    total / 3
}

/// Are square a and square b the same, dot for dot?
pub fn same(file: &[u8], a: usize, b: usize) -> bool {
    for y in 0..20 {
        for x in 0..20 {
            let one = dot(file, a % 30 * 20 + x, a / 30 * 20 + y);
            let two = dot(file, b % 30 * 20 + x, b / 30 * 20 + y);
            for colour in 0..3 {
                if file[one + colour] != file[two + colour] {
                    return false;
                }
            }
        }
    }
    true
}

/// Is there something to see in this square? Then its brightest and its darkest dot are far apart.
pub fn busy(file: &[u8], square: usize) -> bool {
    let mut brightest = 0;
    let mut darkest = 255;
    for y in 0..20 {
        for x in 0..20 {
            let g = grey(file, square % 30 * 20 + x, square / 30 * 20 + y);
            if g > brightest {
                brightest = g;
            }
            if g < darkest {
                darkest = g;
            }
        }
    }
    brightest - darkest >= 40
}

/// For each step from 0 to 599: how many busy squares are there again, that many squares later?
pub fn count_steps(file: &[u8]) -> [usize; 600] {
    let mut steps = [0; 600];
    for a in 0..600 {
        if busy(file, a) {
            for b in a + 1..600 {
                if same(file, a, b) {
                    steps[b - a] = steps[b - a] + 1;
                }
            }
        }
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(name: &str) -> [usize; 600] {
        count_steps(&std::fs::read(format!("photos/{name}.bmp")).unwrap())
    }

    #[test]
    fn the_patch_is_eleven_squares_away() {
        let old = steps("tree");
        assert_eq!(old.iter().max(), Some(&8));
        assert_eq!(old[1], 8);
        let new = steps("tree-no-lamp");
        assert_eq!(new.iter().max(), Some(&22));
        assert_eq!(new[11], 22);
    }

    #[test]
    fn the_limits() {
        for (name, count) in [("from-elsewhere", 1), ("bigger", 0), ("mirrored", 1), ("off-the-grid", 1), ("saved-as-jpeg", 2)] {
            assert_eq!(steps(name)[11], count, "{name}");
        }
    }

    #[test]
    fn sky_is_plain_and_a_treetop_is_busy() {
        let file = std::fs::read("photos/tree.bmp").unwrap();
        assert!(!busy(&file, 0));
        assert!(busy(&file, 7 * 30 + 1));
    }
}
