//! Ask our own website for a page, and look at the number in the answer.
use std::io::{Read, Write};
use std::net::TcpStream;

pub mod photo;
pub mod server;

/// The door number of our own site.
pub const PORT: u16 = 8025;

/// Ask our own computer for a page, and give back the whole answer. The address is always 127.0.0.1.
pub fn ask(port: u16, name: &str) -> Vec<u8> {
    let mut call = TcpStream::connect(format!("127.0.0.1:{port}")).expect("No answer. Is the server running?");
    let request = format!("GET /{name} HTTP/1.0\r\n\r\n");
    call.write_all(request.as_bytes()).expect("I can't send the request");
    let mut answer = Vec::new();
    call.read_to_end(&mut answer).expect("I can't read the answer");
    answer
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    /// Start the server behind any free door, and give back the door's number. It ends together with the test.
    fn start(folder: &'static str, list: bool) -> u16 {
        let door = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = door.local_addr().unwrap().port();
        std::thread::spawn(move || server::answer_all(door, folder, list, false));
        port
    }

    fn open(port: u16, name: &str) -> bool {
        ask(port, name)[9..].starts_with("200".as_bytes())
    }

    #[test]
    fn before_most_doors_are_open() {
        let port = start("site-before", true);
        for name in ["index.html", "", "notes.txt", "index.html.bak", "photos/", "photos/nest.jpg", "photos/nest-too-dark.jpg"] {
            assert!(open(port, name), "{name}");
        }
        assert!(ask(port, "nothing.html").starts_with("HTTP/1.0 404".as_bytes()));
    }

    #[test]
    fn after_only_the_page_and_its_photos_are_open() {
        let port = start("site-after", false);
        for name in ["index.html", "photos/heron.jpg", "photos/nest.jpg"] {
            assert!(open(port, name), "{name}");
        }
        for name in ["nothing.html", "notes.txt", "index.html.bak", "photos/", "photos", "photos/nest-too-dark.jpg"] {
            assert!(!open(port, name), "{name}");
        }
    }

    #[test]
    fn nobody_gets_out_of_the_folder() {
        let port = start("site-before", true);
        for name in ["../Cargo.toml", "photos/../../Cargo.toml", "..", "photos/..", "/etc/hosts", ".hidden", "a//b", "%2e%2e/Cargo.toml", "..\\Cargo.toml"] {
            assert!(!open(port, name), "{name}");
        }
    }

    #[test]
    fn a_photo_comes_whole_and_only_the_old_one_has_a_spot() {
        for (folder, spot) in [("site-before", true), ("site-after", false)] {
            let port = start(folder, false);
            let file = std::fs::read(format!("{folder}/photos/nest.jpg")).unwrap();
            let answer = ask(port, "photos/nest.jpg");
            assert!(answer.ends_with(&file));
            assert_eq!(photo::find_notes(&answer) > 0, spot);
        }
    }
}
