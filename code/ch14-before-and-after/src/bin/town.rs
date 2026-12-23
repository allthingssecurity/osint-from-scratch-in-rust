use before_and_after::bare;

fn main() {
    let before = std::fs::read("photos/before.bmp").expect("I can't open the picture");
    let after = std::fs::read("photos/after.bmp").expect("I can't open the picture");
    let mut biggest = 0;
    for row in 21..25 {
        for column in 40..49 {
            let a = bare(&before, column, row);
            let b = bare(&after, column, row);
            let mut change = 0;
            if a > b {
                change = a - b;
            }
            if b > a {
                change = b - a;
            }
            print!("{change} ");
            if change > biggest {
                biggest = change;
            }
        }
        println!();
    }
    println!("The biggest change is {biggest} of 64.");
}
