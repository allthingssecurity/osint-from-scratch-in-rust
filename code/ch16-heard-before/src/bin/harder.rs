use heard_before::{agree, best_place, keep};

fn main() {
    let old = keep("box-5");
    for name in ["message", "noisy", "very-noisy", "faster"] {
        let new = keep(name);
        let place = best_place(&new, &old, 300);
        println!("{name}: {} of 300", agree(&new, &old, place, 300));
    }
}
