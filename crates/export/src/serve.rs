//! A website on this computer, served the way a host serves it, to watch before it goes
//! online.
//!
//! A page opened from the disk may show the videos next to it but not read them, and the
//! player of a website locked with a password has to read them to decrypt them. So such a
//! website is watched from a web server that only this computer can reach, which lasts as
//! long as Suit does.

use std::{
    fs,
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::Mutex,
    thread,
    time::Duration,
};

/// The folders being served, and where.
static SERVED: Mutex<Vec<(PathBuf, String)>> = Mutex::new(Vec::new());

/// The longest request a browser sends for a file.
const LONGEST: usize = 16 * 1024;

/// The address of `folder`'s `index.html` on a web server of this computer's own, which
/// is started if there is none for it yet.
pub fn serve(folder: &Path) -> io::Result<String> {
    let root = folder.canonicalize()?;
    let mut served = SERVED
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((_, address)) = served.iter().find(|(served, _)| *served == root) {
        return Ok(address.clone());
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    let address = format!("http://127.0.0.1:{port}/");
    let folder = root.clone();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let folder = folder.clone();
            thread::spawn(move || answer(stream, &folder, port));
        }
    });
    served.push((root, address.clone()));
    Ok(address)
}

/// Answers one request: a file of `folder`, or why not.
fn answer(mut stream: TcpStream, folder: &Path, port: u16) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(60)));
    let Some(head) = read_head(&mut stream) else {
        return;
    };
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap_or_default().split(' ');
    let (method, target) = (
        first.next().unwrap_or_default(),
        first.next().unwrap_or("/"),
    );
    let host = lines
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.trim().eq_ignore_ascii_case("host"))
        .map(|(_, value)| value.trim().to_ascii_lowercase());
    // Only a page of this server's own: another website that had a name of its pointed at
    // this computer could otherwise read the folder through the browser.
    let ours = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    let _ = match (method, host) {
        (_, Some(host)) if !ours.contains(&host) => refuse(&mut stream, "403 Forbidden"),
        ("GET" | "HEAD", Some(_)) => match file(folder, target) {
            Some(path) => send(&mut stream, &path, method == "HEAD"),
            None => refuse(&mut stream, "404 Not Found"),
        },
        (_, None) => refuse(&mut stream, "400 Bad Request"),
        _ => refuse(&mut stream, "405 Method Not Allowed"),
    };
}

/// The request line and headers, up to the empty line.
fn read_head(stream: &mut TcpStream) -> Option<String> {
    let mut head = Vec::new();
    let mut part = [0; 2048];
    while !head.windows(4).any(|end| end == b"\r\n\r\n") {
        let read = stream.read(&mut part).ok().filter(|&read| read > 0)?;
        head.extend_from_slice(&part[..read]);
        if head.len() > LONGEST {
            return None;
        }
    }
    String::from_utf8(head).ok()
}

/// The file of `folder` that `target` asks for, if there is one to give: not outside the
/// folder, nor hidden in it, such as what is put together while exporting.
fn file(folder: &Path, target: &str) -> Option<PathBuf> {
    let path = target.split(['?', '#']).next().unwrap_or_default();
    let path = decode(path)?;
    let mut file = folder.to_path_buf();
    for part in path.split('/').filter(|part| !part.is_empty()) {
        if part.starts_with('.') || part.contains(['\\', ':']) {
            return None;
        }
        file.push(part);
    }
    if file.is_dir() {
        file.push("index.html");
    }
    let file = file.canonicalize().ok()?;
    (file.starts_with(folder) && file.is_file()).then_some(file)
}

/// A path of an address with its `%20`s made characters again.
fn decode(path: &str) -> Option<String> {
    let bytes = path.as_bytes();
    let mut plain = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let hex = std::str::from_utf8(bytes.get(at + 1..at + 3)?).ok()?;
            plain.push(u8::from_str_radix(hex, 16).ok()?);
            at += 3;
        } else {
            plain.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(plain).ok()
}

fn send(stream: &mut TcpStream, path: &Path, head_only: bool) -> io::Result<()> {
    let mut file = fs::File::open(path)?;
    let length = file.metadata()?.len();
    let kind = kind(path);
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {length}\r\n\
         Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n\
         Connection: close\r\n\r\n"
    )?;
    if !head_only {
        io::copy(&mut file, stream)?;
    }
    stream.flush()
}

fn refuse(stream: &mut TcpStream, status: &str) -> io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{status}",
        status.len()
    )?;
    stream.flush()
}

/// What a file is, as a browser is told.
fn kind(path: &Path) -> &'static str {
    let ending = path
        .extension()
        .map(|ending| ending.to_string_lossy().to_ascii_lowercase());
    match ending.as_deref() {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("md") | Some("txt") => "text/plain; charset=utf-8",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("pdf") => "application/pdf",
        Some("mp4") | Some("m4v") => "video/mp4",
        Some("webm") => "video/webm",
        Some("mov") => "video/quicktime",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the server answers to a GET of `path`, said to come from `host`.
    fn get(address: &str, path: &str, host: Option<&str>) -> (String, Vec<u8>) {
        let at = address
            .trim_start_matches("http://")
            .trim_end_matches('/')
            .to_owned();
        let mut stream = TcpStream::connect(&at).unwrap();
        let host = host.map_or(format!("Host: {at}\r\n"), |host| {
            format!("Host: {host}\r\n")
        });
        write!(stream, "GET {path} HTTP/1.1\r\n{host}\r\n").unwrap();
        let mut answer = Vec::new();
        stream.read_to_end(&mut answer).unwrap();
        let end = answer
            .windows(4)
            .position(|end| end == b"\r\n\r\n")
            .unwrap();
        let head = String::from_utf8_lossy(&answer[..end]).into_owned();
        (head, answer[end + 4..].to_vec())
    }

    #[test]
    fn a_folder_is_served_to_this_computer_and_nothing_beyond_it() {
        let base = std::env::temp_dir().join(format!("suit-serve-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let site = base.join("my site");
        fs::create_dir_all(site.join("videos")).unwrap();
        fs::create_dir_all(site.join(".suit-new")).unwrap();
        fs::write(site.join("index.html"), "<p>slides</p>").unwrap();
        fs::write(site.join("videos").join("a b.mp4.locked"), [0, 1, 2]).unwrap();
        fs::write(site.join(".suit-new").join("deck.js"), "half made").unwrap();
        fs::write(base.join("secret.txt"), "not this").unwrap();

        let address = serve(&site).unwrap();
        assert!(address.starts_with("http://127.0.0.1:"), "{address}");
        assert_eq!(serve(&site).unwrap(), address, "one server for one folder");

        let (head, body) = get(&address, "/", None);
        assert!(head.starts_with("HTTP/1.1 200"), "{head}");
        assert!(head.contains("text/html"), "{head}");
        assert_eq!(body, b"<p>slides</p>");
        let (head, body) = get(&address, "/videos/a%20b.mp4.locked?x=1", None);
        assert!(head.contains("application/octet-stream"), "{head}");
        assert_eq!(body, [0, 1, 2]);
        for refused in [
            "/../secret.txt",
            "/videos/../../secret.txt",
            "/%2e%2e/secret.txt",
            "/.suit-new/deck.js",
            "/missing.js",
        ] {
            let (head, _) = get(&address, refused, None);
            assert!(head.starts_with("HTTP/1.1 404"), "{refused}: {head}");
        }
        let (head, _) = get(&address, "/", Some("evil.example:80"));
        assert!(head.starts_with("HTTP/1.1 403"), "{head}");
        let _ = fs::remove_dir_all(&base);
    }
}
