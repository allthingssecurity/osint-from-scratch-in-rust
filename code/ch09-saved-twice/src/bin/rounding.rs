use saved_twice::nearest;

fn main() {
    for number in [73, 78, 41, 95] {
        let once = nearest(number, 10);
        println!("{number} -> {once} -> {}, or with 15: {}", nearest(once, 10), nearest(once, 15));
    }
}
