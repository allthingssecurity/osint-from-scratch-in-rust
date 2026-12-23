//! The evidence log.
use crate::sha256::fingerprint;

/// SHA-256, written with 64 signs. (From chapter 5.)
pub fn print_fingerprint(file: &[u8]) {
    for byte in fingerprint(file) {
        print!("{byte:02x}");
    }
    println!();
}
