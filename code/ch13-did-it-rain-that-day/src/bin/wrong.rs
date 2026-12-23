use did_it_rain_that_day::rain_or_zero;

fn main() {
    let table = std::fs::read_to_string("august-2024.txt").expect("I can't open the table");
    let mut dry_days = 0;
    let mut wet_days = 0;
    for line in table.lines() {
        if rain_or_zero(line) == 0.0 {
            dry_days = dry_days + 1;
        } else {
            wet_days = wet_days + 1;
        }
    }
    println!("{dry_days} days without rain, {wet_days} days with rain");
}
