use heard_before::{agree, best_place};

fn main() {
    let new = [20, 24, 28];
    let old = [9, 21, 3, 20, 25, 28, 7];
    for start in 0..5 {
        println!("start at {start}: {} agree", agree(&new, &old, start, 3));
    }
    println!("The best place is {}.", best_place(&new, &old, 3));
}
