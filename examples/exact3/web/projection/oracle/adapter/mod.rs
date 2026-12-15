pub mod raw {
    #![allow(dead_code)]
    include!(env!("BINDINGS"));
}

pub fn escape(text: &str) -> String {
    let mut buf = vec![0u8; text.len().checked_mul(6).unwrap()];
    let count = raw::web_projection_escape(&mut buf, text.as_bytes()).unwrap();
    buf.truncate(usize::try_from(count).unwrap());
    String::from_utf8(buf).unwrap()
}

pub fn record_region_link(links: &mut Vec<String>, href: &str) {
    let mut buf = vec![0u8; href.len()];
    let count = raw::web_projection_record_region_link(&mut buf, href.as_bytes()).unwrap();
    buf.truncate(usize::try_from(count).unwrap());
    if !buf.is_empty() {
        links.push(String::from_utf8(buf).unwrap());
    }
}
