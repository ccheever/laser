mod host;
mod value;
use exact_plan::Opcode::{
    self, Add, BindLocal, Bool, Call, Command, Concat, CurrentResource, Div, DropLocal, Eq,
    FailureMutation, FailureResource, Field, Filter, Ge, Gt, Jump, JumpIfFalse, JumpIfNone, Le,
    List, LoadDerive, LoadIndex, LoadLocal, LoadParam, LoadResource, LoadSlot, Lt, Map, Mul,
    NativeProps, Ne, Not, Number, Pop, Record, Rem, Return, Send, StoreSlot, Str, Sub, Unit,
    Unwrap,
};
use host::H;
use value::V;
use vm_extract::machine::*;
type M = Machine<V, u32>;
fn ins(op: Opcode, a: u64) -> Instruction {
    Instruction {
        op,
        pc: 71 + op as usize,
        args: [a, 19, 2],
        number: -0.0,
    }
}
fn code(ops: &[(Opcode, u64)]) -> Vec<Instruction> {
    ops.iter().map(|&(op, a)| ins(op, a)).collect()
}
fn state(m: &M) -> String {
    let mut s = format!("{} {:?} {:?}", m.pos, m.stack, m.locals);
    for f in &m.callbacks {
        s += &format!(
            " [{},{},{},{},{:?},{},{},{:?},{},{},{:?}]",
            f.pc,
            f.filter,
            f.start,
            f.end,
            f.list,
            f.len,
            f.next,
            f.out,
            f.extent,
            f.locals,
            f.caller
        )
    }
    s
}
fn observe(kind: &str, h: &mut H, m: &mut M, i: Option<Instruction>) {
    let before = state(m);
    let credit = h.credit;
    let result = match kind {
        "step" => step(h, m),
        "exec" => exec(h, m, i.unwrap()),
        "run" => run(h, m).map(Some),
        _ => unreachable!(),
    };
    let input = if let Some(i) = i {
        format!("{i:?}")
    } else {
        format!("{:?}", h.code)
    };
    println!(
        "{kind} {input} {before} {} {credit} => {result:?} {} {:?} {} {:?}",
        h.fail,
        state(m),
        h.log.take(),
        h.credit,
        h.slot
    );
}
fn direct(i: Instruction, stack: Vec<V>, fail: &'static str) {
    let mut m = M::new();
    m.stack = stack;
    m.pos = 1;
    let mut h = H::new(vec![ins(Unit, 0); 4], fail);
    observe("exec", &mut h, &mut m, Some(i))
}
fn list() -> V {
    V::List(vec![V::B(false), V::B(true)])
}
fn values() -> Vec<V> {
    vec![
        V::Unit,
        V::B(false),
        V::B(true),
        V::None,
        V::Some(Box::new(V::None)),
        V::number(-0.0),
        V::number(0.0),
        V::N(0x7ff8000000000abc),
        V::S("😀".into()),
        V::S("\u{e000}".into()),
        V::List(vec![]),
        list(),
        V::Record(vec![V::B(true)]),
        V::Record(vec![list(), V::S("ab".into())]),
    ]
}
fn equality() {
    let vs = values();
    for x in &vs {
        for y in &vs {
            println!("equal {x:?} {y:?} => {:?}", equal(x, y));
        }
    }
    let seqs = [
        vec![],
        vec![V::Unit],
        vec![V::B(true), V::Unit],
        vec![V::B(false), V::None],
        vec![V::B(true), V::None],
        vs,
    ];
    for x in &seqs {
        for y in &seqs {
            println!("items {x:?} {y:?} => {:?}", equal_items(x, y));
        }
    }
}
fn dispatch() {
    for op in Opcode::ALL {
        direct(ins(op, 1), vec![], "");
        direct(
            ins(op, 2),
            vec![V::Unit, V::number(6.25), V::number(-2.0)],
            "",
        );
        direct(ins(op, 0), vec![V::B(false)], "");
    }
    for op in [Add, Sub, Mul, Div, Rem, Lt, Le, Gt, Ge, Eq, Ne, Concat] {
        for (x, y) in [
            (V::Unit, V::B(true)),
            (V::S("😀".into()), V::S("\u{e000}".into())),
            (V::S("1234".into()), V::S("abcd".into())),
            (V::S("12345".into()), V::S("abcd".into())),
            (V::number(7.0), V::S("".into())),
            (list(), list()),
            (V::N(0x7ff8000000000001), V::number(2.0)),
        ] {
            direct(ins(op, 0), vec![x, y], "");
        }
    }
    for op in [Unwrap, JumpIfNone, JumpIfFalse, Field, Not] {
        for v in values() {
            direct(ins(op, 1), vec![v], "")
        }
    }
    for n in [0, 1, 2, 3, 4, 5, 65536, 4294967297, u64::MAX] {
        for op in [
            List,
            NativeProps,
            Record,
            Call,
            Field,
            Jump,
            JumpIfFalse,
            Map,
            Filter,
            LoadLocal,
            Command,
            Send,
            StoreSlot,
        ] {
            let mut i = ins(op, n);
            let mut stack = vec![V::B(true), V::None];
            match op {
                Command => i.args[1] = n,
                Send => {
                    i.args[0] = 2;
                    i.args[2] = n
                }
                Field => stack.push(V::Record(stack.clone())),
                JumpIfFalse => stack.push(V::B(false)),
                Map | Filter => stack.push(V::List(vec![])),
                _ => {}
            }
            direct(i, stack, "")
        }
    }
    for (op, fail) in [
        (Str, "str"),
        (Opcode::Some, "some"),
        (LoadSlot, "slot"),
        (LoadDerive, "derive"),
        (LoadResource, "resource"),
        (LoadParam, "param"),
        (LoadIndex, "frame"),
        (CurrentResource, "flag"),
        (FailureResource, "failure"),
        (FailureMutation, "mutation"),
        (Record, "record_len"),
        (Record, "record"),
        (List, "list"),
        (NativeProps, "props"),
        (Call, "arity"),
        (Call, "limit"),
        (Call, "depth"),
        (Call, "missing"),
        (Call, "path"),
        (Call, "range"),
        (StoreSlot, "store"),
        (Send, "mslot"),
    ] {
        direct(ins(op, 1), vec![V::B(true), V::Unit], fail)
    }
}
fn program(ops: &[(Opcode, u64)], stack: Vec<V>, fail: &'static str, credit: usize) {
    let mut m = M::default();
    m.stack = stack;
    let mut h = H::new(code(ops), fail);
    h.credit = credit;
    observe("run", &mut h, &mut m, None)
}
fn callbacks() {
    for op in [Map, Filter] {
        for (load, n) in [
            (LoadLocal, 0),
            (LoadLocal, 1),
            (LoadLocal, 2),
            (Bool, 0),
            (Bool, 1),
            (Pop, 0),
            (Return, 0),
            (DropLocal, 0),
            (Jump, 4),
            (Jump, 3),
        ] {
            program(
                &[(op, 3), (load, n), (Jump, 3), (Return, 0)],
                vec![V::Unit, list()],
                "",
                4,
            )
        }
        for (fail, n) in [("", 0), ("", 1), ("", 2), ("kept", 2)] {
            program(
                &[(op, 2), (Bool, 1), (Return, 0)],
                vec![V::Unit, list()],
                fail,
                n,
            )
        }
        program(&[(op, 1)], vec![list()], "", 1);
        program(&[(op, 3), (Unit, 0), (BindLocal, 0)], vec![list()], "", 2);
        program(
            &[(op, 4), (Unit, 0), (BindLocal, 0), (DropLocal, 0)],
            vec![list()],
            "",
            2,
        );
    }
    let ops = [
        (Map, 5),
        (LoadLocal, 0),
        (Filter, 4),
        (LoadLocal, 2),
        (Call, 1),
        (Return, 0),
    ];
    let initial = vec![
        V::S("saved".into()),
        V::List(vec![list(), V::List(vec![]), list()]),
    ];
    program(&ops, initial.clone(), "", 9);
    let mut m = M::new();
    m.stack = initial;
    let mut h = H::new(code(&ops), "");
    for _ in 0..21 {
        observe("step", &mut h, &mut m, None)
    }
    for (v, next, filter) in [
        (V::Unit, 0, true),
        (list(), 2, true),
        (list(), 1, true),
        (list(), 0, false),
        (V::Unit, 0, false),
    ] {
        for n in 0..=3 {
            let mut m = M::new();
            m.pos = 3;
            m.stack = vec![V::B(true)];
            m.locals = vec![V::Unit; n];
            m.callbacks.push(Callback {
                pc: 27,
                filter,
                start: 1,
                end: 3,
                list: v.clone(),
                len: 3,
                next,
                out: vec![V::Unit],
                extent: 12,
                locals: 0,
                caller: vec![V::None],
            });
            observe("step", &mut H::new(vec![], ""), &mut m, None);
        }
    }
}
fn boundaries() {
    let mut deep = V::B(true);
    for _ in 0..150 {
        deep = V::Some(Box::new(deep));
    }
    println!("equal {deep:?} {deep:?} => {:?}", equal(&deep, &deep));
    let many: Vec<_> = (0..140).map(V::index).collect();
    direct(ins(Call, 139), many.clone(), "");
    program(
        &[(Map, 2), (LoadLocal, 0), (Return, 0)],
        vec![V::List(many)],
        "",
        140,
    );
    // Empty-list skips obey the outer callback end, even inside a longer body.
    program(
        &[(Map, 3), (LoadLocal, 0), (Map, 4), (Return, 0)],
        vec![V::List(vec![V::List(vec![])])],
        "",
        2,
    );
    program(
        &[(Map, 3), (LoadLocal, 0), (Map, 3), (Return, 0)],
        vec![V::List(vec![V::List(vec![])])],
        "",
        2,
    );
    program(
        &[(Map, 3), (Bool, 1), (Bool, 0), (Return, 0)],
        vec![list()],
        "",
        2,
    );
    for op in [Map, Filter] {
        program(
            &[(op, 2), (LoadLocal, 0), (Return, 0)],
            vec![list()],
            "kept",
            2,
        );
    }
    direct(ins(NativeProps, 1 << 63), vec![V::Unit], "");
    for n in [u32::MAX as u64, 1 << 32] {
        direct(ins(LoadLocal, n), vec![], "");
        direct(ins(Jump, n), vec![], "");
    }
    let mut m = M::new();
    m.locals = vec![V::Unit, V::B(true)];
    let mut h = H::new(vec![], "");
    for n in [1, 2, 3] {
        observe("exec", &mut h, &mut m, Some(ins(LoadLocal, n)));
    }
}
fn misc() {
    program(&[], vec![], "", 1);
    program(&[(Unit, 0)], vec![], "fetch", 1);
    program(
        &[(BindLocal, 0), (LoadLocal, 0), (DropLocal, 0), (Return, 0)],
        vec![V::Unit],
        "",
        1,
    );
    program(
        &[(StoreSlot, 1), (LoadSlot, 1), (Return, 0)],
        vec![V::B(true)],
        "",
        1,
    );
    let mut h = H::new(code(&[(LoadDerive, 1), (Return, 0)]), "derive");
    let mut m = M::new();
    observe("step", &mut h, &mut m, None);
    m.pos = 0;
    h.fail = "";
    observe("run", &mut h, &mut m, None);
    let mut seed = 0x57d6389cu64;
    let vs = values();
    for _ in 0..128 {
        let mut rand = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            seed >> 32
        };
        let op = Opcode::ALL[rand() as usize % Opcode::ALL.len()];
        let mut i = ins(op, rand() % 7);
        i.args[1] = rand() % 7;
        i.args[2] = rand() % 7;
        let stack = (0..rand() % 6)
            .map(|_| vs[rand() as usize % vs.len()].clone())
            .collect();
        direct(i, stack, "")
    }
}
fn image_edges() {
    // A failed fetch leaves three distinct caller and output ranges live.
    let mut m = M::new();
    for n in 1..=3 {
        m.callbacks.push(Callback {
            pc: n,
            filter: n == 2,
            start: 1,
            end: 9,
            list: list(),
            len: 2,
            next: 1,
            out: vec![V::B(true); n],
            extent: 11,
            locals: 0,
            caller: vec![V::index(n); n],
        });
    }
    m.stack = vec![V::None];
    observe("step", &mut H::new(vec![], ""), &mut m, None);
    // Return from a nested comparison to a sibling in the borrowed slice.
    let xs = [list(), V::S("a".into())];
    for y in [V::S("a".into()), V::S("b".into()), V::None] {
        let ys = [list(), y];
        println!("items {xs:?} {ys:?} => {:?}", equal_items(&xs, &ys));
    }
}

