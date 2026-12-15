// Run the stock predicates over deliberately conflicting immutable facts.
// The oracle supplies dependency responses, never the policy under test.
#![allow(dead_code)]
extern crate self as exact_plan;
mod observe;
#[derive(PartialEq, Clone, Copy)]
enum BindingKind {
    Prop,
    Other,
}
#[derive(PartialEq, Clone, Copy)]
enum PropId {
    Markup,
    Text,
}
#[derive(Clone, Copy)]
struct BindingsRow {
    kind: BindingKind,
    id: u16,
    expr: Code,
}
type NodesId = u32;
type Code = u32;
struct Plan {
    rows: Vec<BindingsRow>,
    read: String,
    fixed: Option<Option<String>>,
}
struct Node {
    bindings: Vec<usize>,
}
impl Plan {
    fn binding(&self, i: &usize) -> BindingsRow {
        self.rows[*i]
    }
    fn node(&self, _: NodesId) -> Node {
        Node {
            bindings: (0..self.rows.len()).collect(),
        }
    }
}
enum Expr {
    Text(String),
    Other,
}
mod lowering {
    use super::*;
    pub struct Body {
        pub value: Expr,
    }
    pub fn lower(p: &Plan, c: Code) -> Result<Body, String> {
        if c == 2 {
            return Err("not lowered".into());
        }
        Ok(Body {
            value: if c == 1 {
                Expr::Text(p.read.clone())
            } else {
                Expr::Other
            },
        })
    }
}
mod bindings {
    use super::*;
    pub struct Value(Option<String>);
    impl Value {
        pub fn as_str(&self) -> Option<&str> {
            self.0.as_deref()
        }
    }
    pub fn fixed_value(p: &Plan, _: Code) -> Option<Value> {
        p.fixed.clone().map(Value)
    }
}
include!("picker.rs");

#[derive(PartialEq)]
enum EventKind {
    Hover,
    Press,
}
struct Handler {
    event: EventKind,
    args: Args,
}
struct Args {
    len: u32,
}
fn action(handler: Handler, body: &str, mode_arg: &str) -> String {
    include!("action.rs")
}

fn main() {
    keep_cases();
    metrics();
    group_checks();
    scope_checks();
    for n in [0, 1, 7, 12] {
        for hover in [true, false] {
            let handler = Handler {
                event: if hover {
                    EventKind::Hover
                } else {
                    EventKind::Press
                },
                args: Args { len: n },
            };
            observe::record(
                57,
                &[n, hover as u32],
                &["go()", "mode"],
                &action(handler, "go()", "mode"),
            );
        }
    }
    let mut p = Plan {
        rows: vec![],
        read: "δ".into(),
        fixed: None,
    };
    for kind in 0..3 {
        for (i, fixed) in [None, Some(Some("fixed".to_owned())), Some(None)]
            .into_iter()
            .enumerate()
        {
            p.fixed = fixed;
            let reply = match fixed_text(&p, kind) {
                Ok(Some(s)) => format!("T{s}"),
                Ok(None) => String::from("N"),
                Err(e) => format!("E{e}"),
            };
            observe::record(
                32,
                &[kind, i as u32],
                &[
                    if kind == 1 {
                        "δ"
                    } else if kind == 2 {
                        "not lowered"
                    } else {
                        ""
                    },
                    if i == 1 { "fixed" } else { "" },
                ],
                &reply,
            );
        }
    }
    for reader in ["markdown", "MarkDown", "markdownX", ""] {
        p.read = reader.into();
        for layout in ["", "m", "t", "om", "ottm", "otmmt", "mttm", "tmm", "ot"] {
            let mut args = vec![0, 0, 0, 1];
            p.rows.clear();
            for (i, k) in layout.chars().enumerate() {
                let kind = if k == 'o' {
                    BindingKind::Other
                } else {
                    BindingKind::Prop
                };
                let id = (k == 't') as u16;
                args.extend([kind as u32, id as u32]);
                p.rows.push(BindingsRow {
                    kind,
                    id,
                    expr: if k == 'm' { 1 } else { 100 + i as u32 },
                });
            }
            let found = layout.find('m').map(|i| i.to_string()).unwrap_or_default();
            observe::record(31, &args, &[""], &found);
            if found.is_empty() {
                assert!(text_binding(&p, 0).unwrap().is_none());
                continue;
            }
            args[0] = 1;
            let result = match text_binding(&p, 0) {
                Err(e) => format!("E{e}"),
                Ok(Some(r)) => (r.expr - 100).to_string(),
                Ok(None) => unreachable!(),
            };
            observe::record(31, &args, &[reader], &result);
        }
    }
}

