// The original methods only read these Sites columns. Both modules below
// borrow the same data, including invalid parents and missing owner rows.
// The Plan and Declared rows are the shipping types.
use contract_lower::Declared;
use exact_plan::*;
use std::hint::black_box;
use std::time::Instant;

#[derive(Clone)]
struct Instance {
    component: String,
    parent: Option<u32>,
}
#[derive(Clone)]
struct Node {
    instance: u32,
}
#[derive(Default, Clone)]
struct Sites {
    instances: Vec<Instance>,
    nodes: Vec<Node>,
    slots: Vec<Declared>,
    actions: Vec<Declared>,
    derives: Vec<Declared>,
    regions: Vec<u32>,
}
mod stock {
    pub struct SourceMap {
        pub sites: std::sync::Arc<super::Sites>,
    }
    include!(concat!(env!("LOC_WORK"), "/stock_method.rs"));
}
mod mixed {
    pub struct SourceMap {
        pub sites: std::sync::Arc<super::Sites>,
    }
    mod method {
        use crate::k as cli_k;
        include!("adapter/component_costs.rs");
    }
}
mod capacity {
    include!("adapter/capacity.rs");
}
struct Random(u64);
impl Random {
    fn draw(&mut self, n: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as u32 % n
    }
    fn owner(&mut self, n: u32) -> Declared {
        Declared {
            name: String::new(),
            span: Default::default(),
            instance: self.draw(n),
            component: None,
        }
    }
    fn code(&mut self) -> Code {
        let offset = match self.draw(6) {
            0 => u32::MAX,
            1..=3 => 1,
            _ => self.draw(18),
        };
        let len = match self.draw(16) {
            0 => u32::MAX,
            1 => 0,
            2..=4 => 2,
            5..=7 => 3,
            _ => self.draw(9),
        };
        Code { offset, len }
    }
    fn args(&mut self) -> ArgsRange {
        ArgsRange {
            start: self.draw(4),
            len: self.draw(4),
        }
    }
}
fn slot(init: Code) -> SlotsRow {
    SlotsRow {
        name: StrId(0),
        ty: TypesId(0),
        init,
        owner: None,
        late: false,
        persist: false,
    }
}
fn sample(r: &mut Random) -> (Sites, Plan) {
    let mut s = Sites::default();
    let mut p = Plan::default();
    let names = [
        "a", "ab", "ba", "", "é", "a", "😀", "\0", "A", "Root", "e", "zz", "b",
    ];
    let count = r.draw(10) + 1;
    for i in 0..count {
        let parent = match r.draw(8) {
            0 => None,
            1 => Some(u32::MAX),
            2 => Some(5),
            _ => Some(r.draw(i.max(1))),
        };
        s.instances.push(Instance {
            component: names[r.draw(names.len() as u32) as usize].into(),
            parent,
        });
    }
    p.code.to_mut().resize(r.draw(180) as usize, 0);
    let name = StrId(0);
    let ty = TypesId(0);
    for _ in 0..6 {
        p.args.push(ArgsRow { expr: r.code() });
        p.bindings.to_mut().push(BindingsRow {
            kind: BindingKind::Prop,
            id: 0,
            expr: r.code(),
            written: true,
        });
        p.handlers.push(HandlersRow {
            event: EventKind::Press,
            action: ActionsId(0),
            args: r.args(),
        });
        p.surface_args.push(SurfaceArgsRow {
            name,
            expr: r.code(),
        });
    }
    let nodes = 1 + r.draw(4);
    for i in 0..nodes {
        s.nodes.push(Node {
            instance: r.draw(count),
        });
        p.surfaces.push(SurfacesRow {
            mode: SurfaceArgsMode::Named,
            name,
            args: SurfaceArgsRange {
                start: r.draw(4),
                len: r.draw(4),
            },
        });
        p.nodes.to_mut().push(NodesRow {
            node_type: 0,
            parent: None,
            arm: None,
            order: i,
            bindings: BindingsRange {
                start: r.draw(4),
                len: r.draw(4),
            },
            handlers: HandlersRange {
                start: r.draw(4),
                len: r.draw(4),
            },
            surface: (r.draw(3) != 0).then_some(SurfacesId(i)),
        });
        if r.draw(3) != 0 {
            p.looks.push(LooksRow {
                node: NodesId(r.draw(nodes)),
                state: 0,
                bindings: BindingsRange {
                    start: r.draw(4),
                    len: r.draw(4),
                },
            });
        }
    }
    for _ in 0..r.draw(5) {
        s.slots.push(r.owner(count));
        p.slots.push(slot(r.code()));
    }
    for _ in 0..r.draw(5) {
        s.actions.push(r.owner(count));
        p.actions.push(ActionsRow {
            name,
            params: ParamsRange { start: 0, len: 0 },
            writes: WritesRange { start: 0, len: 0 },
            body: r.code(),
        });
    }
    for _ in 0..r.draw(5) {
        s.derives.push(r.owner(count));
        p.derives.push(DerivesRow {
            name,
            ty,
            body: r.code(),
            owner: None,
            unsettled: false,
        });
    }
    for col in [&mut s.slots, &mut s.actions, &mut s.derives] {
        col.truncate(r.draw(col.len() as u32 + 1) as usize);
    }
    for i in 0..r.draw(4) {
        s.regions.push(r.draw(count));
        p.regions.push(RegionsRow {
            kind: RegionKind::When,
            parent: None,
            arm: None,
            order: i,
            subject: r.code(),
            key: r.code(),
            arms: ArmsRange { start: 0, len: 0 },
        });
    }
    let empty = Bytes { offset: 0, len: 0 };
    for _ in 0..r.draw(3) {
        p.resources.push(ResourcesRow {
            name,
            source: name,
            args: r.args(),
            context: 0,
            ty,
            initial: empty,
            initial_args: empty,
            reader: false,
            placeholder: None,
            placeholder_value: empty,
            each: r.args(),
            transient: false,
            keep: false,
            gate: r.args(),
        });
    }
    (s, p)
}

