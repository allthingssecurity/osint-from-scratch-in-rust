use seen_before_again::{keep, miss};

fn main() {
    let new = keep("message");
    let old = keep("box-3");
    let mut fits = 0;
    for start in 0..41 {
        if miss(&new, &old, start, 50) < 3.0 {
            fits = fits + 1;
        }
    }
    println!("message in box 3: {fits} of 41 places fit");

    let new = keep("still");
    let old = keep("box-4");
    let mut fits = 0;
    for start in 0..41 {
        if miss(&new, &old, start, 50) < 3.0 {
            fits = fits + 1;
        }
    }
    println!("still in box 4: {fits} of 41 places fit");
}
