// Only sibling inputs are synthetic. The compared methods, Reader join,
// region offsets and bytecode decoder come from the pinned Rust tree.
#![allow(dead_code, private_interfaces)]
mod events {
    pub mod reach {
        pub struct EdgeMargin;
    }
    include!(concat!(env!("TMPDIR"), "/replace.rs"));
}
mod emission {
    include!(concat!(env!("RUST_TREE"), "/web/src/control/emission.rs"));
}
use emission::{owned, parts, RowHooks};
mod k {
    include!(concat!(env!("TMPDIR"), "/abi/hooks.rs"));
}
mod exact_plan {
    pub use plan_oracle::{bytecode, Opcode, StrId};
    #[derive(PartialEq)]
    pub enum Value {
        Bool(bool),
        Other,
    }
    pub type NodesRow = super::providers::Node;
}
mod focus {
    pub fn reachable(p: &crate::Plan, site: usize) -> bool {
        p.bits[site] & 1 != 0
    }
}
mod list_window {
    pub fn contains_node(p: &crate::Plan, n: &crate::Node) -> bool {
        p.bits[n.parent] & 8 != 0
    }
}
mod expr {
    use crate::exact_plan::Value;
    pub fn constant(p: &crate::Plan, i: usize, _: &()) -> Option<Value> {
        match (p.bits[i] >> 1) & 3 {
            0 => Some(Value::Bool(false)),
            1 => Some(Value::Bool(true)),
            2 => None,
            _ => Some(Value::Other),
        }
    }
    pub const SCRIPT_START: &str = "<script>";
}
mod commands {
    pub fn enabled(p: &super::Plan) -> bool {
        p.doc & 32 != 0
    }
}
mod active {
    pub mod events {
        pub fn multiple(p: &crate::Plan) -> bool {
            p.multiple
        }
        pub fn extended(e: u8) -> bool {
            e == 0
        }
    }
}
mod admission {
    use super::*;
    pub fn outside(p: &Plan) -> bool {
        p.doc & 64 != 0
    }
    pub fn for_plan(p: &Plan) -> &Plan {
        p
    }
    pub fn writer() {}
}
use providers::*;
include!(concat!(env!("TMPDIR"), "/owner_reference.rs"));

