// Minimal fixtures for the unmodified private Graph::code and Graph::close.
// Feed decoded ops to the original walker. No replacement VM in this harness.
use std::collections::BTreeMap;
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct StrId(u32);
#[derive(Clone, Copy)]
struct Stdlib(u8);
impl Stdlib {
    fn from_wire(i: u8) -> Option<Self> {
        ARITIES.get(i as usize).map(|_| Self(i))
    }
    fn arity(&self) -> usize {
        ARITIES[self.0 as usize]
    }
}
mod address_check {
    pub fn carries(f: super::Stdlib) -> bool {
        !matches!(f.0, 2 | 3 | 17 | 22 | 34 | 35 | 40)
    }
}
mod exact_plan {
    #[derive(PartialEq, Eq)]
    pub struct SlotsId(pub u32);
    pub struct ArmsId(pub u32);
}
enum Sink {
    Route {
        action: usize,
        pc: usize,
    },
    Mutation {
        action: usize,
        mutation: usize,
        source: StrId,
    },
}
struct Mutation {
    slot: exact_plan::SlotsId,
}
struct Type {
    fields: Fields,
}
struct Fields {
    len: u32,
}
struct Plan {
    router: Option<exact_plan::SlotsId>,
    types: Vec<Type>,
    mutations: Vec<Mutation>,
}
struct Op {
    op: Opcode,
    args: [u64; 3],
    pc: usize,
}
type Code = Vec<Op>;
fn instructions(c: Code) -> impl Iterator<Item = Result<Op, ()>> {
    c.into_iter().map(Ok)
}
impl Plan {
    fn code(&self, c: Code) -> Code {
        c
    }
}

