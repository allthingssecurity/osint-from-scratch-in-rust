use heard_before::{dot, keep};

fn main() {
    let row = keep("message");
    for i in 25..47 {
        print!("{} ", row[i]);
    }
    println!();
    let mut picture = std::fs::read("pictures/paper.bmp").expect("I can't open the paper");
    for piece in 0..300 {
        for y in 256 - row[piece] * 4..260 - row[piece] * 4 {
            for x in piece * 3..piece * 3 + 3 {
                let place = dot(&picture, x, y);
                picture[place] = 0;
                picture[place + 1] = 0;
                picture[place + 2] = 0;
            }
        }
    }
    std::fs::write("pictures/kept.bmp", picture).expect("I can't save the picture");
    println!("Done. The new picture is kept.bmp.");
}