use std::collections::BTreeMap;
#[derive(Default)]
struct Shapes {
    sites: BTreeMap<usize, Site>,
    groups: Vec<Vec<usize>>,
}
struct Site {
    level: usize,
    group: usize,
    first: bool,
    fast: bool,
    stringify: bool,
}
#[derive(PartialEq)]
struct Key {
    properties: &'static str,
    stringify: bool,
    action: u32,
    fast: bool,
}
struct Column {
    nodes: [usize; 3],
    key: Key,
    record: usize,
}
mod active {
    pub mod events {
        include!("replace.rs");
    }
}
include!("hooks.rs");

fn group_checks() {
    for (text, rows) in [
        ("x", vec![]),
        ("x", vec![("x", "")]),
        ("xy", vec![("x", "zz"), ("z", "y")]),
        ("xxy", vec![("xy", "abc"), ("abc", "d")]),
        ("a", vec![("b", "x")]),
        ("λλλ", vec![("λλ", "!")]),
        ("xyz", vec![("y", "xxy"), ("xxy", "z"), ("zz", "")]),
    ] {
        let mut fields = vec![text];
        for &(a, b) in &rows {
            fields.extend([a, b]);
        }
        let result = match hooks(text.into(), &rows) {
            Ok(x) => format!("O{x}"),
            Err(e) => format!("E{e}"),
        };
        observe::record(50, &[], &fields, &result);
    }
    for test in 0..17 {
        let mut out = Shapes::default();
        let mut siblings: BTreeMap<_, Vec<(u32, Column)>> = BTreeMap::new();
        let mut args = vec![1];
        let mut fields = vec![];
        for (i, mut order) in [3, 2, 0, 1, 7, 6, 5, 4].into_iter().enumerate() {
            let mut parent = 0;
            let mut arm = 0;
            let mut in_list = false;
            let mut key = Key {
                properties: "α",
                stringify: false,
                action: 3,
                fast: false,
            };
            if i % 3 == 0 {
                match test {
                    1 => parent = 1,
                    2 => arm = 1,
                    3 => order = 5,
                    4 => in_list = true,
                    5 => key.stringify = true,
                    6 => key.action = 4,
                    7 => key.fast = true,
                    8 => key.properties = "β",
                    9 => key.properties = "αβ",
                    10 => {
                        parent = 2;
                        arm = 1;
                    }
                    11 => order += 10,
                    12 => order = 0,
                    13 => parent = 2,
                    _ => (),
                }
            }
            if test == 14 || test == 15 {
                key.stringify = true;
                key.fast = test == 15;
            }
            if test == 13 && i % 3 != 0 {
                arm = 2;
            }
            args.extend([
                parent,
                arm,
                order,
                in_list as u32,
                key.stringify as u32,
                key.action,
                key.fast as u32,
            ]);
            fields.push(key.properties);
            if !in_list {
                siblings.entry((parent, arm)).or_default().push((
                    order,
                    Column {
                        nodes: [i * 3, i * 3 + 1, if test==16 {0} else {i * 3 + 2}],
                        record: i,
                        key,
                    },
                ));
            }
        }
        include!("runs.rs");
        let mut result = String::new();
        for group in out.groups {
            let row = group
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(",");
            result.push_str(&row);
            result.push(';');
        }
        observe::record(51, &args, &fields, &result);
        for i in 0..8 { args.extend([i*3,i*3+1,if test==16 {0} else {i*3+2}]); }
        result.push('|');
        for (id,s) in out.sites {
            let flags=s.first as u32 + 2*s.fast as u32 + 4*s.stringify as u32;
            result.push_str(&format!("{id},{},{},{flags};",s.level,s.group));
        }
        observe::record(62, &args, &fields, &result);
    }
}

