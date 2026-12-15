include!("fixture.inc");
use contract_validate::{validate_plan_with_mode, PlanValidationReport};
include!("project.inc");
fn word(d: &mut Vec<u8>, n: usize) {
    d.extend((n as u32).to_le_bytes());
}
fn text(d: &mut Vec<u8>, s: &str) {
    word(d, s.len());
    d.extend(s.as_bytes());
}
fn record(t: Vec<u8>, d: Vec<u8>) {
    for b in t {
        print!("{b:02x}");
    }
    print!(" ");
    for b in d {
        print!("{b:02x}");
    }
    println!();
}
fn vector(
    f: &contract_syntax::File,
    e: &contract_syntax::Expanded,
    p: &Plan,
    mode: bool,
) -> PlanValidationReport {
    let r = validate_plan_with_mode(f, e, p, mode);
    let mut d = vec![];
    for v in &r.verdicts {
        match v {
            BodyVerdict::Validated {
                body,
                instructions,
                dag_nodes,
            } => {
                word(&mut d, 0);
                text(&mut d, body);
                word(&mut d, *instructions);
                word(&mut d, *dag_nodes);
            }
            BodyVerdict::Mismatch { body, detail } => {
                word(&mut d, 1);
                text(&mut d, body);
                text(&mut d, detail);
            }
            BodyVerdict::Unknown { body, reason } => {
                word(&mut d, 2);
                text(&mut d, body);
                text(&mut d, reason);
            }
        }
    }
    record(plan_input(e, p, mode), d);
    r
}
fn main() {
    audit_vectors();
    lookup_vectors();
    dag_vectors(true);
    dag_vectors(false);
    let (f, mut e, mut p) = read_only_plan_with_injected_store();
    let mut r = vector(&f, &e, &p, true);
    assert_eq!(r, validate_plan(&f, &e, &p));
    vector(&f, &e, &p, false);
    r.verdicts.push(BodyVerdict::Unknown {
        body: "u".into(),
        reason: "reason".into(),
    });
    r.verdicts.push(BodyVerdict::Validated {
        body: "v".into(),
        instructions: 0,
        dag_nodes: 0,
    });
    for (op, issues) in [
        (1, r.require_all_validated().unwrap_err()),
        (2, r.mismatches()),
    ] {
        let mut d = vec![];
        for s in issues {
            text(&mut d, &s);
        }
        record(report_input(&r, op), d);
    }
    let mut clean = vec![6, 0, 0, 0, 0, 0];
    clean.extend(1f64.to_le_bytes());
    clean.extend([15, 40]);
    let mut cases = vec![
        clean.clone(),
        vec![8, 1, 0, 0, 0, 40],
        vec![1, 1, 30, 2, 0, 0, 0],
        vec![40, 36],
        vec![1, 1, 30, 13, 0, 0, 0, 3, 29, 14, 0, 0, 0, 4, 36, 40],
        vec![],
        vec![40],
        vec![0, 0],
        vec![1, 1],
        vec![2, 1, 0, 0, 0],
        vec![6, 0, 0, 0, 0, 37, 38, 0, 0, 39, 36, 40],
        vec![0xff],
        vec![48],
        vec![33, 255],
        vec![36],
        vec![38, 0, 0],
        vec![39],
        vec![29, 0, 0, 0, 0],
        vec![29, 1, 0, 0, 0],
        vec![29, 5, 0, 0, 0, 40],
        vec![1, 1, 30, 0, 0, 0, 0],
        vec![1, 1, 30, 3, 0, 0, 0],
        vec![1, 1, 30, 8, 0, 0, 0, 4, 40],
        vec![1, 1, 30, 12, 0, 0, 0, 29, 1, 0, 0, 0, 40],
        vec![1, 1, 30, 12, 0, 0, 0, 29, 0, 0, 0, 0, 40],
        vec![1, 1, 30, 13, 0, 0, 0, 4, 29, 14, 0, 0, 0, 4, 40],
        vec![35, 1, 0, 0, 0, 0, 0],
        vec![41, 2, 0, 0, 0, 1, 0, 0, 0, 0, 0],
        vec![42, 1, 0, 0, 0],
        vec![4, 5, 12, 1, 0],
        vec![13, 0, 0, 0, 0],
        vec![14, 0, 0, 0, 0],
        vec![4, 33, 4],
        vec![4, 4, 28],
        vec![4, 27],
        vec![9, 1, 0],
    ];
    for opcode in [10, 11, 31, 32, 61].into_iter().chain(43..=60) {
        cases.push(vec![opcode]);
    }
    for size in 0..10 {
        let mut bytes = vec![41];
        bytes.resize(size + 1, 0);
        cases.push(bytes);
    }
    let mut seed = 0x94a7u32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut b = clean.clone();
        b[6..10].copy_from_slice(&seed.to_le_bytes());
        cases.push(b);
    }
    for bytes in cases {
        p.code.to_mut().clear();
        p.code.to_mut().extend_from_slice(&bytes);
        p.derives[0].body.len = bytes.len() as u32;
        p.actions[0].body.len = bytes.len() as u32;
        vector(&f, &e, &p, true);
    }
    for (expr, body) in [
        (
            "!false && true || false",
            "if count > 0\n      count = count - 1",
        ),
        (
            "count > 0 ? 1 : 0",
            "let temp = count + 1\n    count = temp",
        ),
        ("[count, 1]", "count = 0"),
        ("[count].length", "missing = 2"),
        ("unbound", "refresh absent"),
        ("foo(count)", "noopCmd(count)"),
        ("`prefix ${count} suffix`", "let _x = count"),
        ("count.x", "let _x = 0"),
    ] {
        let src=format!("component App\n  state count = 0\n  derive doubled = {expr}\n  action noop\n    {body}\n  view\n    text \"hello\"\n");
        let ff = contract_syntax::parse(&src).unwrap();
        let ee = contract_syntax::expand(&ff).unwrap();
        vector(&ff, &ee, &p, true);
    }
    let span = e.root.actions[0].span;
    for stmt in [
        Stmt::Send {
            target: "missing".into(),
            source: "startActivity".into(),
            args: vec![],
            span,
        },
        Stmt::Send {
            target: "missing".into(),
            source: "fetch".into(),
            args: vec![],
            span,
        },
        Stmt::More {
            target: "more".into(),
            span,
        },
        Stmt::Retry {
            target: "again".into(),
            span,
        },
        Stmt::Match {
            subject: Expr::None(span),
            some: ("s".into(), vec![]),
            none: vec![],
            span,
        },
    ] {
        e.root.actions[0].body = vec![stmt];
        vector(&f, &e, &p, true);
    }
    e.root.actions.clear();
    e.root.derives.clear();
    vector(&f, &e, &p, true);
}