#[allow(non_upper_case_globals)]
mod providers {
    use super::*;
    pub const Input: u8 = 1;
    pub const Change: u8 = 2;
    pub const Submit: u8 = 3;
    pub const Press: u8 = 4;
    pub struct Page {
        pub control_hooks: Option<Hooks>,
        pub activation: String,
        pub rebind_controls: bool,
        pub region_edits: Vec<regions::Edit>,
        pub activation_view: Option<std::ops::Range<usize>>,
    }
    #[derive(Clone)]
    pub struct Facts {
        pub route_arms: Option<u32>,
        pub development: bool,
        pub tx_split: bool,
    }
    #[derive(Clone)]
    pub struct Handler {
        pub event: u8,
    }
    #[derive(Clone, Copy)]
    pub struct Ids {
        pub len: usize,
    }
    impl Ids {
        pub fn is_empty(&self) -> bool {
            self.len == 0
        }
        pub fn iter(&self) -> std::ops::Range<usize> {
            0..self.len
        }
    }
    #[derive(Clone, Copy)]
    pub struct Node {
        pub parent: usize,
        pub node_type: u8,
        pub arm: usize,
        pub handlers: Ids,
        pub bindings: Ids,
    }
    pub struct Binding {
        pub expr: usize,
        pub dataset: bool,
    }
    #[derive(Clone)]
    pub struct Plan {
        pub nodes: [Node; 2],
        pub handlers: [Handler; 3],
        pub router: Option<()>,
        pub facts: Facts,
        pub doc: u32,
        pub multiple: bool,
        pub bits: [u32; 2],
        pub attrs: [u8; 2],
        pub name: [&'static str; 2],
        pub fields: std::collections::BTreeMap<u32, ()>,
        pub frozen: &'static str,
        pub dataset: bool,
        pub code: Vec<u8>,
    }
    impl Plan {
        pub fn new(p: &Plan) -> Plan {
            p.clone()
        }
        pub fn view_nodes(&self) -> impl Iterator<Item = (usize, Node)> {
            self.nodes.into_iter().enumerate()
        }
        pub fn binding(&self, id: usize) -> Binding {
            Binding {
                expr: id,
                dataset: id == 1 && self.dataset,
            }
        }
        pub fn handler(&self, id: usize) -> &Handler {
            &self.handlers[id]
        }
        pub fn code(&self, _: usize) -> &[u8] {
            &self.code
        }
        pub fn str(&self, id: exact_plan::StrId) -> &str {
            ["z", "exact-slider-fill"][id.0 as usize]
        }
    }
    pub mod nodes {
        pub fn controlled(p: &crate::Plan) -> bool {
            p.doc & 1 != 0
        }
    }
    pub fn included(p: &Plan, i: usize, _: usize) -> bool {
        p.bits[i] & 1 != 0
    }
    pub fn needs_control(p: &Plan, i: usize, _: &Node) -> bool {
        p.bits[i] & 2 != 0
    }
    pub fn managed_text(p: &Plan, n: &Node) -> bool {
        p.bits[n.parent] & 4 != 0
    }
    pub fn textarea(p: &Plan, n: &Node) -> bool {
        p.bits[n.parent] & 8 != 0
    }
    pub fn bound_value(p: &Plan, n: &Node) -> bool {
        p.bits[n.parent] & 16 != 0
    }
    pub fn unconditional(p: &Plan, n: &Node) -> bool {
        p.bits[n.parent] & 32 != 0
    }
    pub fn listened(p: &Plan, n: &Node) -> bool {
        p.bits[n.parent] & 64 != 0
    }
    pub fn editable(p: &Plan, i: usize) -> bool {
        p.bits[i] & 256 != 0
    }
    #[derive(Clone, Copy)]
    pub enum PropId {
        Editable,
        RetainFocus,
        Inert,
        Disabled,
        Type,
        Value,
    }
    pub enum NodeType {
        TextInput = 1,
    }
    pub fn reads_control(p: &Plan, n: &Node) -> bool {
        p.bits[n.parent] & 32 != 0
    }
    pub mod props {
        pub fn binding(p: &Plan, i: usize, _: PropId) -> Option<Binding> {
            (p.bits[i] & 64 != 0).then_some(Binding {
                expr: i,
                dataset: false,
            })
        }
        pub fn site_scope(_: &Plan, _: usize, _: usize) {}
        use super::*;
        pub fn has_prop(p: &Plan, i: usize, v: PropId) -> bool {
            match v {
                PropId::Inert => p.attrs[i] & 2 != 0,
                PropId::Disabled => p.attrs[i] & 1 != 0,
                PropId::Editable => p.bits[i] & 256 != 0,
                PropId::Value => p.bits[i] & 128 != 0,
                _ => unreachable!(),
            }
        }
        pub fn literal(p: &Plan, i: usize, _: PropId) -> Option<&str> {
            Some(p.name[i])
        }
        pub fn dataset(b: &Binding) -> bool {
            b.dataset
        }
    }
}

fn main() {
    let mut state = 0x8f231172u64;
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        state
    };
    let mut d = vec![0; 131072];
    let names = [
        "range", "range", "select", "email", "date", "number", "time", "switch", "checkbox", "",
        "π",
    ];
    let ids = [0, 17, u32::MAX];
    let mut view = Vec::new();
    let (mut checks,mut supplemental)=(0,0);
    for i in 0..1_000_000usize {
        let seed = next();
        let doc = (seed >> 10) as u32 & 511;
        let mut code = vec![0];
        let bits = [
            0u64,
            (-0.0f64).to_bits(),
            f64::INFINITY.to_bits(),
            f64::NEG_INFINITY.to_bits(),
            f64::NAN.to_bits(),
            1,
            next(),
        ][i % 7];
        code.extend(bits.to_le_bytes());
        code.extend([2, 0, 0, 0, 0, 2, 1, 0, 0, 0]);
        code.truncate([19, 18, 17, 0, 8, 9, 19, 19][i % 8]);
        if i % 13 == 0 {
            code.truncate(9);
            code.push(255)
        }
        let p = Plan {
            nodes: std::array::from_fn(|j| Node {
                parent: j,
                node_type: ((seed >> (50 + j)) & 1) as u8,
                arm: 0,
                handlers: Ids {
                    len: ((seed >> (j * 2 + 32)) & 3) as usize,
                },
                bindings: Ids { len: 2 },
            }),
            handlers: std::array::from_fn(|_| Handler {
                event: (next() >> 32) as u8 % 5,
            }),
            router: (doc & 8 != 0).then_some(()),
            facts: Facts {
                route_arms: None,
                development: doc & 4 != 0,
                tx_split: doc & 256 != 0,
            },
            doc,
            multiple: seed & 64 != 0,
            bits: [next() as u32 >> 23, next() as u32 >> 23],
            attrs: [(seed >> 20) as u8 & 3, (seed >> 22) as u8 & 3],
            name: std::array::from_fn(|_| names[(next() >> 32) as usize % names.len()]),
            fields: ids.iter().copied().map(|i| (i, ())).collect(),
            frozen: if doc & 128 != 0 { "x" } else { "" },
            dataset: seed & 16 != 0,
            code,
        };
        let focus = p
            .bits
            .map(|bits| if bits & 64 == 0 { 0 } else { bits as u8 & 7 });
        assert_eq!(k::web_hooks_retain_focus(&focus).unwrap(), retain_focus(&p));
        checks += 1;
        let node = &p.nodes[0];
        let f = p.bits[0];
        assert_eq!(
            k::web_hooks_readonly(
                node.node_type == 1,
                f & 16 != 0,
                f & 32 != 0,
                f & 256 != 0,
                doc & 1 != 0,
                f & 8 != 0
            )
            .unwrap(),
            readonly(&p, 0, node)
        );
        checks += 1;
        let mut sites = [0; 14];
        view.clear();
        for (j, n) in p.view_nodes() {
            let start = view.len() as u32;
            view.extend(p.name[j].as_bytes());
            let handlers = view.len() as u32;
            view.extend(p.handlers.iter().take(n.handlers.len).map(|h| h.event));
            sites[j * 7..j * 7 + 7].copy_from_slice(&[
                p.bits[j],
                start,
                handlers - start,
                handlers,
                n.handlers.len as u32,
                0,
                6,
            ]);
        }
        let mut result = [0; 3];
        let n = k::web_hooks_project(
            doc,
            &p.attrs,
            &sites,
            &view,
            &[0, 0, 0, p.dataset as u32, 0, p.code.len() as u32],
            &p.code,
            &[0, 1, 18],
            b"zexact-slider-fill",
            &ids,
            &mut result,
            &mut d,
        )
        .unwrap();
        let h = Hooks::for_plan(&p, &p, doc & 2 != 0, doc & 16 != 0);
        use text::Reader::*;
        let reader = match h.reader {
            None => 5,
            Some(Single) => 0,
            Some(Multi(i)) => 1 | (i as u64) << 8,
            Some(Either(i)) => 2 | (i as u64) << 8,
            Some(Absent) => 3,
            Some(Mixed) => 4,
        };
        assert_eq!(
            result,
            [h.bits(), reader, h.gesture_targets.len() as u64],
            "case {i}"
        );
        assert_eq!(&d[..result[2] as usize], h.gesture_targets.as_bytes());
        assert_eq!(
            &d[result[2] as usize..n as usize],
            h.gesture_keys.as_bytes()
        );
        checks += 1;
        let f = next() & 0x7ffff;
        let shaped = seed & 1 != 0;
        let extended = p
            .handlers
            .each_ref()
            .map(|h| active::events::extended(h.event) as u8);
        let n = k::web_hooks_action(f, shaped, p.multiple, &extended, &mut d).unwrap();
        assert_eq!(&d[..n as usize], cold(f).bind_action(&p, shaped).as_bytes());
        checks += 1;
        if i < 8192 {
            let mask = next() & ((1 << 44) - 1);
            let mut row = hot(mask);
            row.reader = h.reader;
            batch(&row, mask, reader, shaped, &mut d);
            supplemental+=1;
            patch(&p, mask, seed & 8 != 0, shaped, &mut d);
            supplemental+=1;
        }
    }
    println!("generated plan+action+focus+readonly comparisons={checks}");
    println!("generated batch+page comparisons={supplemental}");
}

