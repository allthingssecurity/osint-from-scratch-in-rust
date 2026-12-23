use what_flew_over::{knots, piece, seconds};

fn main() {
    let ships = std::fs::read_to_string("data/ships.txt").expect("I can't open the list");
    for name in ["A", "B", "C", "D", "E"] {
        let mut last = "";
        let mut before = "";
        let mut after = "";
        let mut longest = 0;
        for line in ships.lines() {
            if piece(line, 0) == name {
                if last != "" {
                    let gap = seconds(piece(line, 1)) - seconds(piece(last, 1));
                    if gap > longest {
                        longest = gap;
                        before = last;
                        after = line;
                    }
                }
                last = line;
            }
        }
        print!("{name}: {:.1} hours, ", longest as f64 / 3600.0);
        println!("{} before, {:.1} between, {} after", piece(before, 4), knots(before, after), piece(after, 4));
    }
}
