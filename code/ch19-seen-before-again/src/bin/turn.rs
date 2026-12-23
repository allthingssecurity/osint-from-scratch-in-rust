use seen_before_again::{best_place, keep, miss};

fn main() {
    let video = std::fs::read("videos/mirrored.grey").expect("I can't open the video");
    let mut turned = [0; 180000];
    for n in 0..50 {
        for y in 0..45 {
            for x in 0..80 {
                turned[n * 3600 + y * 80 + x] = video[n * 3600 + y * 80 + 79 - x];
            }
        }
    }
    std::fs::write("videos/turned.grey", turned).expect("I can't save the video");
    let old = keep("box-3");
    let new = keep("turned");
    let place = best_place(&new, &old, 50);
    println!("turned: miss {:.1}, at {:.1} seconds", miss(&new, &old, place, 50), place as f64 / 5.0);
}
