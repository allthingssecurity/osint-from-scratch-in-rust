use saved_twice::change;

fn measure(old_name: &str, new_name: &str) {
    let old = std::fs::read(format!("photos/{old_name}.bmp")).expect("I can't open the picture");
    let new = std::fs::read(format!("photos/{new_name}.bmp")).expect("I can't open the picture");
    print!("{new_name}: board {}", change(&old, &new, 180, 180));
    print!(", lamp {}", change(&old, &new, 280, 100));
    print!(", tree {}", change(&old, &new, 440, 220));
    println!(", sky {}", change(&old, &new, 400, 40));
}

fn main() {
    measure("board", "board-again-60");
    measure("board", "board-again-75");
    measure("board", "board-again-85");
    measure("board", "board-again-90");
    measure("board", "board-again-95");
    println!();
    measure("twin", "twin-again-75");
    measure("twin", "twin-again-90");
    println!();
    measure("sent", "sent-again-75");
}
