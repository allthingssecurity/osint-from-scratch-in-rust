use sure_likely_we_dont_know::{keep, show};

fn main() {
    let old = 300;
    let new = 700;
    show("before we look", old, new);
    show("our tool says yes", keep(old, 8, 10), keep(new, 1, 100));
    show("three exclamation marks", keep(old, 6, 10), keep(new, 6, 10));
}
