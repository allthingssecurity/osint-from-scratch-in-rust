use heard_before::{agree, best_place, keep};

fn main() {
    let new = keep("message");
    for number in 1..7 {
        let old = keep(&format!("box-{number}"));
        let place = best_place(&new, &old, 300);
        let count = agree(&new, &old, place, 300);
        println!("box {number}: {count} of 300, at {:.1} seconds", place as f64 / 25.0);
    }
}
