//! A clock made of a lamp, its shadow and the sun.

/// The lamp in Cubbon Park: where it stands, in degrees, and how high it is, in metres.
pub const NORTH: f64 = 12.9763;
pub const EAST: f64 = 77.5929;
pub const LAMP: f64 = 4.0;

/// How long is the shadow of a pole, if the sun is so many degrees high?
pub fn shadow(pole: f64, sun: f64) -> f64 {
    pole / sun.to_radians().tan()
}

/// How far east is the spot under the sun? The minutes are counted from midnight, on an Indian clock.
pub fn sun_east(minutes: f64, late: f64) -> f64 {
    82.5 - (minutes - 720.0 - late) / 4.0
}

/// How high is the sun, seen from one spot, when it stands straight above another spot? All in degrees.
pub fn sun_height(north: f64, east: f64, sun_north: f64, sun_east: f64) -> f64 {
    let a = north.to_radians();
    let b = sun_north.to_radians();
    let turn = (east - sun_east).to_radians();
    let part = a.sin() * b.sin() + a.cos() * b.cos() * turn.cos();
    part.asin().to_degrees()
}

/// The height of the sun at the lamp.
pub fn sun_at_lamp(minutes: usize, sun_north: f64, late: f64) -> f64 {
    let sun_east = sun_east(minutes as f64, late);
    sun_height(NORTH, EAST, sun_north, sun_east)
}

/// Print one line: the time, the sun, the shadow, and the side to which it falls.
pub fn show(minutes: usize, sun_north: f64, late: f64) {
    let sun = sun_at_lamp(minutes, sun_north, late);
    print!("{:02}:{:02} sun {sun:.1}", minutes / 60, minutes % 60);
    print!(", shadow {:.2} m", shadow(LAMP, sun));
    if sun_east(minutes as f64, late) > EAST {
        println!(", to the west");
    } else {
        println!(", to the east");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, by: f64) {
        assert!((a - b).abs() < by, "{a} is not close to {b}");
    }

    #[test]
    fn shadows_that_we_know() {
        close(shadow(1.0, 45.0), 1.0, 0.001);
        close(shadow(4.0, 45.0), 4.0, 0.001);
        close(shadow(1.0, 36.5), 1.35, 0.005);
    }

    #[test]
    fn suns_that_we_know() {
        close(sun_height(0.0, 77.0, 0.0, 77.0), 90.0, 0.001);
        close(sun_height(0.0, 77.0, 0.0, 47.0), 60.0, 0.001);
        close(sun_height(0.0, 77.0, 0.0, -13.0), 0.0, 0.001);
        close(sun_height(40.0, 10.0, 10.0, 10.0), 60.0, 0.001);
    }

    #[test]
    fn the_spot_under_the_sun() {
        close(sun_east(720.0, 0.0), 82.5, 0.001);
        close(sun_east(780.0, 0.0), 67.5, 0.001);
        close(sun_east(965.0, 5.0), 22.5, 0.001);
    }

    /// These heights come from a much better formula: code/tools/check-ch11-sun.py.
    #[test]
    fn close_to_the_better_formula() {
        close(sun_at_lamp(16 * 60 + 5, 14.2, 5.0), 36.46, 0.15);
        close(sun_at_lamp(8 * 60 + 10, -23.4, -1.0), 19.19, 0.15);
    }
}
