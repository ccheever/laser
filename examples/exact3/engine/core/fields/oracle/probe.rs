// Private probe appended to a scratch copy of scene_delta_properties.rs as
// a child module. It drives the unmodified PropertyStorage::update with
// every write kind and records the encoded record and every reader.
use super::super::{Text, TextNode};
use super::columns::{self, Kind, Link, Value};
use super::*;
use crate::layout_seam::{LayoutOutput, Rect};
use crate::shared::Pool;
use crate::slot::SlotId;
use crate::style_ir::{Direction, Display};
use alloc::{boxed::Box, string::String, vec::Vec};
extern crate std;

fn number(n: f64, out: &mut String) {
    out.push_str(&std::format!("#{n}"));
}
static REAL: Link = columns::link(number);

#[derive(Default)]
struct W(Vec<u8>);
impl W {
    fn u8(&mut self, v: u8) {
        self.0.push(v)
    }
    fn u32(&mut self, v: u32) {
        self.0.extend(v.to_le_bytes())
    }
    fn u64(&mut self, v: u64) {
        self.0.extend(v.to_le_bytes())
    }
    fn bytes(&mut self, b: &[u8]) {
        self.u32(b.len() as u32);
        self.0.extend_from_slice(b)
    }
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}
const STRINGS: [StringProperty; 13] = [
    StringProperty::TestId,
    StringProperty::SemanticTag,
    StringProperty::NavigationKey,
    StringProperty::NavigationBack,
    StringProperty::Label,
    StringProperty::Value,
    StringProperty::RoleTokens,
    StringProperty::NavigationBar,
    StringProperty::NavigationScroll,
    StringProperty::Id,
    StringProperty::ImageSource,
    StringProperty::Href,
    StringProperty::Placeholder,
];
const WORDS: [&str; 14] = [
    "", "heading", "dialog", "symbol:star", "symbol:", "https://x", "http://y", "http:/", "file.png",
    "é漢字", "Heading", "dialogs", "headin", "httpS://z",
];
const FIELDS: [u16; 6] = [0, 1, 5, 9, 300, 65535];
const WORDS32: [u32; 5] = [0, 1, 7, 0x8000_0000, u32::MAX];

fn same(s: &str) -> &str {
    s
}

fn layout(sticky: bool, relative: bool, parent: bool) -> LayoutOutput {
    LayoutOutput {
        precise: None,
        text: Default::default(),
        appearance: if sticky { 1 << 4 } else { 0 } | 1,
        relative,
        parent: parent.then_some(SlotId { slot: 1, generation: 0 }),
        rect: Rect::default(),
        baseline: 0,
        color: 0,
        dark: 0,
        font_size: 0,
        direction: Direction::Ltr,
        display: Display::Block,
    }
}

// The readers a K record must answer alike.
fn readers(w: &mut W, p: &Properties, text: &Text, rng: &mut Rng) {
    w.u64(p.role().map_or(0, |v| 1 << 32 | u64::from(v)));
    w.u64(p.heading_level().map_or(0, |v| 1 << 32 | u64::from(v)));
    for k in STRINGS {
        let s = p.owned(k).unwrap();
        w.u8(s.is_some() as u8);
        w.bytes(s.unwrap_or_default().as_bytes());
    }
    let f = FIELDS[rng.below(6) as usize];
    w.u32(f.into());
    w.u64(p.style_choice(f).map_or(0, |v| 1 << 32 | u64::from(v)));
    let f = FIELDS[rng.below(6) as usize];
    w.u32(f.into());
    let pair = p.style_choice_pair(f);
    w.u8(pair.is_some() as u8);
    w.u32(pair.map_or(0, |v| v[0]));
    w.u32(pair.map_or(0, |v| v[1]));
    let c = rng.below(12) as u16 * 3;
    w.u32(c.into());
    w.u8(p.flag(c).map_or(2, u8::from));
    let mut node = TextNode {
        mount_generation: 0,
        number: 0,
        id: SlotId { slot: 2, generation: 0 },
        text: text.clone(),
        properties: p.clone(),
        layout: None,
    };
    let display = node.display_fields(false, false).unwrap();
    w.u64(display.heading.map_or(0, |h| 1 << 32 | u64::from(h.0)));
    match node.image(same).unwrap() {
        Some(image) => {
            w.u8(1);
            w.u8(image.kind as u8);
            w.bytes(image.source.as_bytes());
        }
        None => {
            w.u8(0);
            w.u8(0);
            w.bytes(&[]);
        }
    }
    w.u8(node.paint_position_for(true, true).is_some() as u8);
    for bits in 0..16u8 {
        node.layout = Some(layout(bits & 1 != 0, bits & 2 != 0, true));
        let r = node.paint_position_for(bits & 4 != 0, bits & 8 != 0);
        w.u8(r.map_or(0, |(rel, policy)| 1 | u8::from(rel) << 1 | u8::from(policy) << 2));
    }
    node.layout = Some(layout(false, true, false));
    w.u8(node.paint_position_for(true, false).is_some() as u8);
}