pub fn cases() {
    use Opcode::*;
    let p = Plan {
        router: std::option::Option::None,
        types: vec![Type {
            fields: Fields { len: 2 },
        }],
        mutations: vec![Mutation {
            slot: exact_plan::SlotsId(3),
        }],
    };
    let mut cases = vec![
        vec![(LoadSlot, 0), (StoreSlot, 1), (LoadSlot, 1), (StoreSlot, 2)],
        vec![(LoadSlot, 0), (StoreSlot, 1), (LoadSlot, 1), (StoreSlot, 0)],
        vec![(LoadSlot, 1), (StoreSlot, 0), (LoadSlot, 2), (StoreSlot, 1)],
        vec![
            (LoadSlot, 0),
            (JumpIfFalse, 4),
            (Str, 0),
            (StoreSlot, 2),
            (Jump, 7),
            (Str, 0),
            (StoreSlot, 3),
            (Return, 0),
        ],
        vec![
            (LoadSlot, 0),
            (JumpIfFalse, 4),
            (Number, 0),
            (Jump, 5),
            (Bool, 0),
            (StoreSlot, 1),
        ],
        vec![
            (LoadSlot, 0),
            (JumpIfNone, 4),
            (Unwrap, 0),
            (Jump, 6),
            (Pop, 0),
            (None, 0),
            (Return, 0),
        ],
        vec![
            (LoadSlot, 0),
            (BindLocal, 0),
            (LoadLocal, 0),
            (DropLocal, 0),
        ],
        vec![(LoadSlot, 0), (Map, 3), (LoadLocal, 1), (Return, 0)],
        vec![(LoadSlot, 0), (Filter, 3), (Bool, 0), (Return, 0)],
        vec![(LoadSlot, 0), (Map, 3), (LoadLocal, 0), (Return, 0)],
        vec![(LoadSlot, 0), (Send, 0)],
        vec![(LoadSlot, 0), (Command, 0)],
        vec![(LoadSlot, 0), (Call, 2)],
        vec![(LoadSlot, 0), (Call, 4)],
        vec![(LoadSlot, 0), (Str, 0), (Record, 0)],
        vec![(LoadSlot, 0), (List, 1)],
        vec![(LoadSlot, 0), (Str, 0), (NativeProps, 1)],
        vec![
            (LoadSlot, 0),
            (Pop, 0),
            (Refresh, 0),
            (MoreResource, 0),
            (RetryResource, 0),
        ],
        vec![(DropLocal, 0)],
        vec![(LoadLocal, 0)],
        vec![(BindLocal, 0)],
        vec![(Pop, 0)],
        vec![(Number, 0), (Bool, 1)],
        vec![(Jump, 0)],
        vec![(StoreSlot, 0)],
        vec![(LoadSlot, 0), (Map, 4)],
        vec![(LoadSlot, 0), (JumpIfFalse, 2)],
        vec![(Command, 0)],
        vec![(Send, 0)],
        vec![(Call, 255)],
        vec![(Add, 0)],
        vec![
            (LoadSlot, 0),
            (JumpIfFalse, 5),
            (Str, 0),
            (Bool, 0),
            (Jump, 6),
        ],
    ];
    // With frame zero seeded, LoadIndex carries the frame in the
    // exclusion walk and the clean vertex in the address walk.
    for op in [LoadItem, LoadIndex, LoadBound] {
        cases.push(vec![(op, 0)]);
    }
    for op in [Some, Unwrap, Field, Neg, Not] {
        cases.push(vec![(LoadSlot, 0), (op, 0)]);
    }
    for op in [Add, Sub, Mul, Div, Rem, Eq, Ne, Lt, Le, Gt, Ge, Concat] {
        cases.push(vec![(LoadSlot, 0), (Number, 0), (op, 0)]);
    }
    for (id, &n) in ARITIES.iter().enumerate() {
        let mut ops = vec![(LoadSlot, 0); n];
        ops.push((Call, id as u64));
        cases.push(ops);
        if n > 0 {
            let mut short = vec![(LoadSlot, 0); n - 1];
            short.push((Call, id as u64));
            cases.push(short);
        }
    }
    for carried in [false, true] {
        for case in &cases {
            let mut graph = Graph {
                edges: vec![vec![]; 6],
                clean: 5,
                carried,
                sinks: vec![],
                url_args: BTreeMap::new(),
                derives: 5,
                resources: 5,
                arms: 5,
                outer_arms: vec![],
                actions: vec![],
            };
            let frame = if matches!(case[0].0, LoadItem | LoadIndex | LoadBound) {
                0
            } else {
                5
            };
            let mut program = vec![5, 5, 5, 5, 61, 0, 0, frame, 0];
            let mut code = Vec::new();
            for (pc, &(op, id)) in case.iter().enumerate() {
                let args = match op {
                    Command => [0, 1, 0],
                    Send => [0, 0, 1],
                    _ => [id, 0, 0],
                };
                let (first, aux) = match op {
                    Record => (id, 2),
                    Send => (3, 1),
                    _ => (id, args[1]),
                };
                code.push(Op { op, args, pc });
                program.extend([op as u32, pc as u32, first as u32, aux as u32, 0]);
            }
            program.extend([62, 0, 4, 0, 0]);
            let result = graph.code(&p, code, 0, frame as usize, std::option::Option::None);
            let mut marks = [0u8; 5];
            let n = super::web_visit_writes(carried as u8, 6, &program, &[0], &[0], &mut marks)
                .unwrap();
            let expected = match result {
                Ok(v) => {
                    graph.edge(v, 4);
                    let closed = graph.close(&[0]);
                    let want: Vec<_> = closed[..5].iter().map(|v| *v as u8).collect();
                    assert_eq!(marks.as_slice(), want);
                    want.iter().map(|&v| v as i64).sum()
                }
                Err(e) => {
                    assert_eq!(e, "visit writes need a structured expression stack");
                    -4
                }
            };
            assert_eq!(n, expected, "{program:?}");
            println!(
                "graph\t{}\t{}\t{expected}\t{}",
                carried as u8,
                program
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
                marks.iter().map(|v| format!("{v:02x}")).collect::<String>()
            );
        }
    }
}

pub fn measure() {
    let p = Plan {
        router: None,
        types: vec![],
        mutations: vec![],
    };
    let body = [
        (Opcode::LoadSlot, 0),
        (Opcode::StoreSlot, 1),
        (Opcode::LoadSlot, 1),
        (Opcode::StoreSlot, 2),
    ];
    let mut program = vec![3, 3, 3, 3, 61, 0, 0, 3, 0];
    for (pc, &(op, id)) in body.iter().enumerate() {
        program.extend([op as u32, pc as u32, id, 0, 0]);
    }
    program.extend([62, 0, u32::MAX, 0, 0]);
    super::pairs(
        "graph",
        10000,
        3,
        |i| {
            let mut graph = Graph {
                edges: vec![vec![]; 4],
                clean: 3,
                carried: false,
                sinks: vec![],
                url_args: BTreeMap::new(),
                derives: 3,
                resources: 3,
                arms: 3,
                outer_arms: vec![],
                actions: vec![],
            };
            let code = body
                .iter()
                .enumerate()
                .map(|(pc, &(op, id))| Op {
                    op,
                    args: [id as u64, 0, 0],
                    pc,
                })
                .collect();
            graph.code(&p, code, 0, 3, None).unwrap();
            let marked = graph.close(&[i % 3]);
            [marked[0] as u8, marked[1] as u8, marked[2] as u8]
        },
        |i| {
            let mut marked = [0; 3];
            let n = super::web_visit_writes(0, 4, &program, &[], &[(i % 3) as u32], &mut marked)
                .unwrap();
            assert!(n >= 0);
            marked
        },
    );
}
