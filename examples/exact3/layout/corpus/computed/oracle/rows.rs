use crate::{
    document::{viewport, Node},
    geometry::Frames,
    property::Property,
};

pub fn engine_rows(document: &Node) -> Vec<Vec<String>> {
    let mut nodes = vec![document];
    let mut counts = vec![];
    while counts.len() < nodes.len() {
        let n = nodes[counts.len()];
        counts.push(n.children.len().try_into().unwrap());
        nodes.extend(n.children.iter());
    }
    let mut order = vec![0; 2 * nodes.len()];
    let mut work = vec![0; order.len()];
    let n = k::lc_observe_engine_rows(&counts, &mut work, &mut order).unwrap();
    let root = viewport().computed(Default::default(), &TextStyle::default(), Display::Block);
    let mut styles = vec![None; nodes.len()];
    let mut rows = Vec::new();
    for pair in order.chunks_exact(2).take(n.try_into().unwrap()) {
        let (parent, text) = if pair[1] == u32::MAX {
            &root
        } else {
            styles[pair[1] as usize].as_ref().unwrap()
        };
        let id = pair[0] as usize;
        let (b, t) = nodes[id].computed(parent.writing, text, parent.display);
        rows.push(engine(&b, &t));
        styles[id] = Some((b, t));
    }
    rows
}

fn flatten(rows: &[Vec<String>]) -> (Vec<u8>, Vec<u32>) {
    let mut data = Vec::new();
    let ends = rows
        .iter()
        .flatten()
        .map(|s| {
            data.extend_from_slice(s.as_bytes());
            data.len().try_into().unwrap()
        })
        .collect();
    (data, ends)
}

pub fn compare(label: &str, actual: &[Vec<String>], observed: &[Vec<String>]) -> Vec<String> {
    let (a, left) = flatten(actual);
    let (b, right) = flatten(observed);
    let mut ends = vec![0; left.len()];
    let mut buf = vec![0; 512];
    loop {
        let n = k::lc_observe_compare(label.as_bytes(), &a, &b, &left, &right, &mut ends, &mut buf)
            .unwrap();
        if n == -1 {
            buf.resize(grow(buf.len()), 0);
            continue;
        }
        return strings(&buf, &ends[..usize::try_from(n).unwrap()]);
    }
}

pub fn declared(p: &Property) -> Node {
    let mut payload = Vec::new();
    let [kind, tag, a, b, _, len] = packed::pack(p, &mut payload);
    let mut row = vec![kind, tag, a, b, len];
    row.extend(payload);
    let mut dst = vec![0; row.len() + 12];
    let n = k::lc_observe_declared(&row, &mut dst).unwrap();
    use Property::*;
    let lent = match p {
        LegacyVertical(s) | LegacyBox(s) | NamedColumns(s) | NamedColumn(s) | NamedColumnEnd(s)
        | NamedAreas(s) | NamedArea(s) => Some(*s),
        _ => None,
    };
    if let Some(s) = lent {
        assert!(s
            .bytes()
            .map(i32::from)
            .eq(dst[10..10 + len as usize].iter().copied()));
    }
    decode::read(lent, &dst[..usize::try_from(n).unwrap()], &mut 0)
}
pub fn control(threshold: bool, index: u32, excess: i32, cross: bool) -> Node {
    let mut dst = [0; 128];
    let n = k::lc_observe_control(threshold, index, excess, cross, &mut dst).unwrap();
    decode::read(None, &dst[..usize::try_from(n).unwrap()], &mut 0)
}
pub fn direction(
    docs: &[Node],
    captures: &[Frames],
    rule: fn(&BoxStyle) -> (bool, bool),
) -> (usize, usize) {
    let mut tape = Vec::new();
    let mut flags = Vec::new();
    for (doc, frames) in docs.iter().zip(captures) {
        let (style, _) = doc.computed(Default::default(), &TextStyle::default(), Display::Block);
        let (x, y) = rule(&style);
        flags.push((x as u32) | ((y as u32) << 1));
        let root = frames[0].as_ref().unwrap();
        tape.extend(root.rect);
        tape.extend(frames[1].as_ref().unwrap().rect);
        tape.extend(root.scroll);
    }
    let mut result = [0; 2];
    assert_eq!(
        k::lc_observe_direction_control(&tape, 3, &flags, &mut result).unwrap(),
        2
    );
    (result[0] as usize, result[1] as usize)
}