pub(crate) fn collect() {
    let pool: Pool<String> = Pool::default();
    let text = |s: &str| Text(pool.put(String::from(s)).unwrap());
    let blank = text("t");
    let mut storage = PropertyStorage::default();
    let mut rng = Rng(0x6a09e667f3bcc909);
    // Three files keep each replay within the Pilot's default fuel.
    for (file, range) in [("records", 0..80), ("records_b", 80..160), ("records_c", 160..240)] {
    let mut w = W::default();
    w.u32(range.len() as u32);
    for seq in range {
        let mut current = Properties::default();
        let steps = 1 + rng.below(if seq < 20 { 6 } else { 28 });
        w.u32(steps as u32);
        for _ in 0..steps {
            let op = rng.below(8) as u8;
            let some = rng.below(4) != 0;
            let field: u16 = match op {
                2 => rng.below(13) as u16,
                7 => rng.below(12) as u16 * 3,
                _ => FIELDS[rng.below(6) as usize],
            };
            let b = WORDS32[rng.below(5) as usize];
            let c = WORDS32[rng.below(5) as usize];
            let kind = rng.below(4) as u8;
            let word = match kind {
                1 => rng.below(2),
                2 => [0, 1, u64::MAX, 1 << 63, rng.next()][rng.below(5) as usize],
                _ => [0, 0x8000000000000000, 0x7ff8000000000000, rng.next()][rng.below(4) as usize],
            };
            let s = WORDS[rng.below(WORDS.len() as u64) as usize];
            let write = match op {
                0 => PropertyWrite::Role(some.then_some(b)),
                1 => PropertyWrite::Heading(some.then_some(b)),
                2 => PropertyWrite::String(STRINGS[field as usize], some.then(|| text(s))),
                3 => PropertyWrite::Choice(field, b),
                4 => PropertyWrite::ClearChoice(field),
                5 => PropertyWrite::ChoicePair(field, [b, c]),
                6 => PropertyWrite::ClearChoicePair(field),
                _ => {
                    let value = some.then(|| match kind {
                        0 => Value::Str(text(s)),
                        1 => Value::Bool(word != 0),
                        2 => Value::Int(word as i64),
                        _ => Value::Float(word),
                    });
                    PropertyWrite::Section(Box::new(columns::Staged {
                        link: &REAL,
                        column: field,
                        value,
                        refused: false,
                    }))
                }
            };
            let next = storage.update(&current, &write).unwrap();
            let outcome = match (&current.0, &next.0) {
                (Some(x), Some(y)) if x.identical(y) => 0,
                (None, None) => 0,
                (_, None) => 1,
                _ => 2,
            };
            w.u8(op);
            w.u32(field.into());
            w.u8(some as u8);
            w.u32(b);
            w.u32(c);
            w.u8(kind);
            w.u64(word);
            w.bytes(s.as_bytes());
            w.u8(outcome);
            let mut wire = Vec::new();
            next.encode(&mut wire);
            assert_eq!(wire.len(), next.bytes());
            w.bytes(&wire);
            w.u64(next.bytes() as u64);
            readers(&mut w, &next, &blank, &mut rng);
            let _ = Kind::Str;
            current = next;
        }
    }
    std::fs::write(std::format!("{file}.bin"), w.0).unwrap();
    }
}
