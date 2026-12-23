use the_patch::{busy, dot, same};

fn main() {
    let file = std::fs::read("photos/tree-no-lamp.bmp").expect("I can't open the picture");
    let mut picture = std::fs::read("photos/tree-no-lamp.bmp").expect("I can't open the picture");
    for a in 0..600 - 11 {
        if busy(&file, a) && same(&file, a, a + 11) {
            for square in [a, a + 11] {
                for y in 0..20 {
                    for x in 0..20 {
                        let place = dot(&file, square % 30 * 20 + x, square / 30 * 20 + y);
                        picture[place + 2] = 255;
                    }
                }
            }
        }
    }
    std::fs::write("photos/marked.bmp", picture).expect("I can't save the picture");
    println!("Done. The new picture is marked.bmp.");
}
