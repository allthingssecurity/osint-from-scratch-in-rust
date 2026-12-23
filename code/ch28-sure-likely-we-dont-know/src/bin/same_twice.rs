use sure_likely_we_dont_know::{keep, show};

fn main() {
    let visitor = keep(10, 9, 10);
    let nobody = keep(90, 2, 10);
    show("you hear the dog", visitor, nobody);
    show("your sister hears it too", keep(visitor, 9, 9), keep(nobody, 18, 18));
    show("the mistake", keep(visitor, 9, 10), keep(nobody, 2, 10));
}
