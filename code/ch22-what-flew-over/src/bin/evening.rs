use what_flew_over::{metres, number, piece};

fn main() {
    let planes = std::fs::read_to_string("data/planes.txt").expect("I can't open the list");
    let mut last = "";
    for line in planes.lines() {
        let flight = piece(line, 0);
        if flight != last {
            last = flight;
            let mut best = 1000000.0;
            let mut when = "";
            for other in planes.lines() {
                let far = metres(13.145, 77.580, number(other, 2), number(other, 3));
                if piece(other, 0) == flight && far < best {
                    best = far;
                    when = piece(other, 1);
                }
            }
            println!("{flight}: {:.1} km at {when}", best / 1000.0);
        }
    }
}