use contract_validate::dag;
fn dag_vectors(sharing: bool) {
    use dag::{BodyObs, DagArena, DagNode::*, EffectObs, NodeId};
    let mut arena = DagArena::new(sharing);
    let mut t = Tape::new(3);
    t.cells[65] = sharing as u32;
    let mut cmds = vec![];
    let mut d = vec![];
    let mut published = 0;
    let mut emit = |a: &DagArena, count: usize, d: &mut Vec<u8>| {
        word(d, a.created);
        word(d, count - published);
        for i in published..count {
            let v = a.node(NodeId(i));
            let mut u = Tape::new(0);
            let r = u.dag_node(v) as usize;
            word(d, u.cells[r] as usize);
            if let Str(s) = v {
                text(d, s);
            } else {
                word(d, u.cells[r + 1] as usize);
            }
            word(d, u.cells[r + 2] as usize);
            let xs = u.cells[r + 3] as usize;
            let n = u.cells[xs] as usize;
            word(d, n);
            for j in 0..n {
                word(d, u.cells[xs + 1 + j] as usize);
            }
        }
        published = count;
    };
    let mut count = 0;
    for v in [
        Slot(2),
        Bool(true),
        Bool(false),
        Bool(false),
        Str("s\n🌍".into()),
        Number(0xffffffffffffffff),
        Param(4),
        Resource(1),
        None,
        Unit,
        Derive(0),
        List(vec![NodeId(0)]),
        Record(8, vec![NodeId(0)]),
        StdlibCall(1, vec![]),
        Unary(1, NodeId(1)),
        Some(NodeId(0)),
        Concat(NodeId(0), NodeId(1)),
        Field(NodeId(0), 4),
        // Different fields in the same bucket, and equal string hashes.
        Slot(259),
        Str("Aa".into()),
        Str("BB".into()),
        Str("Aa".into()),
        List(vec![NodeId(0), NodeId(1)]),
        List(vec![NodeId(0), NodeId(2)]),
    ] {
        let a = t.dag_node(&v);
        cmds.push(t.row(&[0, a, 0, 0]));
        let id = arena.mk(v);
        word(&mut d, id.0);
        count = count.max(id.0 + 1);
        emit(&arena, count, &mut d);
    }
    if sharing {
        let future = NodeId(count + 1);
        for v in [Some(future), Slot(919), Some(future)] {
            let a = t.dag_node(&v);
            cmds.push(t.row(&[0, a, 0, 0]));
            let id = arena.mk(v);
            word(&mut d, id.0);
            count = count.max(id.0 + 1);
            emit(&arena, count, &mut d);
        }
    }
    for cmd in [
        [1, 0, 2, 2],
        [1, 1, 1, 2],
        [1, 2, 1, 2],
        [1, 0, 1, 2],
        [3, 0, 0, 0],
        [3, 1, 0, 0],
        [2, 0, 0, 0],
        [2, 1, 0, 0],
        [2, 0, 1, 0],
        [2, 0, 2, 0],
    ] {
        cmds.push(t.row(&cmd));
        let [k, x, y, z] = cmd;
        let (x, y, z) = (NodeId(x as usize), NodeId(y as usize), NodeId(z as usize));
        let id = match k {
            1 => arena.mk_ternary(x, y, z),
            2 => arena.mk_and(x, y),
            _ => arena.mk_not(x),
        };
        if !sharing && k == 2 {
            count += 1;
        }
        word(&mut d, id.0);
        count = count.max(id.0 + 1);
        emit(&arena, count, &mut d);
    }
    let base = std::collections::BTreeMap::from([(1, NodeId(0)), (2, NodeId(1))]);
    let yes = std::collections::BTreeMap::from([(1, NodeId(1)), (2, NodeId(2)), (3, NodeId(1))]);
    let no = std::collections::BTreeMap::from([(1, NodeId(2))]);
    let cmd = [5, 0, t.writes(&base), t.writes(&yes), t.writes(&no)];
    cmds.push(t.row(&cmd));
    for (key, id) in arena.merge_writes(NodeId(0), &base, &yes, &no) {
        word(&mut d, 1);
        word(&mut d, key as usize);
        word(&mut d, id.0);
        count = count.max(id.0 + 1);
    }
    word(&mut d, 0);
    emit(&arena, count, &mut d);
    let left = BodyObs {
        return_val: NodeId(0),
        writes: base.clone(),
        effects: vec![],
        write_allowlist_ok: true,
        instructions: 0,
        dag_nodes: 0,
    };
    for k in 0..11 {
        let mut left = left.clone();
        if (6..=8).contains(&k) {
            left.effects
                .push((NodeId(1), EffectObs::Command("say".into(), vec![NodeId(0)])));
        }
        let mut right = left.clone();
        let mut declared = std::collections::BTreeSet::from([1, 2]);
        match k {
            0 => right.write_allowlist_ok = false,
            1 => right.return_val = NodeId(1),
            2 => right.writes = yes.clone(),
            3 => declared.clear(),
            4 => right
                .effects
                .push((NodeId(1), EffectObs::Command("say".into(), vec![NodeId(1)]))),
            6 => right.effects[0].0 = NodeId(2),
            7 => right.effects[0].1 = EffectObs::Command("look".into(), vec![NodeId(0)]),
            8 => right.effects[0].1 = EffectObs::Command("say".into(), vec![NodeId(1)]),
            9 => {
                right.writes.remove(&2);
            }
            10 => {
                right.writes.clear();
            }
            _ => (),
        }
        let cmd = [
            6,
            t.obs(&left),
            t.obs(&right),
            t.list(declared.iter().copied()),
        ];
        cmds.push(t.row(&cmd));
        text(
            &mut d,
            &arena
                .structurally_equal(&left, &right, &declared)
                .err()
                .unwrap_or_default(),
        );
        emit(&arena, count, &mut d);
    }
    if sharing {
        // 31*0+31 and 31*1+0 collide even though the lists differ.
        for v in [
            List(vec![NodeId(0), NodeId(31)]),
            List(vec![NodeId(1), NodeId(0)]),
        ] {
            let a = t.dag_node(&v);
            cmds.push(t.row(&[0, a, 0, 0]));
            let id = arena.mk(v);
            word(&mut d, id.0);
            count = count.max(id.0 + 1);
            emit(&arena, count, &mut d);
        }
    }
    // Double the unshared subtree until both weight caps take effect.
    let mut previous = NodeId(0);
    for _ in 0..32 {
        let v = Binary(2, previous, previous);
        let a = t.dag_node(&v);
        cmds.push(t.row(&[0, a, 0, 0]));
        previous = arena.mk(v);
        word(&mut d, previous.0);
        count = count.max(previous.0 + 1);
        emit(&arena, count, &mut d);
    }
    t.cells[66] = t.list(cmds);
    record(t.finish(), d);
}

