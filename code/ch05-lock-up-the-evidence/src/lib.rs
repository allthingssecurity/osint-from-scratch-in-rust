//! Fingerprints for files: two home-made ones, and SHA-256.
pub mod sha256;
use sha256::fingerprint;

/// First try: add up all the bytes.
pub fn add_up(file: &[u8]) -> usize {
    let mut total = 0;
    for i in 0..file.len() {
        total = total + file[i] as usize;
    }
    total
}

/// Second try: the first byte counts once, the second twice, the third three times.
pub fn add_in_order(file: &[u8]) -> usize {
    let mut total = 0;
    for i in 0..file.len() {
        let byte = file[i] as usize;
        total = total + (i + 1) * byte;
    }
    total
}

/// Print the time from the notes. It has 8 letters and starts at place 145.
pub fn print_time(file: &[u8]) {
    for i in 145..153 {
        print!("{}", file[i] as char);
    }
}

/// SHA-256, written with 64 signs.
pub fn print_fingerprint(file: &[u8]) {
    for byte in fingerprint(file) {
        print!("{byte:02x}");
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sums_from_the_book() {
        assert_eq!(add_up(b"TREE"), 304);
        assert_eq!(add_up(b"REET"), 304);
        assert_eq!(add_in_order(b"TREE"), 731);
        assert_eq!(add_in_order(b"REET"), 763);
        assert_eq!(add_up(b"SSFD"), 304);
        assert_eq!(add_in_order(b"SSFD"), 731);
    }

    fn hex(file: &[u8]) -> String {
        fingerprint(file).iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn sha256_gives_the_published_results() {
        assert_eq!(hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(
            hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }
}
