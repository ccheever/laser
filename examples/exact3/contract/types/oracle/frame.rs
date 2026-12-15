use contract_syntax::Span;
use contract_types::{Ref, Shapes, Ty};
include!(env!("CT_PINNED_FRAME"));

fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}

// Observe the private frame boundary while the unchanged scope tests run.
// The frame body and lookup logic are from Exact3.
mod frame {
    use super::*;
    #[derive(Debug, Clone)]
    pub(crate) struct Frame {
        inner: pinned::Frame,
        initial: usize,
    }
    impl std::ops::Deref for Frame {
        type Target = pinned::Frame;
        fn deref(&self) -> &Self::Target {
            &self.inner
        }
    }
    impl Frame {
        pub fn new(names: Vec<(String, Ref, Ty)>, region: bool) -> Self {
            Self {
                initial: names.len(),
                inner: pinned::Frame::new(names, region),
            }
        }
        pub fn push_name(&mut self, entry: (String, Ref, Ty)) {
            self.inner.push_name(entry)
        }
        pub fn find(&self, query: &str) -> Option<usize> {
            let answer = self.inner.find(query);
            let mut bytes = vec![];
            for (s, _, _) in &self.inner.names {
                bytes.extend_from_slice(&(s.len() as u32).to_le_bytes());
                bytes.extend_from_slice(s.as_bytes());
            }
            println!(
                "find\t{}\t{}\t{}\t{}\t{}",
                self.initial,
                self.inner.names.len(),
                hex(&bytes),
                hex(query.as_bytes()),
                answer.map_or(u32::MAX, |p| p as u32)
            );
            answer
        }
    }
}
mod harvest {
    use super::*;
    use frame::Frame;
    use std::sync::Arc;
    include!(env!("CT_SCOPE"));
    include!(env!("CT_SCOPE_TESTS"));

    pub fn run() {
        an_indexed_frame_finds_a_names_first_entry();
        an_inner_frame_shadows_an_indexed_outer_one();
        a_region_frame_counts_depth_past_an_indexed_frame();
        a_name_added_after_a_lookup_is_found();
    }
}

fn ty_id(t: &Ty) -> u32 {
    match t {
        Ty::Unknown => 12,
        Ty::Number => 3,
        Ty::String => 4,
        Ty::Bool => 5,
        _ => unreachable!(),
    }
}
fn bindings(op: u32, tag: u32, index: u32, scope: contract_types::Scope) {
    let mut row = vec![op, tag, index, scope.region_depth()];
    for name in ["item", "position"] {
        let value = scope
            .lookup(name)
            .map(|(r, t)| {
                let (kind, n) = match r {
                    Ref::Item(n) => (7, n),
                    Ref::Index(n) => (8, n),
                    Ref::Bound(n) => (9, n),
                    Ref::Local(n) => (10, n),
                    _ => unreachable!(),
                };
                [kind, n, ty_id(t)]
            })
            .unwrap_or([u32::MAX; 3]);
        row.extend(value);
    }
    println!(
        "bind\t{}",
        row.iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join("\t")
    );
}

fn main() {
    harvest::run();
    let mut seed = 0x71d29u32;
    for count in [0, 1, 2, 7, 15, 16, 17, 20, 31, 32, 33, 63, 64] {
        let mut names = Vec::new();
        for i in 0..count {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            names.push((format!("λ{}", seed % 27), Ref::Slot(i), Ty::Number));
        }
        let mut f = frame::Frame::new(names, false);
        for q in ["", "λ1", "λ26", "late", "late"] {
            f.find(q);
            f.push_name((q.into(), Ref::Slot(count), Ty::String));
            f.find(q);
        }
    }
    for (tag, ty) in [
        (8, Ty::List(Box::new(Ty::String))),
        (9, Ty::BoundedList(Box::new(Ty::String), 0)),
        (7, Ty::Option(Box::new(Ty::String))),
        (5, Ty::Bool),
        (12, Ty::Unknown),
    ] {
        for idx in [Some("position"), None] {
            let mut s = contract_types::Scope::default();
            s.push_each_of("item", idx, ty.clone());
            bindings(0, tag, if idx.is_some() { 1 } else { u32::MAX }, s);
        }
        let mut s = contract_types::Scope::default();
        s.push_some_of("item", ty);
        bindings(1, tag, 0, s);
    }
    let mut s = contract_types::Scope::default();
    s.push_none();
    bindings(2, 0, 0, s);
    for index in [0, 7, u32::MAX] {
        let mut s = contract_types::Scope::default();
        s.push_let("item", index, Ty::String);
        bindings(3, 0, index, s);
    }
    let mut shapes = Shapes::default();
    shapes
        .map
        .insert("A".into(), vec![("x".into(), Ty::Number)]);
    shapes.map.insert(
        "B".into(),
        vec![
            ("y".into(), Ty::Bool),
            ("x".into(), Ty::String),
            ("x".into(), Ty::Number),
        ],
    );
    for (tag, id, obj) in [
        (10, 0, Ty::Record("A".into())),
        (10, 1, Ty::Record("B".into())),
        (10, 2, Ty::Record("C".into())),
        (3, 0, Ty::Number),
    ] {
        for (name, field) in [(3, "x"), (4, "y"), (5, "z")] {
            let result = shapes
                .member(&obj, field)
                .map_or(u64::MAX, |(i, t)| ((i as u64) << 32) | ty_id(t) as u64);
            println!("member\t{tag}\t{id}\t{name}\t{result}");
        }
    }
}
