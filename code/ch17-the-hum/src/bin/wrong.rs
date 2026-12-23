use the_hum::{all_hums, best_place, miss, read_record, time};

fn main() {
    let text = std::fs::read_to_string("evening.txt").expect("I can't open the record");
    let record = read_record(&text);
    let ours = all_hums();
    for part in [&ours[0..17], &ours[18..35]] {
        let right = best_place(part, &record, 10);
        let mut best = 1000.0;
        let mut place = 0;
        for start in 0..record.len() - part.len() * 10 + 1 {
            let now = miss(part, &record, start, 10);
            let away = start as f64 - right as f64;
            // Only places that are more than a minute away from the right one.
            if away.abs() > 60.0 && now < best {
                best = now;
                place = start;
            }
        }
        println!("best wrong place {}, miss {best:.4}", time(&text, place));
    }
}
