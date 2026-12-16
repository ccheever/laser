use super::*;
use std::{cell::RefCell, collections::BTreeSet};
mod exact_plan {
    #[derive(Clone, Copy, PartialEq)]
    pub struct SlotsId(pub u32);
    pub struct NodesId(pub u32);
}
#[derive(Clone, Copy)]
struct Id(u32);
enum PropId {
    NavigationKey,
    Href,
}
struct Props;
impl Props {
    fn str(&self, _: PropId) -> Option<&str> {
        Some("key")
    }
}
struct Node {
    props: Props,
    handlers: Vec<u32>,
}
#[derive(PartialEq)]
enum EventKind {
    Navigate,
    Other,
}
struct Handler {
    event: EventKind,
    action: u32,
}
struct Action {
    body: u32,
    name: usize,
}
struct Slot {
    name: usize,
}
struct Resource {
    gate: Vec<bool>,
    name: usize,
}
struct Arg {
    expr: bool,
}
#[derive(Default)]
struct Plan {
    width: bool,
    navigation: bool,
    resources: Vec<Resource>,
    slots: Vec<Slot>,
    router: Option<exact_plan::SlotsId>,
    failed: bool,
    sent: bool,
    commanded: bool,
    after: Vec<Value>,
    trace: RefCell<Vec<(u32, u32, u32)>>,
}
impl Plan {
    fn node(&self, id: exact_plan::NodesId) -> Node {
        Node {
            props: Props,
            handlers: vec![id.0],
        }
    }
    fn handler(&self, id: &u32) -> Handler {
        Handler {
            event: EventKind::Navigate,
            action: *id,
        }
    }
    fn action(&self, i: u32) -> Action {
        Action { body: i, name: 0 }
    }
    fn code(&self, i: u32) -> u32 {
        self.trace.borrow_mut().push((1, i, 0));
        i
    }
    fn arg(&self, v: &bool) -> Arg {
        Arg { expr: *v }
    }
    fn str(&self, i: usize) -> &str {
        ["0", "1", "2", "3", "4"][i]
    }
    fn evaluation_router(&self) -> Result<Option<Box<()>>, ()> {
        Ok(None)
    }
}
struct Runner(bool);
impl Runner {
    fn view_site(&self, _: usize) -> Option<Id> {
        Some(Id(0))
    }
    fn inactive(&self, _: usize) -> bool {
        self.0
    }
    fn eval_root(&self, x: bool) -> Result<Value, ()> {
        Ok(Value::Bool(x))
    }
}
mod routes {
    pub mod split {
        pub(crate) fn width(p: &super::super::Plan, _: usize) -> Option<usize> {
            p.width.then_some(1)
        }
    }
}
mod snapshot {
    use super::*;
    pub(super) fn navigation(p: &Plan, _: Id, _: bool) -> bool {
        p.navigation
    }
}
fn node_location(_: Id, _: (), _: ()) {}
enum Opcode {
    LoadSlot,
}
mod active {
    use super::*;
    pub(super) fn access(_: &Plan, c: &[u32], _: Opcode) -> Vec<u32> {
        c.to_vec()
    }
}
#[derive(Clone, PartialEq)]
enum Value {
    Bool(bool),
    Param(String),
}
impl Value {
    fn str(v: &str) -> Self {
        Self::Param(v.into())
    }
}
struct NavigateProbe<'a> {
    plan: &'a Plan,
    routes: Option<&'a ()>,
    slots: Vec<Value>,
    param: Value,
    sent: bool,
    commanded: bool,
}
enum LinkEffect {
    Request,
    Command,
}
enum Reason {
    Handler { location: (), action: String },
    PendingRequest { resource: Option<String> },
    MissingOwner { node: u32 },
    BootFailed,
    LinkFailed { target: String },
    LinkEffect { target: String, effect: LinkEffect },
    LinkSlotWrite { target: String, slot: String },
}
enum Proof {
    Static,
    Refused(Reason),
}
fn lower_eval(i: u32) -> Result<u32, ()> {
    Ok(i)
}
fn eval_run(i: &u32, p: &Plan, probe: &mut NavigateProbe) -> Result<(), ()> {
    let Value::Param(target) = &probe.param else {
        unreachable!()
    };
    p.trace.borrow_mut().push((2, *i, target.parse().unwrap()));
    probe.sent = p.sent;
    probe.commanded = p.commanded;
    probe.slots = p.after.clone();
    if p.failed {
        Err(())
    } else {
        Ok(())
    }
}
include!(env!("PROBE_SOURCE"));
pub(super) fn exercise(counts: &mut Counts) {
    for mask in 0..1024 {
        let [a, b, c, d, ..] = bits(mask);
        let flags = bits(mask).map(u8::from);
        let mut p = Plan {
            width: c,
            navigation: b,
            slots: vec![Slot { name: 0 }],
            ..Default::default()
        };
        let runner = Runner(d);
        let node = p.node(exact_plan::NodesId(0));
        check!(
            counts,
            web_pages_visible(a, b, c, d),
            visibility(&p, &runner, &node, b.then(|| "key".into()), a)
        );
        let mut owners = BTreeSet::new();
        let handler = Handler {
            event: if a {
                EventKind::Navigate
            } else {
                EventKind::Other
            },
            action: 0,
        };
        let result = handle(&p, &handler, Id(0), &node, &mut owners);
        check!(
            counts,
            web_pages_handler(a, b),
            match result {
                Proof::Static => owners.len() as u32,
                Proof::Refused(Reason::Handler { .. }) => 2,
                _ => unreachable!(),
            }
        );
        let reads = [3, 1, 0, 2];
        let persisted = (0..8).filter(|&i| flags[i as usize] != 0).collect();
        check!(
            counts,
            web_pages_affected(&reads, &flags[..8]),
            affected(&p, &reads, &persisted).map_or(-1, i64::from)
        );
        p.resources = [0..3, 3..5, 5..8]
            .into_iter()
            .enumerate()
            .map(|(i, r)| Resource {
                name: i,
                gate: bits(mask)[r].to_vec(),
            })
            .collect();
        p.slots = (0..5).map(|i| Slot { name: i }).collect();
        let first = match pending(&p, &runner) {
            Proof::Static => -1,
            Proof::Refused(Reason::PendingRequest { resource: Some(s) }) => s.parse().unwrap(),
            _ => unreachable!(),
        };
        check!(counts, web_pages_pending(&[3, 5, 8], &flags[..8]), first);
        let router = mask % 6;
        p.router = (router < 5).then_some(exact_plan::SlotsId(router));
        p.failed = a;
        p.sent = b;
        p.commanded = c;
        p.after = bits(mask)[3..8].iter().copied().map(Value::Bool).collect();
        let effect = match navigate(
            &p,
            BTreeSet::from([0]),
            BTreeSet::from(["0".into()]),
            vec![Value::Bool(false); 5],
        ) {
            Proof::Static => 0,
            Proof::Refused(Reason::LinkFailed { .. }) => -1,
            Proof::Refused(Reason::LinkEffect {
                effect: LinkEffect::Request,
                ..
            }) => -2,
            Proof::Refused(Reason::LinkEffect {
                effect: LinkEffect::Command,
                ..
            }) => -3,
            Proof::Refused(Reason::LinkSlotWrite { slot, .. }) => slot.parse::<i64>().unwrap() + 1,
            _ => unreachable!(),
        };
        check!(
            counts,
            web_pages_probe(a, b, c, &flags[3..8], router),
            effect
        );
    }
    for owners in [vec![], vec![1], vec![0, 1, 0, 1], vec![0, 0]] {
        for count in 0..4 {
            let p = Plan::default();
            let selected = (0..owners.len() as u32)
                .filter(|&i| owners[i as usize] != 0)
                .collect();
            assert!(matches!(
                navigate(
                    &p,
                    selected,
                    (0..count).map(|i| i.to_string()).collect(),
                    vec![]
                ),
                Proof::Static
            ));
            let mut cursor = [0; 3];
            for (op, i, j) in p.trace.into_inner() {
                let [done, owner, id] = cursor;
                check!(
                    counts,
                    web_pages_navigate(&owners, count, done, owner, id, &mut cursor),
                    op as i32
                );
                assert_eq!(cursor, [op, i, j]);
            }
            let [done, owner, id] = cursor;
            check!(
                counts,
                web_pages_navigate(&owners, count, done, owner, id, &mut cursor),
                0
            );
        }
    }
}