mod expr {
    use super::*;
    pub struct Scope {
        pub component_def: Option<(u32, u32, u32, u32)>,
        pub component_def_has_actions: bool,
        pub component_def_has_slot: bool,
        pub flat: bool,
    }
    impl Scope {
        pub fn values(&self, _: &Plan) -> Vec<String> {
            vec!["lhs".into(), "rhs".into()]
        }
    }
    pub fn indexed(plan: &Plan) -> bool {
        plan.read.contains('i')
    }
}
mod routes {
    use super::*;
    pub fn joined(plan: &Plan) -> bool {
        plan.read.contains('j')
    }
}
include!("env.rs");

fn scope_checks() {
    for mask in 0..64 {
        let mut flags = [0u32; 6];
        for (i, v) in flags.iter_mut().enumerate() {
            *v = (mask >> i) & 1;
        }
        let [def, count, actions, slot, joined, indexed] = flags;
        let s = expr::Scope {
            component_def: (def != 0).then_some((0, 0, count, 0)),
            component_def_has_actions: actions != 0,
            component_def_has_slot: slot != 0,
            flat: mask % 2 == 0,
        };
        let p = Plan {
            rows: vec![],
            read: format!(
                "{}{}",
                if joined == 1 { "j" } else { "" },
                if indexed == 1 { "i" } else { "" }
            ),
            fixed: None,
        };
        let env = environment(&p, &s);
        let data = env
            .iter()
            .map(|s| format!("{:010}{s}", s.len()))
            .collect::<String>();
        observe::record(53, &flags, &["lhs", "rhs"], &data);
        let mut fields = vec!["first"];
        fields.extend(env.iter().map(String::as_str));
        observe::record(
            54,
            &[s.flat as u32, 1],
            &fields,
            &inputs(&p, &s, vec!["first".into()]),
        );
    }
    for stringify in [false, true] {
        for dev in [false, true] {
            let site = Site {
                level: 2,
                group: 1,
                first: false,
                fast: false,
                stringify,
            };
            let body = include!("site.rs");
            observe::record(
                59,
                &[stringify as u32, dev as u32],
                &[],
                &format!("(s,k,env){{{body}}}"),
            );
        }
    }
}

// Use the Rust display expressions at the two CSS sinks in markup.rs.
fn metrics() {
    let mut state = 40731u32;
    let mut cases = vec![
        0, 1, 0x3f7fffff, 0x3f800000, 0x3f800001, 0x80000000, 0xbf800000, 0x7f7fffff, 0x7f800000,
        0xff800000, 0x7fc00001, 0x80000001,
    ];
    for n in [0.5f32, 1.2, 1.5, 2.0, 20.0, 40.0] {
        cases.push(n.to_bits())
    }
    for _ in 0..48 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push(state);
    }
    for (bits,offset) in cases.iter().map(|&b|(b,b)).chain([
        (0x3f800000,0x7f800001),(0x3f800000,0x40800000),(0x3f99999a,0),
        (0xbf800000,0x41700000),(0x3f800000,0),(0x00000000,0x3f800000)
    ]) {
        let scale = f32::from_bits(bits);
        let indent = f32::from_bits(offset);
        let style = if scale != 1.0 {
            format!("font-size:{scale}em;")
        } else {
            String::new()
        };
        let block = if indent > 0.0 {
            format!("display:block;padding-left:{indent}px;")
        } else {
            String::new()
        };
        let value = format!(
            "{},{}",
            style
                .trim_start_matches("font-size:")
                .trim_end_matches("em;"),
            block
                .trim_start_matches("display:block;padding-left:")
                .trim_end_matches("px;")
        );
        observe::record(33, &[bits, offset], &[], &value);
    }
}
