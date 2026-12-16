extern crate alloc;
#[macro_use]
#[path="stock/text/engine/src/work.rs"]
mod work;
#[path="stock/text/engine/src/items.rs"]
mod items;
#[path="stock/text/engine/src/whitespace.rs"]
mod phase;
use exact_text::bidi;
use exact_layout::{TextStyle, WhiteSpace, NodeKey, LayoutUnit, Direction};
use items::*;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};
include!("meta.rs");

fn words(data: &mut Vec<u8>, row: &[u32]) {
    for n in row { data.extend(n.to_le_bytes()); }
}

fn capture(items: &Items, mode: WhiteSpace, flags: u32, steps: usize) -> Vec<u8> {
    let styles = [TextStyle {white_space: mode, ..Default::default()},
                  TextStyle {white_space: WhiteSpace::PreLine, ..Default::default()}];
    let mut work = work::Work::default();
    work.can_wait_for_shaping = true;
    assert!(!work.due_chunk(steps));
    let mut yields = 0;
    let f = {
        let mut task = pin!(phase::collapsed(items, &styles, flags & 1 != 0, flags & 2 != 0, &mut work));
        loop {
            if let Poll::Ready(f) = task.as_mut().poll(&mut Context::from_waker(Waker::noop())) { break f; }
            yields += 1;
        }
    };
    if flags == 3 { assert_eq!(f, phase::phase_one(items, &styles)); }
    let mut remaining = 1;
    while !work.due() { remaining += 1; }
    let mut out = vec![];
    words(&mut out, &[flags, steps as u32, yields, 256-remaining, items.items().len() as u32,
                      f.cells.len() as u32, f.edges.len() as u32]);
    for item in items.items() {
        words(&mut out, &flow_meta(item, &styles));
        words(&mut out, &[item.bytes.len() as u32]);
        out.extend(&items.text().as_bytes()[item.bytes.clone()]);
    }
    for (i, cell) in f.cells.iter().enumerate() {
        let tag = match f.cell_kind(i) {
            ItemKind::Text => 0, ItemKind::ForcedBreak => 1, ItemKind::Tab => 2,
            ItemKind::SoftHyphen => 3, ItemKind::EmptyInline { decorated } => 4 + decorated as u32,
            ItemKind::BidiControl(_) => 6, ItemKind::AtomicInline {out_of_flow, ..} => 7 + out_of_flow as u32,
            _ => unreachable!()
        };
        words(&mut out, &[cell.byte() as u32, cell.ch() as u32 | tag << 24, f.source_start(i) as u32,
                          f.source_end(i) as u32, f.style(i) as u32]);
    }
    for edge in &f.edges {
        let id = items.items().iter().position(|v| v.kind == edge.kind && v.source == edge.source).unwrap();
        words(&mut out, &[edge.bytes.start as u32, id as u32]);
    }
    out
}

fn box_items(plain: bool, place: bool) -> Items {
    let mut items = Items::plain("a ");
    let node = NodeKey { index: 7, generation: 42 };
    let z = LayoutUnit::ZERO;
    items.push(ItemKind::InlineBoxStart { node, direction: Direction::Ltr, continuation:false,
        padding_start:z, border_start:z, margin_start:z, vertical_align:Default::default(), paint_only:plain }, 2..2, 0);
    items.push_text(" \t ", 2, 0);
    items.push(ItemKind::InlineBoxEnd {node, padding_end:z, border_end:z, margin_end:z}, 5..5, 0);
    items.push(ItemKind::AtomicInline {node, width:z, height:z, baseline:z, vertical_align:Default::default(),
        out_of_flow:place}, 5..6, 0);
    items.push_text("  z\n\u{200b}\r\n", 6, 0);
    items.push_text(" \t\n  abc", 20, 1);
    items
}

include!("audit_cases.rs");

fn paragraph_cases() {
    use WhiteSpace::*;
    let mut data=vec![];
    let mut add=|case:Vec<u8>| {
        words(&mut data, &[case.len() as u32]);
        data.extend(case);
    };
    for mode in [Normal, Nowrap, Pre, PreWrap, PreLine, BreakSpaces] {
        for (i, s) in ["", "a  \t\n  b", "界 \r\n 語  😀", "😀a", " \t \u{202a}  \u{2069} \u{200e} ab\u{ad}",
            "a\r\n\r\u{200b}\n b", "a\u{200b} \u{200e}\n \u{200b} b", "a \r\n \n \tb", " \u{b}\u{c}\u{85}\u{2028}\u{2029} "].iter().enumerate() {
            add(capture(&Items::plain(s), mode, 3, 255-i));
        }
        for flags in 0..4 {
            add(capture(&box_items(flags & 1 == 0, true), mode, flags, 225+flags as usize));
        }
        add(capture(&box_items(false, false), mode, 3, 220));
    }
    for steps in 210..=255 {
        add(capture(&box_items(true, true), Normal, 3, steps));
    }
    for n in [1, 255, 256, 257, 520] {
        add(capture(&Items::plain(&(" ".repeat(n)+"x")), Normal, 3, 0));
    }
    for line in include_str!("stock/text/engine/tests/breaks.txt").lines() {
        if !line.is_empty() && !line.starts_with(['#','@','=']) {
            add(capture(&Items::plain(line), Normal, 3, 0));
        }
    }
    let mut audit=Vec::new();
    for input in audit_cases!(items) {
        let case=capture(&input,Normal,3,255);
        words(&mut audit,&[case.len() as u32]);
        audit.extend(case);
    }
    std::fs::write("audit.bin",&audit).unwrap();
    data.extend(audit);
    std::fs::write("paragraph.bin", data).unwrap();
}

fn publication() {
    let mut data=vec![];
    for s in ["a  b", "字  𝄞", "   space   ", "abc é", "ببببببب", "x 🇨🇦", "a\u{2028}b"] {
        let f=phase::phase_one(&Items::plain(s), &[TextStyle::default()]);
        words(&mut data,&[s.len() as u32,f.text.len() as u32]);
        data.extend(f.text.hash().to_le_bytes());
        data.extend(s.as_bytes());
        data.extend(f.text.as_bytes());
    }
    std::fs::write("publication.bin",data).unwrap();
}
