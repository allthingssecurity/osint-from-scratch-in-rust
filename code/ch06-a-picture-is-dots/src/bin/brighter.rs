use a_picture_is_dots::number_backwards;

fn main() {
    let mut file = std::fs::read("photos/evening.bmp").expect("I can't open the picture");
    let start = number_backwards(&file, 10, 4);
    for i in start..file.len() {
        let bright = file[i] as usize * 20;
        if bright > 255 {
            file[i] = 255;
        } else {
            file[i] = bright as u8;
        }
    }
    std::fs::write("photos/evening-bright.bmp", file).expect("I can't save the picture");
    println!("Done. The new picture is evening-bright.bmp.");
}
