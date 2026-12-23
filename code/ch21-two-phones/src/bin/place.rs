use two_phones::fits;

fn main() {
    for row in 0..20 {
        for column in 0..28 {
            let right = column as f64 * 50.0 + 25.0;
            let up = 975.0 - row as f64 * 50.0;
            let one = fits(right, up, 100.0, 300.0, 850.0);
            let two = fits(right, up, 850.0, 400.0, 300.0);
            if one && two {
                print!("# ");
            } else if one {
                print!("1 ");
            } else if two {
                print!("2 ");
            } else {
                print!(". ");
            }
        }
        println!();
    }
}
