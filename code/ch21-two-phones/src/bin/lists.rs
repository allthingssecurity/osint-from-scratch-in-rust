use two_phones::flashes;

fn main() {
    for name in ["message", "second"] {
        let video = std::fs::read(format!("videos/{name}.grey")).expect("I can't open the video");
        let flash = flashes(&video);
        print!("{name}:");
        for n in 0..250 {
            if flash[n] {
                print!(" {n}");
            }
        }
        println!();
    }
}
