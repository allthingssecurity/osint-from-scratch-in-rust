use last_case::picture::{answers, count_different};

fn main() {
    let photo = std::fs::read("evidence/photo.bmp").expect("I can't open the photo");
    let ours = answers(&photo);
    for name in ["evidence/photo-2", "box/box-1", "box/box-2", "box/box-3", "box/box-4", "box/box-5", "box/box-6"] {
        let other = std::fs::read(format!("{name}.bmp")).expect("I can't open the picture");
        println!("{name}: {} of 64 differ", count_different(&ours, &answers(&other)));
    }
}