fn float_edges() {
    // V::N preserves the raw result bits, including sign and NaN payload.
    for bits in [
        0,
        1 << 63,
        f64::INFINITY.to_bits(),
        f64::NEG_INFINITY.to_bits(),
        0x7ff8_0000_0000_0abc,
        1,
        (1 << 63) | 1,
    ] {
        let mut i = ins(Number, 0);
        i.number = f64::from_bits(bits);
        direct(i, vec![], "");
        for entry in ["step", "run"] {
            let mut h = H::new(vec![i, ins(Return, 0)], "");
            observe(entry, &mut h, &mut M::new(), None);
        }
        direct(ins(Opcode::Neg, 0), vec![V::N(bits)], "");
        for (x, y) in [(V::N(bits), V::number(2.0)), (V::number(2.0), V::N(bits))] {
            println!("equal {x:?} {y:?} => {:?}", equal(&x, &y));
            for op in [Add, Sub, Mul, Div, Rem, Lt, Le, Gt, Ge, Eq, Ne] {
                direct(ins(op, 0), vec![x.clone(), y.clone()], "");
            }
        }
    }
}

fn wide_pc() {
    let mut i = ins(Pop, 0);
    i.pc = 1usize << 32;
    direct(i, vec![], "");
}
fn wide_pos() {
    let mut m = M::new();
    m.pos = 1usize << 32;
    observe("step", &mut H::new(vec![], ""), &mut m, None);
}

