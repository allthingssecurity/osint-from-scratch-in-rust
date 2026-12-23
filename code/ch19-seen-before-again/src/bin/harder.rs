use seen_before_again::{best_place, keep, miss};

fn main() {
    let old = keep("box-3");
    for name in ["message", "paler", "strip", "mirrored"] {
        let new = keep(name);
        let place = best_place(&new, &old, 50);
        println!("{name}: miss {:.1}, at {:.1} seconds", miss(&new, &old, place, 50), place as f64 / 5.0);
    }
}
