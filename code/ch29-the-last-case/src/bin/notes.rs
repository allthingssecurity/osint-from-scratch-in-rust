use last_case::photo::{find, find_notes, print_date, print_spot};

fn main() {
    for name in ["photo.jpg", "photo-2.jpg"] {
        let file = std::fs::read(format!("evidence/{name}")).expect("I can't open the photo");
        print!("{name}: ");
        print_spot(&file);
        let start = find_notes(&file);
        if start > 0 {
            let notes = &file[start..];
            let more = find(notes, 8, 34665);
            print!("{name}: taken ");
            print_date(notes, find(notes, more, 36867));
        }
    }
}
