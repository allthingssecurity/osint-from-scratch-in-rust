use sure_likely_we_dont_know::{keep, show};

fn main() {
    let visitor = keep(10, 9, 10);
    let nobody = keep(90, 2, 10);
    show("the dog barks", visitor, nobody);
    show("and the gate squeaks", keep(visitor, 2, 3), keep(nobody, 1, 6));
}
