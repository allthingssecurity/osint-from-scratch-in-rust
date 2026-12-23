use a_picture_is_dots::number_backwards;

fn main() {
    let file = std::fs::read("photos/tree.bmp").expect("I can't open the picture");
    println!("The file has {} bytes.", file.len());
    println!("The dots start at place {}.", number_backwards(&file, 10, 4));
    println!("One row has {} dots.", number_backwards(&file, 18, 4));
    println!("There are {} rows.", number_backwards(&file, 22, 4));
}
