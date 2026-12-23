use the_hills_dont_move::closer;

fn main() {
    let map = std::fs::read("heights.txt").expect("I can't open the heights");
    for (column, row) in [(200, 30), (80, 70), (180, 180), (190, 200), (100, 220)] {
        closer(&map, column, row);
    }
}
