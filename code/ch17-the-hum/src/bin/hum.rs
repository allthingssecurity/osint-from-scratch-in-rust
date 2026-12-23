use the_hum::all_hums;

fn main() {
    let ours = all_hums();
    for i in 0..35 {
        print!("{:.2} ", ours[i]);
        if i % 6 == 5 {
            println!();
        }
    }
    println!();
}
