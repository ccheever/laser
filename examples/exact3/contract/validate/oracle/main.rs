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
// Overflow checks follow the build. `harvest wrap`, built with the `wrap`
// profile (overflow-checks off), appends the overflow cases again with
// request cell 78 set, where Rust wraps; the default build panics there.
static WRAP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn wrap_mode() -> bool {
    if std::env::args().nth(1).as_deref() != Some("wrap") {
        return false;
    }
    let wraps = std::panic::catch_unwind(|| std::hint::black_box(u32::MAX) + std::hint::black_box(1)).is_ok();
    assert!(wraps, "`harvest wrap` needs a build without overflow checks");
    WRAP.store(true, std::sync::atomic::Ordering::Relaxed);
    table_vectors();
    created_vectors(true);
    created_vectors(false);
    true
}
fn record(mut t: Vec<u8>, d: Vec<u8>) {
    t[312] = WRAP.load(std::sync::atomic::Ordering::Relaxed) as u8;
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
    if wrap_mode() {
        return;
    }
    arena_edges();
    pool_vectors();
    compiled_vectors();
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
    appended_vectors();
}

// Added after the kmutate pass on 91ed8193. They come last so that the
// numbers of earlier vectors stay put.
fn appended_vectors() {
    // Two actions: each body is found by its own name, not the first row.
    let src = "component App\n  state count = 0\n  action inc\n    count = count + 1\n  action dec\n    count = count - 2\n  view\n    text \"hello\"\n";
    let f = contract_syntax::parse(src).unwrap();
    let e = contract_syntax::expand(&f).unwrap();
    let p = contract::compile(src).unwrap();
    for sharing in [true, false] {
        vector(&f, &e, &p, sharing);
    }
    // A derive whose plan constant differs: the mismatch prints two Numbers.
    let src = "component App\n  state count = 0\n  derive d = 1\n  action go\n    count = 0\n  view\n    text \"hello\"\n";
    let f = contract_syntax::parse(src).unwrap();
    let e = contract_syntax::expand(&f).unwrap();
    let mut p = contract::compile(src).unwrap();
    let code = p.code.to_mut();
    let at = code.windows(8).position(|w| w == 1f64.to_le_bytes()).unwrap();
    code[at..at + 8].copy_from_slice(&2f64.to_le_bytes());
    vector(&f, &e, &p, true);
    // The then-branch jumps to the first instruction after it: an empty
    // else-branch, whose join equals the branch target.
    let (f, e, mut p) = read_only_plan_with_injected_store();
    for bytes in [
        vec![1, 1, 30, 13, 0, 0, 0, 3, 29, 13, 0, 0, 0, 4, 36, 40],
        vec![1, 1, 30, 13, 0, 0, 0, 3, 29, 12, 0, 0, 0, 4, 36, 40],
    ] {
        p.code.to_mut().clear();
        p.code.to_mut().extend_from_slice(&bytes);
        p.derives[0].body.len = bytes.len() as u32;
        p.actions[0].body.len = bytes.len() as u32;
        vector(&f, &e, &p, true);
    }
    // The audit's A5 (`n>vl_len` made `n>vl_len+1` in vl_pop_n): a List
    // of n over k pushed Units, with the stack full (k=n) and one short
    // (k=n-1). One short gives the same "underflow" either way, but A5
    // allocates n+1 words first, so it refuses at the smallest workspace.
    for n in [2u32, 1000] {
        for k in [n, n - 1] {
            let mut bytes = vec![3; k as usize];
            bytes.push(14);
            bytes.extend(n.to_le_bytes());
            bytes.extend([36, 40]);
            p.code.to_mut().clear();
            p.code.to_mut().extend_from_slice(&bytes);
            p.derives[0].body.len = bytes.len() as u32;
            p.actions[0].body.len = bytes.len() as u32;
            for sharing in [true, false] {
                vector(&f, &e, &p, sharing);
            }
        }
    }
    // The unshared weight cap (dag.lsrk `if weight<1000000`): a Concat
    // chain reaches weight 1,000,000, then Lists of 4,294 and 4,295 copies.
    // Summed without the check, the second passes u32::MAX.
    for n in [4294, 4295] {
        let mut r = Arena::new(false);
        let mut x = r.mk(DagNode::Number(1));
        for _ in 0..20 {
            x = r.mk(DagNode::Concat(x, x));
        }
        r.mk(DagNode::List(vec![x; n]));
        r.finish();
    }
}

