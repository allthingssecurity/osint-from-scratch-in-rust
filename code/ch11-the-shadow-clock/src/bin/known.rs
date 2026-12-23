use the_shadow_clock::{shadow, sun_height};

fn main() {
    println!("Shadow of 1 m, sun at 45: {:.2}", shadow(1.0, 45.0));
    println!("Shadow of 1 m, sun at 36.5: {:.2}", shadow(1.0, 36.5));
    println!("Right under the sun: {:.1}", sun_height(0.0, 77.0, 0.0, 77.0));
    println!("30 degrees away: {:.1}", sun_height(0.0, 77.0, 0.0, 47.0));
    println!("90 degrees away: {:.1}", sun_height(0.0, 77.0, 0.0, -13.0));
}
