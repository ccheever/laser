extern crate te_edit_source;
use super::EditReceipt;
use crate::items::{ItemKind, Items};
use core::ops::Range;
use exact_layout::{Direction, LayoutUnit, NodeKey, VerticalAlign};

pub(super) struct StyledSource {
    session: te_edit_source::host::Session,
    alignments: Vec<VerticalAlign>,
}

impl StyledSource {
    pub fn new(source: &str, items: &Items) -> Self {
        let mut session = te_edit_source::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        let mut alignments = Vec::new();
        for item in items.iter() {
            let mut fields = [0; 8];
            let mut align = |v| {
                let id = alignments.len();
                alignments.push(v);
                u32::try_from(id).unwrap()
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
            let code = session
                .collect(
                    0,
                    source.as_bytes(),
                    &items.text().as_bytes()[item.bytes.clone()],
                    item.source.start as u64,
                    item.source.end as u64,
                    item.style.try_into().unwrap(),
                    kind,
                    &fields,
                )
                .unwrap();
            match code {
                0 => (),
                1 => panic!("item outside UTF-8 source"),
                2 => panic!("text item differs from source"),
                _ => panic!("source storage refused"),
            }
        }
        Self {
            session,
            alignments,
        }
    }

    pub fn apply(&mut self, e: &EditReceipt) {
        assert!(self
            .session
            .stage(
                0,
                e.range.start.try_into().unwrap(),
                e.range.end.try_into().unwrap(),
                e.new_text.len().try_into().unwrap()
            )
            .unwrap());
    }

    pub fn finish(&mut self, accept: bool) {
        assert!(self.session.finish(0, accept).unwrap());
    }

    pub fn window(&mut self, result: &mut Items, source: &str, range: Range<usize>) {
        let mut cursor = 0;
        loop {
            let mut row = [0; 13];
            let next = self
                .session
                .window(
                    0,
                    cursor,
                    range.start.try_into().unwrap(),
                    range.end.try_into().unwrap(),
                    source.len().try_into().unwrap(),
                    &mut row,
                )
                .unwrap();
            if next == 0 {
                break;
            }
            cursor = next.try_into().unwrap();
            let a = row[0] as usize;
            let b = row[1] as usize;
            let style = row[2] as usize;
            let [index, generation, x, y, z, align, flag, bits] = row[5..].try_into().unwrap();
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
                    vertical_align: self.alignments[align as usize],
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
                    vertical_align: self.alignments[align as usize],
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