fn lookup_vectors() {
    use exact_plan::{MutationMode, MutationsRow, ResourcesRow, SlotsId, Stdlib, TypesId};
    let (f, mut e, mut p) = read_only_plan_with_injected_store();
    let span = e.root.actions[0].span;
    p.code.to_mut().clear();
    p.code.to_mut().extend([4, 40]);
    p.derives[0].body.len = 2;
    p.actions[0].body.len = 2;
    // Force lookup of all names, including the ones that use higher wire IDs.
    for op in Stdlib::ALL {
        e.root.derives[0].expr = Expr::Call(op.name().into(), vec![], span);
        vector(&f, &e, &p, true);
    }
    p.slots.push(p.slots[0].clone());
    p.derives.push(p.derives[0].clone());
    let name = StrId(p.strings.len() as u32);
    p.strings.push("wire");
    p.mutations.push(MutationsRow {
        name,
        slot: SlotsId(0),
        ty: TypesId(0),
        refreshes: Default::default(),
        then: None,
        mode: MutationMode::Queue,
    });
    for _ in 0..2 {
        p.resources.push(ResourcesRow {
            name,
            source: name,
            args: Default::default(),
            context: 0,
            ty: TypesId(0),
            initial: Default::default(),
            initial_args: Default::default(),
            reader: false,
            placeholder: None,
            placeholder_value: Default::default(),
            each: Default::default(),
            transient: false,
            keep: false,
            gate: Default::default(),
        });
    }
    let value = Expr::Ident("count".into(), span);
    e.root.actions[0].body = vec![Stmt::Refresh {
        target: "wire".into(),
        span,
    }];
    for expr in [
        Expr::None(span),
        value.clone(),
        Expr::Ident("doubled".into(), span),
        Expr::Ident("wire".into(), span),
        Expr::Binary(
            BinOp::Add,
            Box::new(value.clone()),
            Box::new(Expr::Str("x".into(), span)),
            span,
        ),
        Expr::Template(
            vec![
                TemplatePart::Expr(value.clone()),
                TemplatePart::Text("!".into()),
                TemplatePart::Expr(value.clone()),
            ],
            span,
        ),
    ] {
        e.root.derives[0].expr = expr;
        vector(&f, &e, &p, true);
    }
    for source in ["fetch", "updateActivity", "endActivity"] {
        e.root.actions[0].body = vec![Stmt::Send {
            target: "wire".into(),
            source: source.into(),
            args: vec![value.clone(), Expr::None(span)],
            span,
        }];
        vector(&f, &e, &p, true);
    }
    let command = Stmt::Command {
        name: "send".into(),
        args: vec![value.clone(), value.clone()],
        span,
    };
    e.root.actions[0].body = vec![Stmt::If {
        cond: value,
        then: vec![],
        otherwise: vec![command],
        span,
    }];
    vector(&f, &e, &p, true);
}

