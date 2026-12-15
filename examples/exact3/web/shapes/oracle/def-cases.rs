// The predicates included below are extracted from component_factories.rs.
// Stand-ins return plan facts only, including absent ids and missing frames.
use super::{observe, Printer};
#[derive(Clone, Copy, PartialEq)]
struct ComponentDefsId(u32);
struct Slot {
    def: ComponentDefsId,
}
struct Scope {
    instances: bool,
    component_def: Option<()>,
}
struct Range {
    len: u32,
}
struct Def {
    props: Range,
    slots: Range,
    action_props: Range,
}
struct Plan {
    component_slots: Vec<Slot>,
    derives: Vec<Derive>,
}
struct Derive {
    ty: usize,
}
struct Ty {
    kind: TypeKind,
}
#[derive(PartialEq)]
enum TypeKind {
    Number,
    Other,
}
impl Plan {
    fn type_(&self, i: usize) -> Ty {
        Ty {
            kind: if i == 0 {
                TypeKind::Number
            } else {
                TypeKind::Other
            },
        }
    }
}
#[derive(PartialEq)]
enum Opcode {
    LoadDerive,
    Other,
}
struct Op {
    op: Opcode,
    args: [u32; 1],
}
enum Disposition {
    Print(Printer),
    Skip,
}
fn disposition(i: u32) -> Disposition {
    match i {
        1 => Disposition::Print(Printer::Px),
        2 => Disposition::Print(Printer::Length),
        3 => Disposition::Print(Printer::Percent),
        4 => Disposition::Print(Printer::Number),
        5 => Disposition::Print(Printer::Other),
        _ => Disposition::Skip,
    }
}
fn gate(scope: &Scope, style: Option<u32>, numeric: Option<()>) -> Result<Option<()>, String> {
    include!("gate.rs")
}
fn reads(plan: &Plan, ops: &[Op]) -> Result<Option<()>, String> {
    include!("reads.rs")
}
include!("has.rs");
pub fn run() {
    schedule();
    for (id, slots) in [(0, vec![]), (0, vec![0]), (0, vec![1]), (5, vec![5,9]), (5, vec![9,5])] {
        let def_id = ComponentDefsId(id);
        let plan = &Plan {
            component_slots: slots.iter().map(|&x| Slot { def: ComponentDefsId(x) }).collect(),
            derives: vec![Derive { ty: 0 }, Derive { ty: 1 }],
        };
        let scope = &Scope { instances: false, component_def: Some(()) };
        let def = Def { props: Range { len: (id!=0) as u32 }, action_props: Range { len: 0 }, slots: Range { len: 0 } };
        let df: Option<&Def> = None;
        let (p,f,s,i) = include!("flags.rs");
        let mut facts=vec![id,0,def.props.len,0,0,0];
        facts.extend(slots);
        observe::record(24,&facts,&[],&format!("D{}{}{}{}",p as u8,f as u8,s as u8,i as u8));
        for flags in [vec![],vec![0],vec![1],vec![1,0],vec![0,1]] {
            let ops: Vec<_> = flags.iter().map(|&flag| Op { op: Opcode::LoadDerive, args: [1-flag] }).collect();
            let mut args=vec![1,1,0];
            args.extend(flags);
            let value=if gate(scope,Some(1),None).unwrap().is_some() && reads(plan,&ops).unwrap().is_some() {
                super::style(Printer::Px,"left","x")
            } else { String::new() };
            observe::record(20,&args,&["left","x"],&value);
        }
    }
    for mask in 0..128 {
        let def_id = ComponentDefsId(7);
        let slots = if mask & 1 != 0 {
            vec![8, 7]
        } else if mask & 2 != 0 {
            vec![0, 9]
        } else {
            vec![]
        };
        let plan = &Plan {
            component_slots: slots
                .iter()
                .map(|&x| Slot {
                    def: ComponentDefsId(x),
                })
                .collect(),
            derives: vec![Derive { ty: 1 }, Derive { ty: 0 }],
        };
        let scope = &Scope {
            instances: mask & 4 != 0,
            component_def: (mask & 8 != 0).then_some(()),
        };
        let def = Def {
            props: Range { len: mask & 8 },
            action_props: Range { len: mask & 16 },
            slots: Range { len: mask & 32 },
        };
        let df = (mask & 48 != 0).then_some(&def);
        let (p, f, s, i) = include!("flags.rs");
        let seen = mask & 64 != 0;
        let mut facts = vec![
            7,
            seen as u32,
            def.props.len,
            def.action_props.len,
            scope.instances as u32,
            def.slots.len,
        ];
        facts.extend(slots);
        observe::record(
            24,
            &facts,
            &[],
            &format!(
                "{}{}{}{}{}",
                if seen { 'H' } else { 'D' },
                p as u8,
                f as u8,
                s as u8,
                i as u8
            ),
        );
        for mode in 0..6 {
            let first = gate(
                scope,
                (mode > 0).then_some(mode),
                (mask & 1 != 0).then_some(()),
            )
            .unwrap();
            let mut a = vec![scope.component_def.is_some() as u32, mode, mask & 1, 0];
            observe::record(25, &a, &[], if first.is_some() { "I" } else { "N" });
            if first.is_some() {
                a[3] = 1;
                let mut ops = vec![];
                for k in [0, 1, 2] {
                    if mask & (2 << k) == 0 {
                        continue;
                    }
                    let load = mask & 16 != 0;
                    ops.push(Op {
                        op: if load {
                            Opcode::LoadDerive
                        } else {
                            Opcode::Other
                        },
                        args: [k],
                    });
                    a.push((load && k == 1) as u32);
                }
                let result = reads(plan, &ops).unwrap();
                observe::record(25, &a, &[], if result.is_some() { "L" } else { "N" });
            }
        }
    }
}

#[allow(unused_variables)]
fn schedule() {
    struct Use {
        args: Vec<u8>,
        curried: Vec<u8>,
    }
    struct F {
        slot_arm: Option<u32>,
        action_args: Vec<u8>,
    }
    struct Layout {
        flat: bool,
    }
    for n in 0..4 {
        let u = Use {
            args: vec![0; n],
            curried: vec![1; n],
        };
        let ua = &u;
        for mask in 0..32 {
            let frame = F {
                slot_arm: (mask & 8 != 0).then_some(1),
                action_args: vec![1; 3 - n],
            };
            let has_props = mask & 1 != 0;
            let has_actions = mask & 2 != 0;
            let has_slot = mask & 4 != 0;
            let uf = Some(&frame);
            let scope = Layout {
                flat: mask & 16 != 0,
            };
            let mut log = String::from("N");
            include!("schedule.rs");
            observe::record(
                28,
                &[
                    0,
                    has_props as u32,
                    n as u32,
                    has_actions as u32,
                    (3 - n) as u32,
                    has_slot as u32,
                    frame.slot_arm.is_some() as u32,
                    scope.flat as u32,
                ],
                &[],
                &log,
            );
            let mut log = String::from("N");
            let forwarded = has_props.then_some((1, 1));
            include!("ordered.rs");
            observe::record(
                28,
                &[1, n as u32, has_props as u32, 0, 0, 0, 0, 0],
                &[],
                &log,
            );
        }
    }
}
