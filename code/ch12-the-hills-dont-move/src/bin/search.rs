use the_hills_dont_move::miss;

fn main() {
    let map = std::fs::read("heights.txt").expect("I can't open the heights");
    let mut tried = 0;
    for r in 0..28 {
        for c in 0..30 {
            let now = miss(&map, c * 10, r * 10);
            tried = tried + 1;
            if now < 11.0 {
                println!("column {}, row {}: miss {now:.1}", c * 10, r * 10);
            }
        }
    }
    println!("We tried {tried} spots.");
}