fn panic_bytes(err: Box<dyn std::any::Any + Send>) -> Vec<u8> {
    let mut d = u32::MAX.to_le_bytes().to_vec();
    let msg=err.downcast_ref::<String>().map(String::as_str)
        .or_else(|| err.downcast_ref::<&str>().copied()).unwrap();
    text(&mut d,msg);
    d
}

// V-F1 through V-F4. Keep each audited operation in its own transcript.
fn audit_vectors() {
    use dag::{BodyObs, DagArena, DagNode, EffectObs, NodeId};
    use std::collections::{BTreeMap,BTreeSet};
    let hook=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for case in 1..=14 {
        let mut a=DagArena::new(true);
        let mut t=Tape::new(3);
        t.cells[65]=1;
        let mut d=Vec::new();
        let mut commands=Vec::new();
        if case==12 {
            a.created=1usize<<32;
            t.cells[68]=1;
            t.cells[69]=1;
        }
        let first = match case {
            6|8=>DagNode::Slot(0),
            7|9|10=>DagNode::Bool(true),
            _=>DagNode::Unit,
        };
        let row=t.dag_node(&first);
        commands.push(t.row(&[0,row,0,0]));
        let base=a.mk(first);
        word(&mut d,base.0);
        if case==12 {word(&mut d,0);}
        word(&mut d,a.created);
        if case==12 {word(&mut d,a.created>>32);}
        word(&mut d,1);
        for x in &t.cells[row as usize..row as usize+4] {word(&mut d,*x as usize);}
        // Empty argument lists have count zero.
        let n=d.len();
        d[n-4..].fill(0);
        let mut added=0;
        match case {
            1..=5 => {
                let mut left=BodyObs {return_val:base,writes:BTreeMap::new(),effects:vec![],write_allowlist_ok:true,instructions:0,dag_nodes:0};
                let mut right=left.clone();
                if case<=2 {
                    left.writes.insert(0,NodeId(if case==1 {99}else{0}));
                    right.writes.insert(0,NodeId(if case==1 {100}else{99}));
                } else if case==3 {
                    left.effects.push((base,EffectObs::Send(1,"ev".into(),vec![NodeId(99)])));
                    right=left.clone();
                } else if case==4 {
                    left.effects.push((NodeId(99),EffectObs::Refresh(0)));
                    right.effects.push((NodeId(100),EffectObs::Refresh(0)));
                } else {
                    left.return_val=NodeId(99);
                    right.return_val=NodeId(99);
                }
                let declared=BTreeSet::from([0]);
                let cmd=[6,t.obs(&left),t.obs(&right),t.list([0])];
                commands.push(t.row(&cmd));
                text(&mut d,&a.structurally_equal(&left,&right,&declared).err().unwrap_or_default());
            }
            6..=8 => {
                let other=if case==6 {99}else{100};
                commands.push(t.row(&[1,0,99,other]));
                let id=a.mk_ternary(base,NodeId(99),NodeId(other as usize));
                word(&mut d,id.0);
                if id.0==1 {added=1;}
            }
            9|11 => {
                let cmd=if case==9 {[2,0,99,0]} else {
                    let tok=t.row(&[0,1])|0x80000000;
                    [4,tok,0,0]
                };
                commands.push(t.row(&cmd));
                let err=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    if case==9 {a.mk_and(base,NodeId(99));} else {a.node(NodeId(1usize<<32));}
                })).unwrap_err();
                d=panic_bytes(err);
            }
            10 => {
                let yes=BTreeMap::from([(0,NodeId(99))]);
                let empty=BTreeMap::new();
                let cmd=[5,0,t.writes(&empty),t.writes(&yes),t.writes(&empty)];
                commands.push(t.row(&cmd));
                for (key,id) in a.merge_writes(base,&empty,&yes,&empty) {
                    word(&mut d,1);word(&mut d,key as usize);word(&mut d,id.0);
                }
                word(&mut d,0);
                added=1;
            }
            13|14 => {
                let xs=vec![base; if case==13 {3} else {9}];
                let v=DagNode::List(xs);
                let node=t.dag_node(&v);
                commands.push(t.row(&[0,node,0,0]));
                word(&mut d,a.mk(v).0);
                added=1;
            }
            _=>()
        }
        if !matches!(case,9|11|12) {
            word(&mut d,a.created);word(&mut d,added);
            if added==1 {
                let row=t.dag_node(a.node(NodeId(1))) as usize;
                for x in &t.cells[row..row+3] {word(&mut d,*x as usize);}
                let list=t.cells[row+3] as usize;
                let len=if list==0 {0}else{t.cells[list] as usize};
                word(&mut d,len);
                for i in 0..len {word(&mut d,t.cells[list+1+i] as usize);}
            }
        }
        t.cells[66]=t.list(commands);
        record(t.finish(),d);
    }
    let (f,mut e,mut p)=read_only_plan_with_injected_store();
    e.root.derives.clear();
    for code in [
        vec![2,0x43,0x43,4,2,0x41,2,2,0x40,4,0x41],
        vec![2,4,0,0,0],vec![2,3,0,0,0,40],vec![2,255,255,255,255],
        vec![35,4,0,0,0],vec![41,0,0,0,0,4,0,0,0,0],
        vec![13,1,0,0,0],vec![13,255,255,255,255],vec![13,1,0,0,0,0xff],
        vec![3,4,35,1,0,0,0,2,0,40],vec![3,4,41,0,0,0,0,1,0,0,0,2,0,40],
    ] {
        p.code.to_mut().clear();
        p.code.to_mut().extend_from_slice(&code);
        p.actions[0].body.len=code.len() as u32;
        for sharing in [true,false] {
            if let Err(err)=std::panic::catch_unwind(||vector(&f,&e,&p,sharing)) {
                record(plan_input(&e,&p,sharing),panic_bytes(err));
            }
        }
    }
    std::panic::set_hook(hook);
}
