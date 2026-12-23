use last_case::shadow::{apart, shadow, show, sun_at_lamp, LAMP};

fn main() {
    println!("the shadow is {:.2} m long", apart(0.0, 0.0, 1.5, 1.7));
    for step in 0..288 {
        let minutes = step * 5;
        let sun = sun_at_lamp(minutes, -23.1, 3.0);
        let long = shadow(LAMP, sun);
        if sun > 0.0 && long > 2.1 && long < 2.4 {
            show(minutes, -23.1, 3.0);
        }
    }
}
