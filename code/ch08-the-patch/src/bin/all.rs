use the_patch::same;

fn main() {
    for name in ["tree", "tree-no-lamp"] {
        let file = std::fs::read(format!("photos/{name}.bmp")).expect("I can't open the picture");
        let mut looked = 0;
        let mut found = 0;
        for a in 0..600 {
            for b in a + 1..600 {
                looked = looked + 1;
                if same(&file, a, b) {
                    found = found + 1;
                }
            }
        }
        println!("{name}: {looked} pairs, {found} are the same");
    }
}
