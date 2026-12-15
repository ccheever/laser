// Keep the schema role lookup and both original colour enums. The reader
// exposes a four-edge chain and logs every lookup in call order.
mod host {
    use std::cell::Cell;
    pub type SlotId = usize;
    #[derive(PartialEq)]
    pub enum Kind { SvgPart, Other }
    #[derive(Clone, Copy)]
    pub struct Site { pub declaration: u32 }
    pub mod scene_delta {
        #[derive(Clone, Copy)]
        pub struct Text(pub u32);
        impl Text {
            pub fn colour(self) -> bool { self.0 & 1 != 0 }
            pub fn role_ink(self) -> bool { self.0 & 2 != 0 }
            pub fn paired_ink(self) -> bool { self.0 & 4 != 0 }
        }
        #[derive(Clone, Copy)]
        pub struct Layout {
            pub text: Text, pub color: u32, pub dark: u32, pub parent: Option<usize>,
        }
        pub struct TextNode { pub layout: Option<Layout> }
    }
    pub mod paint {
        use super::{scene_delta::*, Cell};
        pub use exact_core_plan::paint::{PaintInputs, VectorColor};
        pub struct Reader<'a> {
            pub calls: Cell<u32>,
            pub rows: &'a [[u32; 7]],
        }
        impl Reader<'_> {
            pub fn note(&self, n: u32) { self.calls.set(self.calls.get() * 4 + n); }
            pub fn reader(&self) -> &Self { self }
            pub fn get(&self, id: usize) -> Option<TextNode> {
                self.note(1);
                (self.rows[id][0] != 0).then_some(TextNode {
                    layout: Some(Layout { text: Text(0), color: 0, dark: 0,
                        parent: (id + 1 < self.rows.len()).then_some(id + 1) }),
                })
            }
            pub fn paint(&self, id: u32, _: &TextNode, _: [f32;2]) -> Option<PaintInputs<'_>> {
                self.note(3);
                let r = &self.rows[id as usize];
                (r[0] == 3).then(|| super::super::inputs(&r[1..]))
            }
        }
    }
}

mod subject {
    use super::{host as exact_core, host as exact_core_plan, host as exact_scene};
    use super::host::paint::PaintInputs;
    // PINNED_METHOD
}

use host::{paint::*, scene_delta::*, Kind, Site};

fn inputs(row: &[u32]) -> PaintInputs<'static> {
    let colour = |v: &[u32]| match v[0] {
        0 => None,
        1 => Some(VectorColor::None),
        2 => Some(VectorColor::Current),
        3 => Some(VectorColor::Pair([v[1], v[2]])),
        4 => Some(VectorColor::Role(v[1] as u8)),
        _ => unreachable!(),
    };
    PaintInputs { fill: colour(row), stroke: colour(&row[3..]), ..Default::default() }
}

fn main() {
    for case in 0..256u32 {
        let mut rows = [[0;7];4];
        for (i,r) in rows.iter_mut().enumerate() {
            let j = i as u32;
            *r = [case >> (2*j) & 3, 0, 0, 0, 0, 0, 0];
            if (case + j) % 3 != 0 { r[1..4].copy_from_slice(&[3, j+11, j+15]); }
            if (case + j) % 2 == 0 { r[4..7].copy_from_slice(&[3, j+21, j+25]); }
            if case % 7 == 0 { r[4..7].copy_from_slice(&[4, 12, 0]); }
        }
        let core = Reader { calls: Default::default(), rows: &rows };
        let part = case % 11 != 0;
        let kind = if part { Kind::SvgPart } else { Kind::Other };
        let mode = [0,1,5,2,2][case as usize % 5];
        let light = if case % 5 == 3 { 12 } else { 2 };
        let row = TextNode { layout: Some(Layout {
            text: Text(mode), color: light, dark: 3, parent: Some(0),
        })};
        let mut header = [0, 17, u32::from(part), mode, light, 3, 0, 0, 0, 0, 0, 0];
        if case % 13 == 0 { header[6..9].copy_from_slice(&[3, 90, 91]); }
        if case % 17 == 0 { header[9] = 2; }
        let result = subject::resolve_vector_paint(kind, Site { declaration: 17 },
            &row, Some(&inputs(&header[6..])), &core, |id| {
                core.note(2);
                (rows[id][0] >= 2).then_some(Site { declaration: id as u32 })
            });
        let (status, values) = match result {
            Ok(p) => (0, [0, p.site, p.current.0, p.current.1, p.current.2,
                p.fill.0, p.fill.1, p.fill.2, p.stroke.0, p.stroke.1, p.stroke.2]),
            Err(message) => {
                assert_eq!(message, "vector paint needs sRGB or light-dark colours; replace the platform or wide-gamut colour");
                (1, [0;11])
            }
        };
        println!("{}",serde_json::json!([header, rows, core.calls.get(), status, values]));
    }
}
