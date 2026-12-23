use heard_before::{agree, best_place, keep};

fn main() {
    let new = keep("message");
    for number in [3, 5] {
        let old = keep(&format!("box-{number}"));
        let place = best_place(&new[25..], &old, 25);
        let count = agree(&new[25..], &old, place, 25);
        println!("box {number}: {count} of 25, at {:.1} seconds", place as f64 / 25.0);
    }
}