fn batch(h: &Hooks, f: u64, reader: u64, conditional: bool, d: &mut [u8]) {
    let r = h.rows("end;π", conditional);
    let mut m = [0; 13];
    let n = k::web_hooks_row_batch(f, reader, conditional as u8, "end;π".as_bytes(), &mut m, d)
        .unwrap();
    assert_eq!(n, m[8] as i64);
    assert_eq!(m[0], 0);
    for (i, s) in [
        &r.attrs[..],
        &r.record,
        &r.binding,
        r.rebind.as_deref().unwrap_or(""),
        &r.listeners,
        r.press,
        r.click,
        &r.retire,
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(
            &d[m[i] as usize..m[i + 1] as usize],
            s.as_bytes(),
            "part {i} mask {f:#x}"
        );
    }
    assert_eq!(
        [
            m[9] & 2048 != 0,
            m[9] & 16384 != 0,
            m[9] & 8 != 0,
            m[9] & 4096 != 0,
            m[11] != 0,
            m[12] != 0
        ],
        [
            r.retired_events,
            r.ordered,
            r.control_drop,
            r.stable_focus,
            r.rebind.is_some(),
            r.text_input
        ],
        "mask {f:#x}"
    );
    assert_eq!(m[10], r.control_dispatch.map_or(0, |b| 1 + b as u32));
}