fn wide_edges() {
    let base = 1usize << 32;
    for n in [base - 1, base, base + 1, usize::MAX] {
        for op in [Pop, LoadSlot, Str, Call, Record] {
            let mut i = ins(op, n as u64);
            i.pc = n;
            direct(i, vec![], "");
        }
        let mut m = M::new();
        m.pos = n;
        observe("step", &mut H::new(vec![], ""), &mut m, None);
        for op in [Map, Jump] {
            for target in [base - 1, base, base + 2, base + 3] {
                let mut h = H::new(code(&[(Unit, 0), (Return, 0)]), "wide");
                let mut m = M::new();
                m.pos = base;
                m.stack = vec![list()];
                let mut i = ins(op, target as u64);
                i.pc = n;
                observe("exec", &mut h, &mut m, Some(i));
            }
        }
        let mut m = M::new();
        m.pos = base;
        let mut h = H::new(code(&[(LoadSlot, 1), (Return, 0)]), "wide");
        h.code[0].pc = n;
        observe("run", &mut h, &mut m, None);
        for locals in [0, n] {
            let mut m = M::new();
            m.pos = n;
            m.stack = vec![V::B(true)];
            m.locals = vec![V::Unit; 2];
            m.callbacks.push(Callback {
                pc: n,
                start: base,
                end: n,
                list: list(),
                len: n,
                next: n,
                filter: false,
                caller: vec![V::None],
                extent: 1,
                locals,
                out: vec![],
            });
            observe("step", &mut H::new(vec![], ""), &mut m, None);
        }
    }
}

