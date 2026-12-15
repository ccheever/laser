fn escape(s: &str) -> String {
    s.replace('\x02', "\x022")
        .replace('\x01', "\x021")
        .replace('\0', "\x020")
}

fn unescape(s: &str) -> String {
    s.replace("\x020", "\0")
        .replace("\x021", "\x01")
        .replace("\x022", "\x02")
}
