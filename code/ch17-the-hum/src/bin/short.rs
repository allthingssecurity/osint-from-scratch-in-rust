use the_hum::{all_hums, best_place, miss, read_record, time};

fn main() {
    let text = std::fs::read_to_string("evening.txt").expect("I can't open the record");
    let record = read_record(&text);
    let ours = all_hums();
    for how_many in [17, 12, 6] {
        let part = &ours[18..18 + how_many];
        let place = best_place(part, &record, 10);
        println!("{how_many} numbers: best place {}, miss {:.4}", time(&text, place), miss(part, &record, place, 10));
    }
}