use contract_validate::dag;
use dag::{BodyObs, DagArena, DagNode, EffectObs, NodeId};
use std::collections::{BTreeMap, BTreeSet};
fn wide(d: &mut Vec<u8>, n: usize) {
    word(d, n);
    word(d, (n as u64 >> 32) as usize);
}
fn quiet<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    // Expected panics are answers. Keep them off the transcript.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    std::panic::set_hook(hook);
    r.map_err(|err| {
        err.downcast_ref::<String>()
            .cloned()
            .or_else(|| err.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap()
    })
}
enum Out {
    Id(NodeId),
    Rows(BTreeMap<u32, NodeId>),
    Text(String),
}
// One arena transcript. Every expected byte comes from the Rust arena: the
// answer or the panic text, then `created` and every node pushed since the
// previous step, read back through the public node().
struct Arena {
    a: DagArena,
    t: Tape,
    cmds: Vec<u32>,
    d: Vec<u8>,
    nodes: usize,
    done: bool,
    last: NodeId,
}
impl Arena {
    fn new(sharing: bool) -> Self {
        let mut t = Tape::new(3);
        t.cells[65] = sharing as u32;
        Arena { a: DagArena::new(sharing), t, cmds: vec![], d: vec![], nodes: 0, done: false, last: NodeId(0) }
    }
    // created as the caller set it before the first command.
    fn with_created(sharing: bool, created: usize) -> Self {
        let mut r = Self::new(sharing);
        r.a.created = created;
        let [lo, hi] = Tape::id(NodeId(created));
        r.t.cells[67] = lo;
        r.t.cells[68] = hi;
        r
    }
    fn ids(xs: &[NodeId]) -> Vec<u32> {
        xs.iter().flat_map(|x| Tape::id(*x)).collect()
    }
    fn len(&self) -> usize {
        let mut n = self.nodes;
        while quiet(|| {
            self.a.node(NodeId(n));
        })
        .is_ok()
        {
            n += 1;
        }
        n
    }
    fn step(&mut self, cmd: Vec<u32>, f: impl FnOnce(&mut DagArena) -> Out) {
        assert!(!self.done, "K stops at the first panic");
        let row = self.t.row(&cmd);
        self.cmds.push(row);
        let r = quiet(|| f(&mut self.a));
        let mut out = vec![];
        match r {
            Ok(Out::Id(id)) => {
                self.last = id;
                word(&mut out, 0);
                wide(&mut out, id.0);
            }
            Ok(Out::Rows(m)) => {
                word(&mut out, 0);
                for (k, id) in m {
                    word(&mut out, 1);
                    word(&mut out, k as usize);
                    wide(&mut out, id.0);
                }
                word(&mut out, 0);
            }
            Ok(Out::Text(s)) => {
                word(&mut out, 0);
                text(&mut out, &s);
            }
            Err(msg) => {
                // A panic replaces everything K answered for earlier steps.
                word(&mut out, u32::MAX as usize);
                text(&mut out, &msg);
                self.d.clear();
                self.done = true;
            }
        }
        self.d.extend(out);
        wide(&mut self.d, self.a.created);
        let end = self.len();
        word(&mut self.d, end - self.nodes);
        for i in self.nodes..end {
            let v = self.a.node(NodeId(i));
            let mut u = Tape::new(0);
            let r = u.dag_node(v) as usize;
            word(&mut self.d, u.cells[r] as usize);
            if let DagNode::Str(s) = v {
                text(&mut self.d, s);
            } else {
                word(&mut self.d, u.cells[r + 1] as usize);
            }
            word(&mut self.d, u.cells[r + 2] as usize);
            let xs = u.cells[r + 3] as usize;
            let n = u.cells[xs] as usize;
            word(&mut self.d, n);
            for j in 0..2 * n {
                word(&mut self.d, u.cells[xs + 1 + j] as usize);
            }
        }
        self.nodes = end;
    }
    fn mk(&mut self, v: DagNode) -> NodeId {
        let row = self.t.dag_node(&v);
        self.step(vec![0, row], |a| Out::Id(a.mk(v)));
        self.last
    }
    fn ternary(&mut self, c: usize, x: usize, y: usize) {
        let (c, x, y) = (NodeId(c), NodeId(x), NodeId(y));
        let mut cmd = vec![1];
        cmd.extend(Self::ids(&[c, x, y]));
        self.step(cmd, |a| Out::Id(a.mk_ternary(c, x, y)));
    }
    fn and(&mut self, x: usize, y: usize) {
        let (x, y) = (NodeId(x), NodeId(y));
        let mut cmd = vec![2];
        cmd.extend(Self::ids(&[x, y]));
        self.step(cmd, |a| Out::Id(a.mk_and(x, y)));
    }
    fn not(&mut self, x: usize) {
        let x = NodeId(x);
        let mut cmd = vec![3];
        cmd.extend(Self::ids(&[x]));
        self.step(cmd, |a| Out::Id(a.mk_not(x)));
    }
    fn node(&mut self, x: usize) {
        let x = NodeId(x);
        let mut cmd = vec![4];
        cmd.extend(Self::ids(&[x]));
        // node() answers with the ID it was given when the node exists.
        self.step(cmd, |a| {
            a.node(x);
            Out::Id(x)
        });
    }
    fn merge(&mut self, c: usize, maps: [&BTreeMap<u32, NodeId>; 3]) {
        let c = NodeId(c);
        let mut cmd = vec![5];
        cmd.extend(Self::ids(&[c]));
        for m in maps {
            cmd.push(self.t.writes(m));
        }
        self.step(cmd, |a| Out::Rows(a.merge_writes(c, maps[0], maps[1], maps[2])));
    }
    fn equal(&mut self, x: &BodyObs, y: &BodyObs, declared: &BTreeSet<u32>) {
        let cmd = vec![6, self.t.obs(x), self.t.obs(y), self.t.list(declared.iter().copied())];
        self.step(cmd, |a| Out::Text(a.structurally_equal(x, y, declared).err().unwrap_or_default()));
    }
    fn finish(mut self) {
        let cmds = std::mem::take(&mut self.cmds);
        self.t.cells[66] = self.t.list(cmds);
        record(self.t.finish(), self.d);
    }
}
fn obs(ret: usize) -> BodyObs {
    BodyObs {
        return_val: NodeId(ret),
        writes: BTreeMap::new(),
        effects: vec![],
        write_allowlist_ok: true,
        instructions: 0,
        dag_nodes: 0,
    }
}
fn dag_vectors(sharing: bool) {
    use DagNode::*;
    let mut r = Arena::new(sharing);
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
        r.mk(v);
    }
    if sharing {
        let future = NodeId(r.nodes + 1);
        for v in [Some(future), Slot(919), Some(future)] {
            r.mk(v);
        }
    }
    for [k, x, y, z] in [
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
        match k {
            1 => r.ternary(x, y, z),
            2 => r.and(x, y),
            _ => r.not(x),
        }
    }
    let base = BTreeMap::from([(1, NodeId(0)), (2, NodeId(1))]);
    let yes = BTreeMap::from([(1, NodeId(1)), (2, NodeId(2)), (3, NodeId(1))]);
    let no = BTreeMap::from([(1, NodeId(2))]);
    r.merge(0, [&base, &yes, &no]);
    let mut left = obs(0);
    left.writes = base.clone();
    for k in 0..11 {
        let mut left = left.clone();
        if (6..=8).contains(&k) {
            left.effects
                .push((NodeId(1), EffectObs::Command("say".into(), vec![NodeId(0)])));
        }
        let mut right = left.clone();
        let mut declared = BTreeSet::from([1, 2]);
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
        r.equal(&left, &right, &declared);
    }
    if sharing {
        // 31*0+31 and 31*1+0 collide even though the lists differ.
        r.mk(List(vec![NodeId(0), NodeId(31)]));
        r.mk(List(vec![NodeId(1), NodeId(0)]));
    }
    // Double the unshared subtree until both weight caps take effect.
    let mut previous = NodeId(0);
    for _ in 0..32 {
        previous = r.mk(Binary(2, previous, previous));
    }
    r.finish();
}

