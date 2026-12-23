use the_hum::{best_place, miss};

fn main() {
    let ours = [50.0, 50.2, 50.3, 50.1, 50.0];
    let record = [50.1, 50.0, 49.9, 50.0, 50.2, 50.3, 50.0, 50.0, 49.9, 49.8, 50.0, 50.1];
    for start in 0..8 {
        println!("start at {start}: miss {:.2}", miss(&ours, &record, start, 1));
    }
    println!("The best place is {}.", best_place(&ours, &record, 1));
}
