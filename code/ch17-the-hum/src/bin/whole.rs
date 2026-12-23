use the_hum::{all_hums, best_place, miss, read_record, time};

fn main() {
    let text = std::fs::read_to_string("evening.txt").expect("I can't open the record");
    let record = read_record(&text);
    let ours = all_hums();
    let place = best_place(&ours, &record, 10);
    println!("best place {}, miss {:.4}", time(&text, place), miss(&ours, &record, place, 10));
}
