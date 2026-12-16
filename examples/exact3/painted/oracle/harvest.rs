use exact_painted::{Accessible, Clip, Frame, Read};
use exact_scene::Snapshot;
use std::io::Write;
mod wire {
    include!(concat!(env!("PAINT_ORACLE"), "/adapter/input.rs"));
}
use wire::words;
fn frame(b: &mut Vec<u8>, r: Frame) {
    words(
        b,
        &[r.0.to_bits(), r.1.to_bits(), r.2.to_bits(), r.3.to_bits()],
    );
}
fn string(b: &mut Vec<u8>, s: &str) {
    words(b, &[u32::try_from(s.len()).expect("K length exceeds u32")]);
    b.extend(s.as_bytes());
}
fn tree(b: &mut Vec<u8>, nodes: &[Accessible], parent: u32) {
    for n in nodes {
        words(
            b,
            &[
                n.node,
                parent,
                n.role as u32,
                n.level.unwrap_or(u32::MAX),
                n.platform_name as u32,
                n.takes_input as u32,
                n.reachable as u32,
            ],
        );
        frame(b, n.frame);
        string(b, &n.name);
        tree(b, &n.children, n.node);
    }
}
fn encode(r: &Read) -> Vec<u8> {
    let mut b = vec![];
    tree(&mut b, &r.accessibility, u32::MAX);
    words(&mut b, &[u32::try_from(r.covered.len()).expect("K length exceeds u32")]);
    words(&mut b, &r.covered);
    words(&mut b, &[u32::try_from(r.owned.len()).expect("K length exceeds u32")]);
    for &(n, c) in &r.owned {
        words(&mut b, &[n, c]);
    }
    for d in &r.display {
        words(&mut b, &[d.node]);
        frame(&mut b, d.rectangle);
        words(
            &mut b,
            &[
                d.paint.is_some() as u32,
                d.heading.is_some() as u32,
                d.colour.is_some() as u32,
                d.font.map_or(u32::MAX, |f| match f.size.to_bits() {
                    u32::MAX => f32::NAN.to_bits(), // all-ones is the absence tag
                    bits => bits,
                }),
                d.drawn_by_role.map_or(u32::MAX, |x| x.role as u32),
                d.drawn_by_role.map_or(0, |x| x.flags),
            ],
        );
        match d.clip {
            Clip::Unspecified => words(&mut b, &[0]),
            Clip::Unclipped => words(&mut b, &[1]),
            Clip::Rectangle(r) => {
                words(&mut b, &[2]);
                frame(&mut b, r);
            }
        }
        match &d.text {
            Some(t) => string(&mut b, t),
            None => words(&mut b, &[u32::MAX]),
        }
    }
    b
}
fn emit(s: &Snapshot, full: bool, answer: Result<Vec<u8>, &String>) {
    let (rows, pool) = wire::fixture(s);
    let colour = wire::colours(s);
    let (ok, expect) = match answer {
        Ok(b) => (true, b),
        Err(e) => (false, e.as_bytes().to_vec()),
    };
    let mut data = vec![];
    data.extend(s.header.revision.to_le_bytes());
    data.extend([full as u8, ok as u8]);
    for part in [&rows[..], &pool, &colour, &expect] {
        words(&mut data, &[u32::try_from(part.len()).expect("K length exceeds u32")]);
        data.extend(part);
    }
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var("PAINT_CAPTURE").unwrap())
        .unwrap();
    f.write_all(&data).unwrap();
}
pub fn read(s: &Snapshot) -> Result<Read, String> {
    let r = exact_painted::read(s);
    emit(s, true, r.as_ref().map(encode));
    r
}
pub fn read_accessibility(s: &Snapshot) -> Result<Vec<Accessible>, String> {
    let r = exact_painted::read_accessibility(s);
    emit(
        s,
        false,
        r.as_ref().map(|t| {
            let mut b = vec![];
            tree(&mut b, t, u32::MAX);
            b
        }),
    );
    r
}
