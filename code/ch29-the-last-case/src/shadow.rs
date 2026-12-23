//! The shadow clock. The functions are the old ones. Only the three numbers at the top are new.

/// The lake, in degrees, as the notes of the photo give it. The "lamp" is now the post of the sign, in metres.
pub const NORTH: f64 = 12.9971;
pub const EAST: f64 = 77.6662;
pub const LAMP: f64 = 2.0;

/// How long is the shadow of a pole, if the sun is so many degrees high? (From chapter 11.)
pub fn shadow(pole: f64, sun: f64) -> f64 {
    pole / sun.to_radians().tan()
}

/// How far east is the spot under the sun? The minutes are counted from midnight, on an Indian clock. (From chapter 11.)
pub fn sun_east(minutes: f64, late: f64) -> f64 {
    82.5 - (minutes - 720.0 - late) / 4.0
}

/// How high is the sun, seen from one spot, when it stands straight above another spot? All in degrees. (From chapter 11.)
pub fn sun_height(north: f64, east: f64, sun_north: f64, sun_east: f64) -> f64 {
    let a = north.to_radians();
    let b = sun_north.to_radians();
    let turn = (east - sun_east).to_radians();
    let part = a.sin() * b.sin() + a.cos() * b.cos() * turn.cos();
    part.asin().to_degrees()
}

/// The height of the sun at the lamp. (From chapter 11.)
pub fn sun_at_lamp(minutes: usize, sun_north: f64, late: f64) -> f64 {
    let sun_east = sun_east(minutes as f64, late);
    sun_height(NORTH, EAST, sun_north, sun_east)
}

/// Print one line: the time, the sun, the shadow, and the side to which it falls. (From chapter 11.)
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

/// How far apart are two spots on our map, in metres? (The rule from chapter 10.)
pub fn apart(right_a: f64, up_a: f64, right_b: f64, up_b: f64) -> f64 {
    let across = right_a - right_b;
    let up = up_a - up_b;
    (across * across + up * up).sqrt()
}
