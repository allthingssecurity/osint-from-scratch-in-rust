use the_patch::count_steps;

fn main() {
    for name in ["tree-no-lamp", "from-elsewhere", "bigger", "mirrored", "off-the-grid", "saved-as-jpeg"] {
        let file = std::fs::read(format!("photos/{name}.bmp")).expect("I can't open the picture");
        let steps = count_steps(&file);
        println!("{name}: {}", steps[11]);
    }
}
