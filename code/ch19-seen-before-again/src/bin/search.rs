use seen_before_again::{best_place, keep, miss};

fn main() {
    let new = keep("message");
    for number in 1..5 {
        let old = keep(&format!("box-{number}"));
        let place = best_place(&new, &old, 50);
        println!("box {number}: miss {:.1}, at {:.1} seconds", miss(&new, &old, place, 50), place as f64 / 5.0);
    }
}