// Audit V-F1, V-F2 and the boundaries around them. IDs past the node count
// are legal references until Rust indexes its tables with them.
fn arena_edges() {
    use DagNode::*;
    let far = 1usize << 32;
    let start = |sharing: bool, first: DagNode| {
        let mut r = Arena::new(sharing);
        r.mk(first);
        r
    };
    let writes = |id: usize| BTreeMap::from([(0, NodeId(id))]);
    for sharing in [true, false] {
        // Writes, effects and returns compare public IDs.
        for (x, y) in [(99, 100), (0, 99), (99, 99), (5, far | 5), (far, far)] {
            let mut r = start(sharing, Unit);
            let (mut a, mut b) = (obs(0), obs(0));
            a.writes = writes(x);
            b.writes = writes(y);
            r.equal(&a, &b, &BTreeSet::from([0]));
            let (mut a, mut b) = (obs(0), obs(0));
            a.effects.push((NodeId(x), EffectObs::Refresh(0)));
            b.effects.push((NodeId(y), EffectObs::Refresh(0)));
            r.equal(&a, &b, &BTreeSet::new());
            let (mut a, mut b) = (obs(0), obs(0));
            a.effects.push((NodeId(0), EffectObs::Send(1, "ev".into(), vec![NodeId(x), NodeId(0)])));
            b.effects.push((NodeId(0), EffectObs::Send(1, "ev".into(), vec![NodeId(y), NodeId(0)])));
            r.equal(&a, &b, &BTreeSet::new());
            let (mut a, mut b) = (obs(0), obs(0));
            a.effects.push((NodeId(0), EffectObs::Command("go".into(), vec![NodeId(x)])));
            b.effects.push((NodeId(0), EffectObs::Command("go".into(), vec![NodeId(y)])));
            r.equal(&a, &b, &BTreeSet::new());
            // Equal unbuilt returns are never looked up.
            r.equal(&obs(x), &obs(x), &BTreeSet::new());
            r.finish();
        }
        // A differing return looks both nodes up: left first, then right.
        for (x, y) in [(0, 1), (1, 0), (0, 99), (far, 0)] {
            let mut r = start(sharing, Unit);
            r.equal(&obs(x), &obs(y), &BTreeSet::new());
            r.finish();
        }
        // node() at the count, just past it and past 2^32.
        for id in [0, 1, 2, far, far | 1, usize::MAX] {
            let mut r = start(sharing, Unit);
            r.mk(Slot(1));
            r.node(id);
            r.finish();
        }
        // Ternary: equal branches return before the condition is read.
        for (c, x, y) in [
            (0, 99, 99),
            (0, far, far),
            (0, 0xffff_ffff, 0xffff_ffff),
            (99, 1, 1),
            (1, 99, 100),
            (2, 99, 100),
            (2, 99, 2),
            (2, 0, 99),
            (0, 99, 100),
            (0, far, 5),
            (99, 1, 2),
            (far, 1, 2),
        ] {
            let mut r = start(sharing, Slot(0));
            r.mk(Bool(true));
            r.mk(Bool(false));
            r.ternary(c, x, y);
            if !r.done {
                r.ternary(c, x, y);
            }
            r.finish();
        }
        // And: Bool(false) is pushed before either operand is read.
        for (x, y) in [(0, 99), (99, 0), (1, 99), (99, 99), (0, far), (2, 0)] {
            let mut r = start(sharing, Bool(true));
            r.mk(Slot(4));
            r.and(x, y);
            r.finish();
        }
        for x in [0, 1, 2, 99, far] {
            let mut r = start(sharing, Bool(true));
            r.mk(Slot(4));
            r.not(x);
            r.finish();
        }
        // Merges with unbuilt values and conditions.
        for (c, x, y) in [(0, 99, 100), (0, 99, 99), (1, 99, 100), (99, 5, 5), (99, 5, 6), (far, 5, 6), (0, far, far | 1)] {
            let mut r = start(sharing, Bool(true));
            r.mk(Slot(4));
            let empty = BTreeMap::new();
            r.merge(c, [&empty, &writes(x), &writes(y)]);
            if !r.done {
                r.merge(c, [&writes(x), &writes(y), &empty]);
            }
            if !r.done {
                r.merge(c, [&writes(x), &empty, &BTreeMap::from([(7, NodeId(y))])]);
            }
            r.finish();
        }
        // Children past the count: kept when shared, indexed when not.
        for v in [
            Some(NodeId(99)),
            Unary(1, NodeId(far)),
            Binary(0, NodeId(0), NodeId(1)),
            Binary(0, NodeId(1), NodeId(2)),
            Binary(0, NodeId(0), NodeId(far)),
            Concat(NodeId(far), NodeId(0)),
            Ternary(NodeId(0), NodeId(0), NodeId(1)),
            List(vec![NodeId(0), NodeId(0), NodeId(7)]),
            Record(3, vec![NodeId(far | 3)]),
            StdlibCall(2, vec![NodeId(0), NodeId(1)]),
            Field(NodeId(1), 2),
        ] {
            let mut r = start(sharing, Unit);
            r.mk(v.clone());
            if !r.done {
                r.mk(v);
                r.node(1);
            }
            r.finish();
        }
        created_vectors(sharing);
        // Weights near both caps.
        let mut r = Arena::with_created(sharing, 9_999_990);
        let mut previous = r.mk(Unit);
        for _ in 0..5 {
            previous = r.mk(Binary(2, previous, previous));
        }
        r.finish();
    }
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

// V-F3: names resolve while decoding and record types while executing.
// An ID past its pool panics in Rust with the pool's own text.
fn pool_vectors() {
    let (f, mut e, mut p) = read_only_plan_with_injected_store();
    e.root.derives.clear();
    for code in [
        vec![2, 0x43, 0x43, 4, 2, 0x41, 2, 2, 0x40, 4, 0x41],
        vec![2, 4, 0, 0, 0],
        vec![2, 3, 0, 0, 0, 40],
        vec![2, 255, 255, 255, 255],
        vec![35, 4, 0, 0, 0],
        vec![41, 0, 0, 0, 0, 4, 0, 0, 0, 0],
        vec![13, 1, 0, 0, 0],
        vec![13, 255, 255, 255, 255],
        vec![13, 1, 0, 0, 0, 0xff],
        vec![3, 4, 35, 1, 0, 0, 0, 2, 0, 40],
        vec![3, 4, 41, 0, 0, 0, 0, 1, 0, 0, 0, 2, 0, 40],
    ] {
        p.code.to_mut().clear();
        p.code.to_mut().extend_from_slice(&code);
        p.actions[0].body.len = code.len() as u32;
        for sharing in [true, false] {
            if let Err(msg) = quiet(|| vector(&f, &e, &p, sharing)) {
                let mut d = vec![];
                word(&mut d, u32::MAX as usize);
                text(&mut d, &msg);
                record(plan_input(&e, &p, sharing), d);
            }
        }
    }
    table_vectors();
}

fn checked(f: &contract_syntax::File, e: &contract_syntax::Expanded, p: &Plan) {
    for sharing in [true, false] {
        if let Err(msg) = quiet(|| vector(f, e, p, sharing)) {
            let mut d = vec![];
            word(&mut d, u32::MAX as usize);
            text(&mut d, &msg);
            record(plan_input(e, p, sharing), d);
        }
    }
}

// Table rows hold IDs and ranges as the Plan holds them. PlanIdx reads
// every slot, derive, resource and mutation name and each slot's type
// first; an action's name is read only while searching for it, then its
// write set; a body's code range is sliced even when its AST failed.
fn table_vectors() {
    use exact_plan::{MutationMode, MutationsRow, ResourcesRow, SlotsId, StrId, TypesId, WritesRow};
    let (f, e, base) = read_only_plan_with_injected_store();
    let far = StrId(base.strings.len() as u32);
    let edits: Vec<Box<dyn Fn(&mut Plan)>> = vec![
        Box::new(|p| p.slots[0].name = far),
        Box::new(|p| p.slots[0].ty = TypesId(1)),
        Box::new(|p| p.slots[0].ty = TypesId(u32::MAX)),
        Box::new(|p| p.derives[0].name = far),
        Box::new(|p| p.derives[0].name = StrId(u32::MAX)),
        Box::new(|p| {
            p.resources.push(ResourcesRow { name: far, ..resource(p.slots[0].name) });
        }),
        Box::new(|p| {
            let n = p.slots[0].name;
            p.mutations.push(MutationsRow { name: far, slot: SlotsId(0), ty: TypesId(0), refreshes: Default::default(), then: None, mode: MutationMode::Queue });
            p.mutations.push(MutationsRow { name: n, slot: SlotsId(0), ty: TypesId(0), refreshes: Default::default(), then: None, mode: MutationMode::Queue });
        }),
        // A bad action name before the match panics; after it, it is not read.
        Box::new(|p| {
            let mut row = p.actions[0].clone();
            row.name = far;
            p.actions.insert(0, row);
        }),
        Box::new(|p| {
            let mut row = p.actions[0].clone();
            row.name = far;
            p.actions.push(row);
        }),
        Box::new(|p| p.actions[0].writes.len = 1),
        Box::new(|p| {
            p.writes.push(WritesRow { slot: SlotsId(0) });
            p.actions[0].writes.len = 2;
        }),
        Box::new(|p| {
            p.writes.push(WritesRow { slot: SlotsId(7) });
            p.actions[0].writes.len = 1;
        }),
        Box::new(|p| {
            p.actions[0].writes.start = u32::MAX;
            p.actions[0].writes.len = 1;
        }),
        Box::new(|p| p.actions[0].writes.start = u32::MAX),
        Box::new(|p| p.derives[0].body.len += 1),
        Box::new(|p| p.derives[0].body.offset = p.code.len() as u32),
        Box::new(|p| p.derives[0].body.offset = p.code.len() as u32 + 1),
        Box::new(|p| {
            p.derives[0].body.offset = u32::MAX;
            p.derives[0].body.len = 1;
        }),
        Box::new(|p| p.actions[0].body.offset = u32::MAX),
        Box::new(|p| p.actions[0].body.len = u32::MAX),
        // An end that wraps below a start inside the code: the debug build
        // panics on the add, a wrapping build names both indices.
        Box::new(|p| {
            p.derives[0].body.offset = 1;
            p.derives[0].body.len = u32::MAX;
        }),
        Box::new(|p| {
            p.actions[0].body.offset = 2;
            p.actions[0].body.len = u32::MAX - 1;
        }),
    ];
    for edit in &edits {
        let mut p = base.clone();
        edit(&mut p);
        checked(&f, &e, &p);
    }
    // An AST the validator cannot evaluate still decodes its VM body.
    let span = e.root.derives[0].expr.span();
    for code in [vec![2, 9, 0, 0, 0, 40], vec![4, 40], vec![13, 3, 0, 0, 0]] {
        let mut e = e.clone();
        e.root.derives[0].expr = Expr::Call("nope".into(), vec![], span);
        let mut p = base.clone();
        let offset = p.code.len() as u32;
        p.code.to_mut().extend_from_slice(&code);
        p.derives[0].body = exact_plan::Code { offset, len: code.len() as u32 };
        checked(&f, &e, &p);
    }
}

fn resource(name: exact_plan::StrId) -> exact_plan::ResourcesRow {
    exact_plan::ResourcesRow {
        name,
        source: name,
        args: Default::default(),
        context: 0,
        ty: exact_plan::TypesId(0),
        initial: Default::default(),
        initial_args: Default::default(),
        reader: false,
        placeholder: None,
        placeholder_value: Default::default(),
        each: Default::default(),
        transient: false,
        keep: false,
        gate: Default::default(),
    }
}

// Programs through the real compiler: operands popped in order for lists,
// calls and commands of two to four arguments, and a list long enough for
// the intern hash to wrap.
fn compiled_vectors() {
    for (derive, body) in [
        ("[count, 1, label.length, 3, 4, 5, 6, 7, 8]", "setRangeText(\"a\", label, count, 2)"),
        ("max(count, 2) - min(1, count)", "setSelectionRange(\"a\", count, 3)"),
        ("[label, \"x\", label.slice(1, count)]", "format(label, count)"),
        ("sum([count, 2, 3]) + label.indexOf(\"b\")", "if count > 1\n      copyText(label)\n    else\n      setPageZoom(count)"),
        ("label.startsWith(\"a\") ? count : 0", "let t = [count, 2]\n    count = t.length"),
    ] {
        let src = format!("component App\n  state count = 0\n  state label = \"\"\n  derive d = {derive}\n  action go\n    {body}\n  view\n    text label\n");
        let f = contract_syntax::parse(&src).unwrap();
        let e = contract_syntax::expand(&f).unwrap();
        let p = contract::compile(&src).unwrap();
        for sharing in [true, false] {
            vector(&f, &e, &p, sharing);
        }
    }
}

// created is a public usize. Shared: += 1, which overflows at the top.
// Unshared: saturating, then capped at ten million.
fn created_vectors(sharing: bool) {
    use DagNode::*;
    let far = 1usize << 32;
    for created in [
        0,
        9_999_999,
        10_000_000,
        10_000_001,
        u32::MAX as usize,
        far,
        far + 1,
        usize::MAX - 1,
        usize::MAX,
    ] {
        let mut r = Arena::with_created(sharing, created);
        r.mk(Unit);
        if !r.done {
            r.mk(Unit);
        }
        if !r.done {
            r.mk(Slot(1));
        }
        if !r.done {
            r.mk(List(vec![NodeId(0), NodeId(0)]));
        }
        r.finish();
    }
}
