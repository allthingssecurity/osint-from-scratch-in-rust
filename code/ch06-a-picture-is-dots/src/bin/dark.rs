use a_picture_is_dots::show;

fn main() {
    let file = std::fs::read("photos/evening.bmp").expect("I can't open the picture");
    println!("Right corner:");
    show(&file, 500, 370);
    show(&file, 440, 295);
    println!("Left corner:");
    show(&file, 60, 300);
    show(&file, 120, 370);
}
