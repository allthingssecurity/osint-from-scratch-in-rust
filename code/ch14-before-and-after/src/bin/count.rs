use before_and_after::count;

fn main() {
    let lake = std::fs::read("photos/lake.bmp").expect("I can't open the picture");
    for name in ["before", "after"] {
        let file = std::fs::read(format!("photos/{name}.bmp")).expect("I can't open the picture");
        let dark = count(&file, &lake, 'D');
        let green = count(&file, &lake, 'G');
        let bare = count(&file, &lake, 'B');
        println!("{name}: {dark} dark, {green} green, {bare} bare or dry");
        let one = (dark + green + bare) as f64 / 100.0;
        print!("  of 100 dots: {:.0} dark, ", dark as f64 / one);
        println!("{:.0} green, {:.0} bare or dry", green as f64 / one, bare as f64 / one);
    }
}
