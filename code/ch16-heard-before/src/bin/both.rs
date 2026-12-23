use heard_before::{best_place, dot, keep};

fn main() {
    let new = keep("message");
    let old = keep("box-5");
    let start = best_place(&new, &old, 300);
    let mut picture = std::fs::read("pictures/paper-long.bmp").expect("I can't open the paper");
    // The upper half: the old recording. Each mark is 2 dots wide and 3 dots high.
    for piece in 0..500 {
        for y in 128 - old[piece] * 2..131 - old[piece] * 2 {
            for x in piece * 2..piece * 2 + 2 {
                let place = dot(&picture, x, y);
                picture[place] = 0;
                picture[place + 1] = 0;
                picture[place + 2] = 0;
            }
        }
    }
    // The lower half: the message, moved to its best place.
    for piece in 0..300 {
        for y in 256 - new[piece] * 2..259 - new[piece] * 2 {
            for x in (start + piece) * 2..(start + piece) * 2 + 2 {
                let place = dot(&picture, x, y);
                picture[place] = 0;
                picture[place + 1] = 0;
                picture[place + 2] = 0;
            }
        }
    }
    // Where the two agree, both are red.
    for piece in 0..300 {
        let a = new[piece];
        let b = old[start + piece];
        if a <= b + 1 && b <= a + 1 {
            for x in (start + piece) * 2..(start + piece) * 2 + 2 {
                for y in 128 - b * 2..131 - b * 2 {
                    let place = dot(&picture, x, y);
                    picture[place + 2] = 255;
                }
                for y in 256 - a * 2..259 - a * 2 {
                    let place = dot(&picture, x, y);
                    picture[place + 2] = 255;
                }
            }
        }
    }
    std::fs::write("pictures/both.bmp", picture).expect("I can't save the picture");
    println!("Done. The new picture is both.bmp.");
}
