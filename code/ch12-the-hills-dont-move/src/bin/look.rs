use the_hills_dont_move::{miss, skyline};

fn main() {
    let map = std::fs::read("heights.txt").expect("I can't open the heights");
    for i in 0..13 {
        let direction = 300.0 + 5.0 * i as f64;
        print!("{:.0} ", skyline(&map, 150, 200, direction));
    }
    println!();
    println!("The miss is {:.1}", miss(&map, 150, 200));
}
