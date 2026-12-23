use the_shadow_clock::{shadow, show, sun_at_lamp, LAMP};

fn main() {
    for step in 0..288 {
        let minutes = step * 5;
        let sun = sun_at_lamp(minutes, 14.2, 5.0);
        let long = shadow(LAMP, sun);
        if sun > 0.0 && long > 5.3 && long < 5.5 {
            show(minutes, 14.2, 5.0);
        }
    }
}
