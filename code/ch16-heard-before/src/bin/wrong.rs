use heard_before::{agree, best_place, keep};

fn main() {
    let rows = [keep("box-1"), keep("box-2"), keep("box-3"), keep("box-4"), keep("box-5"), keep("box-6")];
    for a in 0..6 {
        print!("box {}: ", a + 1);
        for b in 0..6 {
            if a != b {
                let place = best_place(&rows[a], &rows[b], 300);
                print!("{} ", agree(&rows[a], &rows[b], place, 300));
            }
        }
        println!();
    }
}