fn collection_edges() {
    // A borrowed root, nested value, then a late difference across collections.
    let xs = vec![V::List(vec![V::Unit, V::B(true)]); 40];
    let mut ys = xs.clone();
    for last in [xs[0].clone(), V::None] {
        ys[39] = last;
        println!("items {xs:?} {ys:?} => {:?}", equal_items(&xs, &ys));
    }
    // Live aliases to locals, two frames, saved callers, extents and kept items.
    let many = V::List(vec![list(); 18]);
    program(
        &[
            (Map, 4),
            (LoadLocal, 0),
            (Filter, 4),
            (Bool, 1),
            (Return, 0),
        ],
        vec![V::None, many],
        "",
        54,
    );
    // Unary requests may contain arbitrary instruction args, even while
    // collection is due. The just-popped list must survive until its reply.
    let mut ops = vec![ins(Unit, 0); 31];
    let mut i = ins(Unwrap, 0);
    i.args[1] = 1;
    ops.extend([ins(Opcode::Some, 0), i, ins(Return, 0)]);
    observe("run", &mut H::new(ops, ""), &mut M::new(), None);
}

fn counter() {
    let iterations: usize = std::env::args().nth(2).unwrap().parse().unwrap();
    let mut body = code(&[
        (LoadSlot, 1),
        (Number, 0),
        (Add, 0),
        (StoreSlot, 1),
        (LoadSlot, 1),
        (Number, 0),
        (Ge, 0),
        (JumpIfFalse, 0),
        (LoadSlot, 1),
        (Return, 0),
    ]);
    body[1].number = 1.0;
    body[5].number = iterations as f64;
    let mut h = H::new(body, "");
    h.quiet = true;
    h.slot = V::number(0.0);
    let mut m = M::new();
    let result = run(&mut h, &mut m).unwrap();
    assert!(matches!(result, V::N(bits) if bits == (iterations as f64).to_bits()));
    println!("{result:?} {} {:?}", state(&m), h.slot);
}

fn fixed() {
    equality();
    dispatch();
    callbacks();
    boundaries();
    misc();
    image_edges();
    wide_pc();
    wide_pos();
    wide_edges();
    collection_edges();
}

fn bench() {
    let mut ops = vec![(Number, 0)];
    for _ in 0..32 {
        ops.extend([(Number, 0), (Add, 0)])
    }
    ops.push((Return, 0));
    let mut h = H::new(code(&ops), "");
    h.quiet = true;
    for i in &mut h.code {
        i.number = 1.25
    }
    let start = std::time::Instant::now();
    for _ in 0..4000 {
        let mut m = M::new();
        let v = run(std::hint::black_box(&mut h), &mut m).unwrap();
        assert!(matches!(v,V::N(bits) if bits==41.25f64.to_bits()));
        assert!(m.stack.is_empty() && m.pos == 66)
    }
    println!("{}", start.elapsed().as_nanos());
}
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("counter") => counter(),
        Some("wide_pc") => wide_pc(),
        Some("wide_pos") => wide_pos(),
        Some("bench") => bench(),
        Some("ops") => {
            for op in Opcode::ALL {
                println!("{} {op:?}", op as u8)
            }
        }
        Some("fixed") => fixed(),
        Some("floats") => float_edges(),
        _ => {
            fixed();
            float_edges();
        }
    }
}
