use the_patch::count_steps;

fn main() {
    for name in ["tree", "tree-no-lamp"] {
        let file = std::fs::read(format!("photos/{name}.bmp")).expect("I can't open the picture");
        println!("{name}");
        let steps = count_steps(&file);
        for step in 0..600 {
            if steps[step] > 0 {
                println!("  step {step}: {}", steps[step]);
            }
        }
    }
}
