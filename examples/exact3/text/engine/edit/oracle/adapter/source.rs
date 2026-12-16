extern crate te_edit_source;
use super::EditReceipt;
use crate::items::{ItemKind, Items};
use core::ops::Range;
use exact_layout::{Direction, LayoutUnit, NodeKey, VerticalAlign};

pub(super) struct StyledSource {
    session: te_edit_source::host::Session,
}

impl StyledSource {
    pub fn new(source: &str, items: &Items) -> Self {
        let mut session = te_edit_source::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        for item in items.iter() {
            let mut fields = [0; 8];
            let mut tag = 0;
            let mut word = 0;
            let mut percent = [0; 3];
            let mut align = |v| {
                let (t, w, p) = encode_alignment(v);
                tag = t;
                word = w;
                percent = p.unwrap_or_default().te_edit_words();
                percent[0]
            };
            use ItemKind::*;
            let kind = match item.kind {
                Text => 0,
                InlineBoxStart {
                    node,
                    direction,
                    continuation,
                    padding_start,
                    border_start,
                    margin_start,
                    vertical_align,
                    paint_only,
                } => {
                    fields = [
                        node.index,
                        node.generation,
                        padding_start.raw() as u32,
                        border_start.raw() as u32,
                        margin_start.raw() as u32,
                        align(vertical_align),
                        paint_only as u32,
                        (direction == Direction::Rtl) as u32 | ((continuation as u32) << 1),
                    ];
                    1
                }
                InlineBoxEnd {
                    node,
                    padding_end,
                    border_end,
                    margin_end,
                } => {
                    fields = [
                        node.index,
                        node.generation,
                        padding_end.raw() as u32,
                        border_end.raw() as u32,
                        margin_end.raw() as u32,
                        0,
                        0,
                        0,
                    ];
                    2
                }
                EmptyInline { .. } => 3,
                AtomicInline {
                    node,
                    width,
                    height,
                    baseline,
                    vertical_align,
                    out_of_flow,
                } => {
                    fields = [
                        node.index,
                        node.generation,
                        width.raw() as u32,
                        height.raw() as u32,
                        baseline.raw() as u32,
                        align(vertical_align),
                        out_of_flow as u32,
                        0,
                    ];
                    4
                }
                ForcedBreak => 5,
                Tab => 6,
                SoftHyphen => 7,
                BidiControl(cp) => {
                    fields[0] = cp as u32;
                    8
                }
            };
            let mut row = [0; 10];
            row[..8].copy_from_slice(&fields);
            row[8..].copy_from_slice(&percent[1..]);
            let (a, b) = (item.source.start, item.source.end);
            let original = source.as_bytes().get(a..b).unwrap_or_default();
            let flat = &items.text().as_bytes()[item.bytes.clone()];
            // K requests a continuation only for matching text. A page
            // boundary is independent of the two UTF-8 endpoints.
            let mut offset = 0;
            const PAGE: usize = 1024 * 1024;
            let code = loop {
                let page = |data: &[u8]| offset..data.len().min(offset + PAGE);
                let result = session
                    .collect(
                        0,
                        &original[page(original)],
                        &flat[page(flat)],
                        a as u64,
                        b as u64,
                        item.style as u64,
                        kind,
                        &row,
                        tag,
                        word,
                        source.len() as u64,
                        flat.len() as u64,
                        u32::from(source.as_bytes().get(b).copied().unwrap_or(0)),
                    )
                    .unwrap();
                if result != 4 {
                    break result;
                }
                offset += PAGE;
            };
            match code {
                0 => (),
                1 => panic!("item outside UTF-8 source"),
                2 => panic!("text item differs from source"),
                _ => panic!("source storage refused"),
            }
        }
        Self { session }
    }

    pub fn apply(&mut self, e: &EditReceipt) {
        assert!(self
            .session
            .stage(
                0,
                e.range.start as u64,
                e.range.end as u64,
                e.new_text.len() as u64
            )
            .unwrap());
    }

    pub fn finish(&mut self, accept: bool) {
        assert!(self.session.finish(0, accept).unwrap());
    }

    pub fn window(&mut self, result: &mut Items, source: &str, range: Range<usize>) {
        let mut cursor = 0;
        loop {
            let mut row = [0; 20];
            let next = self
                .session
                .window(
                    0,
                    cursor,
                    range.start as u64,
                    range.end as u64,
                    source.len() as u64,
                    &mut row,
                )
                .unwrap();
            if next == 0 {
                break;
            }
            cursor = next.try_into().unwrap();
            let a = (u64::from(row[0]) | (u64::from(row[18]) << 32)) as usize;
            let b = (u64::from(row[1]) | (u64::from(row[19]) << 32)) as usize;
            let style = (u64::from(row[2]) | (u64::from(row[15]) << 32)) as usize;
            let [index, generation, x, y, z, align, flag, bits] = row[5..13].try_into().unwrap();
            let alignment = || {
                let mut d = [0; 10];
                d[8] = row[13];
                d[9] = row[14];
                decode_alignment(
                    &d,
                    Some(AuthoredPercentage::te_edit_from_words([
                        align, row[16], row[17],
                    ])),
                )
            };
            let node = NodeKey { index, generation };
            let unit = |v: u32| LayoutUnit::from_raw(v as i32);
            use ItemKind::*;
            let kind = match row[3] {
                0 => {
                    result.push_text(&source[range.start + a..range.start + b], a, style);
                    continue;
                }
                1 => InlineBoxStart {
                    node,
                    direction: if bits & 1 == 0 {
                        Direction::Ltr
                    } else {
                        Direction::Rtl
                    },
                    continuation: bits & 2 != 0,
                    padding_start: unit(x),
                    border_start: unit(y),
                    margin_start: unit(z),
                    vertical_align: alignment(),
                    paint_only: flag != 0,
                },
                2 => InlineBoxEnd {
                    node,
                    padding_end: unit(x),
                    border_end: unit(y),
                    margin_end: unit(z),
                },
                4 => AtomicInline {
                    node,
                    width: unit(x),
                    height: unit(y),
                    baseline: unit(z),
                    vertical_align: alignment(),
                    out_of_flow: flag != 0,
                },
                5 => ForcedBreak,
                6 => Tab,
                7 => SoftHyphen,
                8 => BidiControl(char::from_u32(index).unwrap()),
                _ => unreachable!(),
            };
            result.push(kind, a..b, style)
        }
    }
}
