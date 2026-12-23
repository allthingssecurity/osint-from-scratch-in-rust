use seen_before_again::{best_place, keep, miss};

fn main() {
    for a in 1..5 {
        let new = keep(&format!("box-{a}"));
        print!("box {a}: ");
        for b in 1..5 {
            if a != b {
                let old = keep(&format!("box-{b}"));
                let place = best_place(&new, &old, 50);
                print!("{:.1} ", miss(&new, &old, place, 50));
            }
        }
        println!();
    }
}
