use before_and_after::{bare, dot, lake_dots};

fn main() {
    let before = std::fs::read("photos/before.bmp").expect("I can't open the picture");
    let after = std::fs::read("photos/after.bmp").expect("I can't open the picture");
    let lake = std::fs::read("photos/lake.bmp").expect("I can't open the picture");
    let mut picture = std::fs::read("photos/after.bmp").expect("I can't open the picture");
    let mut squares = 0;
    let mut less = 0;
    let mut more = 0;
    let mut outside = 0;
    let mut outside_less = 0;
    let mut outside_more = 0;
    for row in 0..25 {
        for column in 0..51 {
            let a = bare(&before, column, row);
            let b = bare(&after, column, row);
            if lake_dots(&lake, column, row) == 64 {
                squares = squares + 1;
                if a >= b + 32 {
                    less = less + 1;
                    for y in row * 8..row * 8 + 8 {
                        for x in column * 8..column * 8 + 8 {
                            picture[dot(&after, x, y) + 2] = 255;
                        }
                    }
                }
                if b >= a + 32 {
                    more = more + 1;
                }
            }
            if lake_dots(&lake, column, row) == 0 {
                outside = outside + 1;
                if a >= b + 32 {
                    outside_less = outside_less + 1;
                }
                if b >= a + 32 {
                    outside_more = outside_more + 1;
                }
            }
        }
    }
    println!("In the lake: {squares} squares, {less} less bare, {more} more bare");
    println!("Outside: {outside} squares, {outside_less} less bare, {outside_more} more bare");
    std::fs::write("photos/marked.bmp", picture).expect("I can't save the picture");
    println!("Done. The new picture is marked.bmp.");
}
