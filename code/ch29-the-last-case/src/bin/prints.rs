use last_case::log::print_fingerprint;

fn main() {
    for name in ["photo.jpg", "photo-2.jpg", "video.mp4", "sound.wav"] {
        let file = std::fs::read(format!("evidence/{name}")).expect("I can't open the file");
        println!("31 December 2026 | {name} | {} bytes", file.len());
        print_fingerprint(&file);
    }
}