fn compare(s: &Sites, p: &Plan, i: u32) {
    let expected = stock::SourceMap {
        sites: s.clone().into(),
    }
    .component_code_costs(p);
    assert_eq!(
        mixed::SourceMap {
            sites: s.clone().into()
        }
        .component_code_costs(p),
        expected,
        "case {i}"
    );
}

pub fn run(n: u32) -> String {
    use capacity::*;
    assert_eq!(loc_grow(0), 1);
    assert_eq!(loc_grow(1 << 30), 1 << 31);
    assert_eq!(loc_grow(1 << 31), u32::MAX as usize);
    assert_eq!(loc_capacity(usize::MAX), u32::MAX as usize);
    let seed = 0x629abc912fa7d115u64;
    let mut r = Random(seed);
    let mut p = Plan::default();
    p.code.to_mut().resize(8, 0);
    p.slots.push(slot(Code { offset: 0, len: 6 }));
    let mut s = Sites::default();
    s.instances.push(Instance {
        component: "Hello".into(),
        parent: None,
    });
    for parent in [None, Some(0), Some(5), Some(u32::MAX)] {
        s.instances.truncate(1);
        s.instances.push(Instance {
            component: "X".into(),
            parent,
        });
        let mut expected = vec![("Hello".to_owned(), 1, 8)];
        if parent.is_some() {
            expected.push(("X".to_owned(), 1, 0));
        }
        assert_eq!(
            stock::SourceMap {
                sites: s.clone().into()
            }
            .component_code_costs(&p),
            expected
        );
        compare(&s, &p, 0);
    }
    p.code.to_mut().resize(9, 0);
    p.slots.clear();
    for len in [2, 3, 2] {
        p.slots.push(slot(Code { offset: 1, len }));
        let mut owner = r.owner(1);
        owner.instance = 1;
        s.slots.push(owner);
    }
    compare(&s, &p, 0);
    for i in 0..n {
        let (mut sites, plan) = sample(&mut r);
        compare(&sites, &plan, i);
        // Only follow acyclic in-range parents for the node cost query.
        for (j, inst) in sites.instances.iter_mut().enumerate() {
            if let Some(parent) = &mut inst.parent {
                *parent %= (j as u32).max(1);
            }
        }
        assert_eq!(
            mixed::SourceMap {
                sites: sites.clone().into()
            }
            .component_costs(),
            stock::SourceMap {
                sites: sites.clone().into()
            }
            .component_costs(),
            "nodes case {i}"
        );
    }
    format!(r#"{{"seed":"{seed:016x}","plans":{n},"node_maps":{n},"fixed":5}}"#)
}

pub fn scale() {
    println!("workload,rows,pair,first,rust_ns,adapted_ns");
    for workload in ["names", "spans"] {
        for n in [1000u32, 4000, 16000] {
            let mut s = Sites::default();
            let mut p = Plan::default();
            for i in (0..n).rev() {
                if workload == "names" || i == 0 {
                    s.instances.push(Instance {
                        component: format!("component{i:05}"),
                        parent: Some(0),
                    });
                } else {
                    p.slots.push(slot(Code { offset: i, len: 1 }));
                }
            }
            if workload == "spans" {
                p.slots.push(slot(Code { offset: 0, len: 1 }));
            }
            p.code.to_mut().resize(n as usize, 0);
            compare(&s, &p, n);
            let a = stock::SourceMap {
                sites: s.clone().into(),
            };
            let b = mixed::SourceMap {
                sites: a.sites.clone(),
            };
            for pair in 0..17 {
                let mut t = [0; 2];
                for turn in 0..2 {
                    let index = (pair + turn) % 2;
                    let start = Instant::now();
                    if index == 0 {
                        black_box(a.component_code_costs(black_box(&p)));
                    } else {
                        black_box(b.component_code_costs(black_box(&p)));
                    }
                    t[index] = start.elapsed().as_nanos();
                }
                println!("{workload},{n},{pair},{},{},{}", pair % 2, t[0], t[1]);
            }
        }
    }
}
