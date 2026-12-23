use saved_twice::{apart, number_backwards};

fn save_change(old_name: &str, new_name: &str, out: &str) {
    let mut old = std::fs::read(old_name).expect("I can't open the picture");
    let new = std::fs::read(new_name).expect("I can't open the picture");
    let start = number_backwards(&old, 10, 4);
    for i in start..old.len() {
        let bright = apart(old[i], new[i]) * 20;
        if bright > 255 {
            old[i] = 255;
        } else {
            old[i] = bright as u8;
        }
    }
    std::fs::write(out, old).expect("I can't save the picture");
    println!("Done: {out}");
}

fn main() {
    save_change("photos/board.bmp", "photos/board-again-75.bmp", "photos/change-75.bmp");
    save_change("photos/board.bmp", "photos/board-again-90.bmp", "photos/change-90.bmp");
    save_change("photos/twin.bmp", "photos/twin-again-90.bmp", "photos/change-twin.bmp");
    save_change("photos/sent.bmp", "photos/sent-again-75.bmp", "photos/change-sent.bmp");
}
