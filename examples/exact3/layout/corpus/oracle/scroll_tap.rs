// Take a copy at the host boundary. Only the original solver decides which
// fragments reached that boundary and only stock::activate supplies answers.
#[path = "scroll_hosts.rs"]
mod stock;
use exact_layout::{Overflow, ScrollGeometry};
use std::io::Write;
pub use stock::*;
pub fn pack_policies(p: &[[Overflow; 2]]) -> Vec<u32> {
    p.iter().map(|[x, y]| *x as u32 + 256 * *y as u32).collect()
}
pub fn pack_bars(b: &[[bool; 2]]) -> Vec<u32> {
    b.iter().map(|[x, y]| *x as u32 + 2 * *y as u32).collect()
}
pub fn activate(
    p: &[[Overflow; 2]],
    bars: &[[bool; 2]],
    frozen: &mut [bool],
    published: impl Iterator<Item = (usize, ScrollGeometry, bool)>,
) -> Vec<[bool; 2]> {
    let list: Vec<_> = published.collect();
    let before: Vec<_> = frozen.iter().map(|&v| v as i32).collect();
    let result = stock::activate(p, bars, frozen, list.iter().copied());
    let mut data = vec![p.len() as i32, list.len() as i32];
    data.extend(pack_policies(p).iter().map(|&x| x as i32));
    data.extend(pack_bars(bars).iter().map(|&x| x as i32));
    data.extend(before);
    data.extend(pack_bars(&result).iter().map(|&x| x as i32));
    data.extend(frozen.iter().map(|&x| x as i32));
    for (i, g, m) in list {
        data.extend([
            i as i32,
            g.overflow.width.raw(),
            g.overflow.height.raw(),
            g.port.width.raw(),
            g.port.height.raw(),
            m as i32,
        ]);
    }
    let path = std::path::PathBuf::from(std::env::var("LC_RECORD").unwrap());
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path.join("rounds.jsonl"))
        .unwrap();
    writeln!(file, "{:?}", data).unwrap();
    result
}

pub fn policies(doc: &crate::document::Node) -> Vec<[Overflow; 2]> {
    use crate::{document::Element, property::Property};
    let result = stock::policies(doc);
    let mut queue = vec![doc];
    let mut rows = Vec::new();
    let mut i = 0;
    while i < queue.len() {
        let n = queue[i];
        let element = match n.element {
            Element::Div => 0,
            Element::Span => 1,
            Element::Button => 2,
            Element::Image(_) => 3,
            Element::Svg(_) => 4,
            Element::EmptyImage => 5,
        };
        let mut values = [-1; 3];
        for property in &n.properties {
            match property {
                Property::Overflow(v) => values[0] = *v as i32,
                Property::OverflowX(v) => values[1] = *v as i32,
                Property::OverflowY(v) => values[2] = *v as i32,
                _ => (),
            }
        }
        rows.extend([
            element,
            values[0],
            values[1],
            values[2],
            queue.len() as i32,
            n.children.len() as i32,
        ]);
        queue.extend(&n.children);
        i += 1;
    }
    rows.extend(pack_policies(&result).iter().map(|&x| x as i32));
    let path = std::path::PathBuf::from(std::env::var("LC_RECORD").unwrap());
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path.join("policies.jsonl"))
        .unwrap();
    writeln!(file, "{:?}", rows).unwrap();
    result
}
