use seen_before_again::{best_place, miss, tiny};

fn main() {
    let old = [
        tiny(true, false, false, false),
        tiny(true, true, false, false),
        tiny(false, true, false, false),
        tiny(false, true, false, true),
        tiny(false, false, false, true),
    ];
    let new = [
        tiny(false, true, false, false),
        tiny(false, true, true, true),
    ];
    for start in 0..4 {
        println!("start at {start}: miss {:.1}", miss(&new, &old, start, 2));
    }
    println!("The best place is {}.", best_place(&new, &old, 2));
}
