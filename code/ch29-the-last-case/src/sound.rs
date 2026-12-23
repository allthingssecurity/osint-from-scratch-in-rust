//! Find the crashes in a sound, and compare two sounds.
use crate::picture::number_backwards;
use crate::video::jumps;

/// Number i of the sound. It can be below zero. (From chapter 15.)
pub fn number(sound: &[u8], i: usize) -> f64 {
    let value = number_backwards(sound, 44 + i * 2, 2) as f64;
    if value > 32767.0 {
        value - 65536.0
    } else {
        value
    }
}

/// How loud is piece n of the sound? The number that is furthest from 0. A piece has 320 numbers. (From chapter 20.)
pub fn loudness(sound: &[u8], n: usize) -> f64 {
    let mut biggest = 0.0;
    for i in n * 320..(n + 1) * 320 {
        let far = number(sound, i).abs();
        if far > biggest {
            biggest = far;
        }
    }
    biggest
}

/// The bangs in 250 pieces of a sound. (From chapter 20.)
pub fn bangs(sound: &[u8]) -> [bool; 250] {
    let mut row = [0.0; 250];
    for n in 0..250 {
        row[n] = loudness(sound, n);
    }
    jumps(&row, 5000.0)
}

/// How many flashes have a bang `gap` beats later? (From chapter 20.)
pub fn pairs(flash: &[bool], bang: &[bool], gap: usize) -> usize {
    let mut count = 0;
    for n in 0..250 - gap {
        if flash[n] && bang[n + gap] {
            count = count + 1;
        }
    }
    count
}

/// We compare 4000 numbers of two sounds, so half a second. How many in 100 are on the same side of zero in both?
pub fn same_side(a: &[u8], start_a: usize, b: &[u8], start_b: usize) -> usize {
    let mut same = 0;
    for i in 0..4000 {
        let up_a = number(a, start_a + i) > 0.0;
        let up_b = number(b, start_b + i) > 0.0;
        if up_a == up_b {
            same = same + 1;
        }
    }
    same * 100 / 4000
}
