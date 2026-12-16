#![allow(dead_code)]
extern crate self as exact_plan;
extern crate self as exact_plan_kernel_helpers;
use std::collections::{BTreeMap, BTreeSet};
mod k {
    include!("webcss.rs");
}
mod file_map;
fn index(n: usize) -> u32 {
    n.try_into().unwrap()
}
fn observed() {}
struct Sheet {
    words: Vec<u32>,
    bytes: Vec<u8>,
    enabled: bool,
}
struct Census {
    css_sheet: Sheet,
    split_regions: bool,
}
#[derive(Clone, Copy)]
struct NodesId(u32);
struct BindingsId(u32);
struct Row {
    expr: (),
    body: Code,
    owner: Option<NodesId>,
    unsettled: bool,
    ty: NodesId,
}
struct Code {
    offset: u32,
    len: u32,
}
struct Plan {
    code: Vec<u8>,
    derives: Vec<Row>,
    bindings: Vec<Row>,
}
impl Plan {
    fn binding(&self, id: BindingsId) -> &Row {
        &self.bindings[id.0 as usize]
    }
}
#[derive(Clone, Copy, Ord, PartialOrd, Eq, PartialEq)]
enum StyleId {
    Item = 6,
}
impl StyleId {
    const ALL: [Self; 1] = [Self::Item];
}
mod plan_view {
    pub struct View {
        pub nodes: Vec<u32>,
        pub bindings: Vec<u32>,
        pub regions: Vec<u32>,
        pub arms: Vec<u32>,
    }
    pub fn view(_: &super::Plan) -> View {
        View {
            nodes: vec![0, u32::MAX, u32::MAX, 0, 0, 1, 0, 0],
            bindings: vec![1, 6, 0, 1, 1],
            regions: vec![],
            arms: vec![],
        }
    }
}
mod regions {
    pub struct Document {
        pub activation: std::ops::Range<usize>,
        pub shape_bytes: usize,
    }
    impl Document {
        pub fn remap_ranges(&mut self, _: &impl Fn(usize) -> usize) {
            unreachable!()
        }
    }
}
mod mode {
    pub fn changing(_: &super::Plan) -> bool {
        false
    }
}
mod window_mode {
    pub fn enabled(_: &super::Plan) -> bool {
        false
    }
}
mod bridge {
    pub fn tuples(_: &super::Plan) -> u32 {
        1
    }
}
mod lowering {
    pub enum Expr {
        Text(()),
    }
    pub struct Lowered {
        pub value: Expr,
    }
    pub fn lower(_: &super::Plan, _: ()) -> Result<Lowered, ()> {
        unreachable!()
    }
}
mod viewport_pointer {
    pub struct Sheet;
    impl Sheet {
        pub fn binding(&self, _: u32) -> bool {
            false
        }
    }
}

fn locate_motion_wasm(_: (), photo: bool) -> Result<Vec<u8>, String> {
    assert!(photo);
    Ok(b"abc".to_vec())
}
// INSERT_ADAPTER
fn main() {
    // INSERT_VECTORS
    let plan = Plan {
        code: vec![255],
        derives: vec![],
        bindings: vec![Row {
            expr: (),
            body: Code { offset: 0, len: 1 },
            owner: None,
            unsettled: false,
            ty: NodesId(0),
        }],
    };
    let mut census = Census {
        css_sheet: Sheet {
            words: vec![0; 11],
            bytes: vec![0; 8],
            enabled: true,
        },
        split_regions: false,
    };
    let (kind, ids) = facts(&plan, 0, "a", &viewport_pointer::Sheet, true);
    let share = can_share_class(&plan, NodesId(0), &census);
    assert_eq!(
        (kind, !ids.is_empty(), share),
        EXPECTED_SITE,
        "oracle mismatch"
    );
    let sheet = &mut census.css_sheet;
    let s = &mut sheet.words;
    assert_eq!(k::web_css_init(0, b"", s), Ok(0));
    for tag in b"HJPQ" {
        assert_eq!(
            k::web_css_attr(s, &mut sheet.bytes, *tag, b"x", &mut [0], &mut [0; 32]),
            Ok(4)
        );
    }
    assert_eq!(k::web_css_next(s), Ok(true));
    assert_eq!(k::web_css_replay(s, &[0, 2]), Ok(true));
    let input = SOURCE.to_vec();
    let mut data = BTreeMap::from([("one".into(), START..input.len())]);
    let mut files = BTreeMap::from([("one".into(), input)]);
    sheet.finalize_files(&mut files, &mut BTreeMap::new(), &mut data);
    assert_eq!(files.get("one"), Some(&WANT.to_vec()), "oracle mismatch");
    assert_eq!(data["one"], UPDATED, "oracle mismatch");
    let mut hashes = BTreeMap::new();
    init(7, &mut files, &mut hashes).unwrap();
    assert_eq!(
        files.get("exact-motion.mjs"),
        Some(&include_bytes!("js.bin").to_vec()),
        "oracle mismatch"
    );
    assert_eq!(
        files.get("motion.wasm"),
        Some(&b"abc".to_vec()),
        "oracle mismatch"
    );
    assert_eq!(
        hashes.get("\0motion.wasm"),
        Some(&DIGEST.to_vec()),
        "oracle mismatch"
    );
    println!("matched");
}