fn patch(plan: &Plan, f: u64, present: bool, rebind: bool, d: &mut [u8]) {
    let page = "<script>π</script>";
    let mut p = Page {
        control_hooks: present.then(|| hot(f)),
        activation: page.into(),
        rebind_controls: rebind,
        activation_view: Some(1..4),
        region_edits: vec![regions::Edit::at(8, "π", None)],
    };
    let mut spans = [1, 4, 8, 10];
    let mut m = [0; 4];
    let n = k::web_hooks_patch(
        present,
        nodes::controlled(plan),
        rebind,
        f,
        expr::SCRIPT_START.len() as u32,
        page.as_bytes(),
        &mut spans,
        &mut m,
        d,
    )
    .unwrap();
    let answer = activate(plan, &mut p);
    if let Err(e) = answer {
        assert_eq!(n, -4);
        let s = k::web_hooks_literal(10, false, d).unwrap();
        assert_eq!(e.as_bytes(), &d[..s as usize]);
    } else if !present {
        assert_eq!((m[0], n), (0, 0));
    } else {
        assert_eq!(m[0] as usize, p.region_edits.len());
        assert_eq!(&d[..m[3] as usize], p.activation.as_bytes());
        if rebind {
            let (src, body, start, end) = regions::bounds(&p.region_edits[1]);
            assert_eq!((m[1] as usize, m[2] as usize), (start, end));
            assert_eq!(&d[start..end], src.as_bytes());
            assert_eq!(&d[m[3] as usize..n as usize], body.unwrap().as_bytes());
        } else {
            assert_eq!(m[3] as i64, n)
        }
    }
    let view = p.activation_view.unwrap();
    let (_, _, start, end) = regions::bounds(&p.region_edits[0]);
    assert_eq!(
        spans,
        [view.start as u64, view.end as u64, start as u64, end as u64]
    );
}
