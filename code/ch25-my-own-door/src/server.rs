//! A very small web server, for this computer only. The chapter says what it does, and you don't have to read it.
//! It listens at 127.0.0.1, so no other computer can reach it. It only sends files from one folder.
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

/// Open the door and answer for ever. `list` says if we send a list when somebody asks for a folder.
pub fn serve(folder: &'static str, list: bool) {
    let port = crate::PORT;
    let Ok(door) = TcpListener::bind(("127.0.0.1", port)) else {
        println!("Door {port} is taken. Is the server still running in another window?");
        println!("Stop it there with Ctrl and C, or write another number for PORT in src/lib.rs.");
        return;
    };
    println!("Our site is at http://127.0.0.1:{port}/ and only this computer can see it.");
    println!("To stop: hold Ctrl and press C.");
    answer_all(door, folder, list, true);
}

/// Answer everybody who comes to this door. Each visitor gets a helper (a thread), so nobody has to wait.
pub fn answer_all(door: TcpListener, folder: &'static str, list: bool, talk: bool) {
    for call in door.incoming().flatten() {
        std::thread::spawn(move || {
            // If the visitor has gone away in the meantime, there's nothing left to do.
            let _ = answer_one(call, folder, list, talk);
        });
    }
}

fn answer_one(mut call: TcpStream, folder: &str, list: bool, talk: bool) -> std::io::Result<()> {
    call.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut request = Vec::new();
    let mut part = [0; 1024];
    while !request.windows(4).any(|w| w == b"\r\n\r\n") && request.len() < 8192 {
        let n = call.read(&mut part)?;
        if n == 0 {
            break;
        }
        request.extend_from_slice(&part[..n]);
    }
    let request = String::from_utf8_lossy(&request);
    let mut words = request.split_whitespace();
    if words.next() != Some("GET") {
        return Ok(());
    }
    let name = words.next().unwrap_or("/").trim_start_matches('/');
    let found = look(folder, name, list);
    if talk {
        println!("asked for /{name}: {}", if found.is_some() { 200 } else { 404 });
    }
    let (number, sort, body) = match found {
        Some((sort, body)) => ("200 OK", sort, body),
        None => ("404 Not Found", "text/plain", b"There's nothing here.\n".to_vec()),
    };
    let head = format!("HTTP/1.0 {number}\r\nContent-Type: {sort}\r\nContent-Length: {}\r\n\r\n", body.len());
    call.write_all(head.as_bytes())?;
    call.write_all(&body)
}

/// Look for a file or a folder. Give back what sort of thing it is and its bytes, or None.
fn look(folder: &str, name: &str, list: bool) -> Option<(&'static str, Vec<u8>)> {
    let name = if name.is_empty() { "index.html" } else { name };
    let path = name.trim_end_matches('/');
    // Every part of the name must be plain, so nobody gets out of our folder.
    let plain = |p: &str| !p.is_empty() && !p.starts_with('.') && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    if !path.split('/').all(plain) {
        return None;
    }
    let place = format!("{folder}/{path}");
    if std::path::Path::new(&place).is_dir() {
        if !list || !name.ends_with('/') {
            return None;
        }
        let mut names: Vec<String> = std::fs::read_dir(&place).ok()?.flatten().map(|f| f.file_name().to_string_lossy().to_string()).filter(|n| !n.starts_with('.')).collect();
        names.sort();
        let mut page = format!("<html>\n<body style=\"font-family: Helvetica, Arial, sans-serif; margin: 24px\">\n<h1>List of {name}</h1>\n");
        for n in names {
            page += &format!("<p><a href=\"{n}\">{n}</a></p>\n");
        }
        return Some(("text/html", (page + "</body>\n</html>\n").into_bytes()));
    }
    let sort = match path.rsplit('.').next() {
        Some("html") => "text/html",
        Some("jpg") => "image/jpeg",
        _ => "text/plain",
    };
    std::fs::read(place).ok().map(|body| (sort, body))
}
