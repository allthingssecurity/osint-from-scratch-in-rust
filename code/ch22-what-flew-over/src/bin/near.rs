use what_flew_over::{metres, number, piece, seconds};

fn main() {
    let planes = std::fs::read_to_string("data/planes.txt").expect("I can't open the list");
    let start = seconds("20:13:38");
    for line in planes.lines() {
        let time = seconds(piece(line, 1));
        if time >= start + 5 && time <= start + 10 {
            let far = metres(13.145, 77.580, number(line, 2), number(line, 3));
            println!("{line}: {:.1} km away", far / 1000.0);
        }
    }
}
