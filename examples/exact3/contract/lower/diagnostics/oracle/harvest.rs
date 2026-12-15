use super::*;
use std::io::Write;

fn record(op: u32, input: &[u8], reply: &[u8]) {
    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    let s = format!("{op}\t{}\t{}\n", hex(input), hex(reply));
    std::fs::OpenOptions::new().create(true).append(true)
        .open(std::env::var("CD_CAPTURE").unwrap()).unwrap().write_all(s.as_bytes()).unwrap();
}

#[test]
fn harvest_authoring() {
    for bad in include!("events.rs") {
        let src = format!(include!("fixture.rs"),bad=bad);
        let file = contract_syntax::parse(&src).unwrap();
        let checked = contract_types::check(&file, crate::tags::style).unwrap();
        let analysis = contract_analyze::check(&checked).unwrap();
        let e = crate::lower(&checked, &analysis, None).unwrap_err();
        let Node::Element{tag, ..} = &file.components[0].view[0] else { panic!() };
        let mut d=(tag.len() as u32).to_le_bytes().to_vec();
        d.extend(tag.as_bytes());
        d.extend(bad.as_bytes());
        record(1,&d,format!("{}\0{}",e.id,e.message).as_bytes());
    }
}
