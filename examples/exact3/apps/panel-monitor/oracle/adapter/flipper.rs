use super::k;
use exact_linux::{Calls, Direction, Host, Key, Keys};
use std::{
    io::{BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
};
include!(concat!(env!("OUT_DIR"), "/keys.rs"));

pub fn encoded(s: &str) -> String {
    let mut b = vec![0; s.len() * 3];
    let n = k::panel_encode(s.as_bytes(), &mut b).unwrap();
    b.truncate(n.try_into().unwrap());
    String::from_utf8(b).unwrap()
}
fn field(b: Vec<u8>, n: i64) -> Option<Option<String>> {
    match n {
        -2 => Some(None),
        n if n >= 0 => Some(Some(String::from_utf8(b[..n as usize].to_vec()).unwrap())),
        _ => None,
    }
}
pub fn string_field(body: &str, key: &str) -> Option<Option<String>> {
    let mut b = vec![0; body.len()];
    let n = k::panel_field(body.as_bytes(), key.as_bytes(), &mut b).unwrap();
    field(b, n)
}
fn message(code: u32, request: &[u8], detail: &str) -> String {
    let mut buf = vec![0; 128 + request.len() + detail.len()];
    let n = k::panel_message(code, request, detail.as_bytes(), &mut buf).unwrap() as usize;
    String::from_utf8(buf[..n].to_vec()).unwrap()
}
pub fn socket() -> Result<PathBuf, String> {
    let var = std::env::var_os(message(0, &[], ""));
    match k::panel_host(4, var.is_some()).unwrap() {
        5 => Ok(var.unwrap().into()),
        6 => Err(message(1, &[], "")),
        _ => unreachable!(),
    }
}
pub fn on_the_panel<C: Calls>(host: &mut Host<C>) {
    let mut step = 0;
    loop {
        step = k::panel_host(step, false).unwrap();
        match step {
            0 => break,
            1 => host.keys_are(Keys::Keypad(KEYS)),
            2 => host.keyboard_with(Box::new(|title, text, typed| {
                let (title, text) = (title.to_owned(), text.to_owned());
                std::thread::spawn(move || {
                    let reply = socket().and_then(|s| type_text(&s, &title, &text));
                    match k::panel_callback(true, reply.is_ok()).unwrap() {
                        1 => typed.give(reply.unwrap()),
                        2 => {
                            eprintln!("{}", message(5, &[], &reply.unwrap_err()));
                            typed.give(None)
                        }
                        _ => unreachable!(),
                    }
                });
            })),
            3 => host.leave_with(Box::new(|| {
                k::panel_callback(false, socket().and_then(|s| leave(&s)).is_ok()).unwrap() == 3
            })),
            _ => unreachable!(),
        }
    }
}
pub fn type_text(socket: &Path, title: &str, text: &str) -> Result<Option<String>, String> {
    post(socket, true, title, text)
}
pub fn leave(socket: &Path) -> Result<(), String> {
    post(socket, false, "", "").map(drop)
}
fn post(socket: &Path, keyboard: bool, title: &str, text: &str) -> Result<Option<String>, String> {
    let mut request = vec![0; 128 + 3 * (title.len() + text.len())];
    let n = k::panel_request(keyboard, title.as_bytes(), text.as_bytes(), &mut request).unwrap();
    request.truncate(n.try_into().unwrap());
    let (mut status, mut header, mut body) = (String::new(), String::new(), String::new());
    let mut io: Option<BufReader<UnixStream>> = None;
    let mut step = k::panel_post(0, true, &[]).unwrap();
    let mut error: Option<std::io::Error> = None;
    loop {
        let operation = match step {
            1 => UnixStream::connect(socket).map(|s| io = Some(BufReader::new(s))),
            2 => io.as_mut().unwrap().get_mut().write_all(&request),
            3 => io.as_mut().unwrap().read_line(&mut status).map(drop),
            4 => {
                header.clear();
                io.as_mut().unwrap().read_line(&mut header).map(drop)
            }
            5 => io.as_mut().unwrap().read_line(&mut body).map(drop),
            6 => break,
            7 => return Err(message(2, &request, &error.unwrap().to_string())),
            _ => unreachable!(),
        };
        error = operation.err();
        step = k::panel_post(step, error.is_none(), header.as_bytes()).unwrap();
    }
    let mut b = vec![0; body.len()];
    let n = k::panel_reply(keyboard, status.as_bytes(), body.as_bytes(), &mut b).unwrap();
    if n == -5 {
        return Err(message(3, &request, &status));
    }
    field(b, n).ok_or_else(|| message(4, &request, &body))
}
