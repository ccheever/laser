use super::*;
use std::collections::BTreeSet;
mod exact_plan {
    #[derive(Clone, Copy, Default)]
    pub struct Code {
        pub len: u32,
        pub slot: u32,
        pub external: bool,
        pub ok: bool,
    }
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub struct NodesId(pub u32);
    #[derive(Clone, Copy, PartialEq, Eq)]
    pub struct SlotsId(pub u32);
}
use exact_plan::{Code, NodesId, SlotsId};
struct Slot {
    init: Code,
    persist: bool,
    owner: Option<()>,
}
struct Action {
    writes: Vec<u32>,
    body: Code,
}
struct Mutation {
    slot: SlotsId,
    then: Option<SlotsId>,
}
struct Timer {
    gate: Code,
    key: Code,
    change: bool,
    action: SlotsId,
    interval_ms: u32,
    name: &'static str,
}
#[derive(PartialEq)]
enum EventKind {
    Navigate,
    Other,
}
struct Handler {
    event: EventKind,
    action: SlotsId,
}
struct Seq {
    ended: Option<SlotsId>,
}
struct Node {
    handlers: Vec<u32>,
}
struct Write {
    slot: SlotsId,
}
#[derive(Default)]
struct Plan {
    slots: Vec<Slot>,
    router: Option<SlotsId>,
    actions: Vec<Action>,
    mutations: Vec<Mutation>,
    timers: Vec<Timer>,
    module_events: Vec<Handler>,
    tools: Vec<Handler>,
    sequences: Vec<Seq>,
    handlers: Vec<Handler>,
}
impl Plan {
    fn node(&self, _: NodesId) -> Node {
        Node { handlers: vec![0] }
    }
    fn handler(&self, i: &u32) -> &Handler {
        &self.handlers[*i as usize]
    }
    fn write(&self, w: &u32) -> Write {
        Write { slot: SlotsId(*w) }
    }
    fn str(&self, s: &'static str) -> &'static str {
        s
    }
}
#[derive(PartialEq)]
enum Opcode {
    LoadSlot,
    Send,
}
struct Ins {
    op: Opcode,
    args: Vec<u32>,
}
mod active {
    use super::*;
    pub(super) fn access(_: &Plan, c: Code, _: Opcode) -> Vec<u32> {
        vec![c.slot; c.len as usize]
    }
    pub(super) fn walk(_: &Plan, _: Vec<Code>) -> Vec<Ins> {
        vec![]
    }
}
mod url_inputs {
    use super::*;
    pub(super) fn reads(_: &Plan, _: Code, _: bool) -> Option<()> {
        None
    }
}
fn first_resource_read(_: &Plan, c: Code) -> Option<()> {
    c.external.then_some(())
}
fn first_mutation_read(_: &Plan, _: Code) -> Option<()> {
    None
}
struct DevStyleSnapshot;
enum Value {
    Bool(bool),
}
impl DevStyleSnapshot {
    fn eval_root(&self, c: Code) -> Result<Value, ()> {
        Ok(Value::Bool(c.ok))
    }
}
include!(env!("GRAPH_SOURCE"));
pub(super) fn exercise(counts: &mut Counts) {
    for mask in 0..1024 {
        let [a, b, c, d, e, f, g, h, j, ..] = bits(mask);
        let flags = bits(mask).map(u8::from);
        let mut p = Plan::default();
        let mut edges = vec![];
        for i in 0..5 {
            let src = (i + 4) % 5;
            let read = bits(mask)[i + 5];
            if read {
                edges.extend([src as u32, i as u32]);
            }
            p.slots.push(Slot {
                persist: bits(mask)[i],
                owner: None,
                init: Code {
                    len: read as u32,
                    slot: src as u32,
                    ..Default::default()
                },
            });
        }
        let active = persist_tainted_slots(&p);
        let mut marks = flags[..5].to_vec();
        check!(counts, web_pages_closure(&edges, &mut marks), true);
        for i in 0..5 {
            assert_eq!(marks[i], active.contains(&(i as u32)) as u8);
        }
        let due = [5, 3, 3, 0];
        p.timers = (0..4)
            .map(|i| Timer {
                interval_ms: due[i],
                name: ["0", "1", "2", "3"][i],
                gate: Code {
                    len: 1,
                    ok: flags[4 + i] != 0,
                    ..Default::default()
                },
                change: flags[i] != 0,
                key: Code::default(),
                action: SlotsId(0),
            })
            .collect();
        let timer = active_timer_task(&p, &DevStyleSnapshot)
            .flatten()
            .map_or(-1, |s| s.parse::<i64>().unwrap());
        check!(
            counts,
            web_pages_timer(&due, &flags[..4], &flags[4..8]),
            timer
        );
        let seeds = [0, a as u32];
        let edges = [2, 0, 3, 1];
        let timers = [1, b as u32 + 2 * c as u32, d as u32, 0, 1, e as u32, 1, 1];
        let slots = [f as u8 + 8 * g as u8, h as u8 + 8 * (j && !g) as u8];
        p.router = if g {
            Some(SlotsId(0))
        } else {
            j.then_some(SlotsId(1))
        };
        p.slots = [f, h]
            .into_iter()
            .map(|persist| Slot {
                init: Code::default(),
                persist,
                owner: None,
            })
            .collect();
        p.handlers = vec![Handler {
            event: if a {
                EventKind::Navigate
            } else {
                EventKind::Other
            },
            action: SlotsId(0),
        }];
        p.actions = (0..2)
            .map(|i| Action {
                writes: vec![i],
                body: Code::default(),
            })
            .collect();
        p.timers = vec![Timer {
            gate: Code {
                len: (!b) as u32,
                external: d,
                ..Code::default()
            },
            key: Code {
                len: 1,
                slot: 1,
                external: e,
                ..Code::default()
            },
            change: c,
            action: SlotsId(1),
            interval_ms: 0,
            name: "t",
        }];
        let reached = post_boot_written_slots(
            &p,
            &BTreeSet::from([NodesId(0)]),
            &persist_tainted_slots(&p),
        );
        let mut actual = [99; 4];
        check!(
            counts,
            web_pages_written(&seeds, &edges, &timers, &[0, 1], &slots, &mut actual),
            true
        );
        for i in 0..2 {
            assert_eq!(actual[i], reached.contains(&(i as u32)) as u8);
        }
    }
}
