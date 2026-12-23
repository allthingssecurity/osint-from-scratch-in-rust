use before_and_after::{dot, kind};

fn main() {
    for name in ["before", "after"] {
        let file = std::fs::read(format!("photos/{name}.bmp")).expect("I can't open the picture");
        println!("{name}");
        for x in [355, 235, 255] {
            let y = 66;
            let place = dot(&file, x, y);
            print!("  dot ({x}, {y}): red {}, green {}, ", file[place + 2], file[place + 1]);
            println!("blue {}: {}", file[place], kind(&file, x, y));
        }
    }
}
