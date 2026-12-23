use sure_likely_we_dont_know::{keep, show};

fn main() {
    let visitor = 10;
    let nobody = 90;
    show("before we listen", visitor, nobody);
    show("the dog barks", keep(visitor, 9, 10), keep(nobody, 2, 10));
}
