// Seeded differential of every certify entry (R11, R12). Components are
// composed from the grammar the certifier reads and run property by property
// through one CertifySession, so cache hits, misses and index growth are
// compared too; requires_discharged runs for every action with requires.
// Each accepted certificate is then serialized, corrupted and decoded the
// way serde would before validate. Random linear systems go through Rust's
// private Farkas solver and bound inference, where a debug overflow panic
// is the expected result. Stock Rust runs in the dev profile; K is loaded
// from the shared library named on the command line. The first difference
// is printed with its seed and the run fails.
use contract_certify::{requires_discharged, CertVerdict, CertifySession};
use contract_certify_validator::{
    validate, ArithOp, CertNode, Certificate, LinearIneq,
};
use std::ffi::{c_char, c_void, CString};
include!("project.inc");
include!("arb.inc");
#[path = "../src/farkas.rs"]
mod reference;

#[repr(C)]
#[derive(Clone, Copy)]
struct Sl {
    ptr: *const u8,
    len: u32,
}
type RunFn = unsafe extern "C" fn(Sl, Sl, Sl, Sl, Sl, Sl, Sl, *mut u32) -> u32;
extern "C" {
    fn dlopen(path: *const c_char, flag: i32) -> *mut c_void;
    fn dlsym(h: *mut c_void, name: *const c_char) -> *mut c_void;
}
fn sl<T>(v: &mut [T]) -> Sl {
    Sl { ptr: v.as_mut_ptr() as *const u8, len: v.len() as u32 }
}

// The adapter's protocol: double the workspaces on a refusal, double only
// the cache when K reports it full.
// `fuzz LIB TOTAL SEED wrap`, built with the `wrap` profile (overflow-checks
// off), compares every entry with request cell 78 set: where the debug
// build panics on an i128 overflow, Rust and K both wrap.
static WRAP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn k_run(run: RunFn, input: &[u8], cache: &mut Vec<u8>) -> Result<Vec<u8>, String> {
    let mut input = input.to_vec();
    if WRAP.load(std::sync::atomic::Ordering::Relaxed) {
        input[312] = 1;
    }
    let input = &input[..];
    let mut cap = input.len().max(4096);
    loop {
        if cache.is_empty() {
            cache.resize(cap, 0);
        }
        let (mut h, mut check) = (vec![0u32; cap], vec![0u32; cap]);
        let (mut tmp, mut errors, mut d) = (vec![0u8; cap], vec![0u8; cap], vec![0u8; cap]);
        let mut n = 0u32;
        let st = unsafe {
            run(
                Sl { ptr: input.as_ptr(), len: input.len() as u32 },
                sl(&mut h),
                sl(&mut check),
                sl(&mut tmp),
                sl(&mut errors),
                sl(cache),
                sl(&mut d),
                &mut n,
            )
        };
        if st != 0 {
            return Err(format!("K trap status {st}"));
        }
        match n {
            0xFFFF_FFFD => {
                let grown = cache.len() * 2;
                cache.resize(grown, 0);
            }
            u32::MAX => cap *= 2,
            _ => {
                d.truncate(n as usize);
                return Ok(d);
            }
        }
        if cap > 1 << 26 || cache.len() > 1 << 28 {
            return Err("K refused every workspace".into());
        }
    }
}

// -0.0, both infinities, NaN with either sign, subnormals and the smallest
// normal, and an exact tie between two shortest decimals (Rust rounds it
// up), written over number literals of a parsed component.
const SPECIAL: [f64; 10] = [-0.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN, -f64::NAN, 5e-324, -5e-324, 2.2250738585072014e-308, 0.0, 1125899906842624.25];
fn special_expr(e: &mut contract_syntax::Expr, r: &mut Rng) -> usize {
    use contract_syntax::Expr as E;
    match e {
        E::Number(n, _) if r.chance(2) => {
            *n = SPECIAL[r.below(SPECIAL.len())];
            1
        }
        E::Some(x, _) | E::Unary(_, x, _) | E::Member(x, _, _) | E::NamedArg(_, x, _) | E::Typed(x, _, _) => special_expr(x, r),
        E::Binary(_, a, b, _) => special_expr(a, r) + special_expr(b, r),
        E::Ternary(a, b, c, _) => special_expr(a, r) + special_expr(b, r) + special_expr(c, r),
        E::List(xs, _) | E::Call(_, xs, _) => xs.iter_mut().map(|x| special_expr(x, r)).sum(),
        _ => 0,
    }
}
fn special_stmts(body: &mut [contract_syntax::Stmt], r: &mut Rng) -> usize {
    use contract_syntax::Stmt as S;
    let mut n = 0;
    for s in body {
        n += match s {
            S::Let { expr, .. } | S::Assign { expr, .. } => special_expr(expr, r),
            S::Command { args, .. } | S::Send { args, .. } => args.iter_mut().map(|x| special_expr(x, r)).sum(),
            S::If { cond, then, otherwise, .. } => special_expr(cond, r) + special_stmts(then, r) + special_stmts(otherwise, r),
            S::Call { args, body, .. } => args.iter_mut().map(|x| special_expr(x, r)).sum::<usize>() + special_stmts(body, r),
            _ => 0,
        };
    }
    n
}
fn special_component(c: &mut Component, r: &mut Rng) -> usize {
    let mut n = 0;
    for b in c.states.iter_mut().chain(c.derives.iter_mut()) {
        n += special_expr(&mut b.expr, r);
    }
    for a in &mut c.actions {
        n += a.requires.iter_mut().map(|q| special_expr(&mut q.expr, r)).sum::<usize>();
        n += special_stmts(&mut a.body, r);
    }
    for p in &mut c.properties {
        for l in &mut p.lines {
            if let PropertyForm::Expr(e) = &mut l.form {
                n += special_expr(e, r);
            }
        }
    }
    n
}

// Request op 5: K renders the Debug text the CacheKey hashes from the
// adapter's tape; it must equal format!("{:?}") byte for byte.
fn debug_text(run: RunFn, kind: u32, tape: Vec<u8>, want: String, seed: u64, i: usize) {
    let mut t = Tape::new(5);
    t.cells[65] = kind;
    t.raw = tape;
    let got = k_run(run, &t.finish(), &mut vec![]);
    if got.as_ref() != Ok(&want.as_bytes().to_vec()) {
        fail(&format!("debug text kind {kind}"), seed, i, &want, want.as_bytes(), &got);
    }
}
fn debug_component(run: RunFn, c: &Component, seed: u64, i: usize) {
    let mut tape = vec![];
    c.put(&mut tape);
    debug_text(run, 0, tape, format!("{c:?}"), seed, i);
}
fn debug_property(run: RunFn, p: &PropertyDecl, seed: u64, i: usize) {
    let mut tape = vec![];
    p.put(&mut tape);
    debug_text(run, 1, tape, format!("{p:?}"), seed, i);
}

fn word(d: &mut Vec<u8>, n: usize) {
    d.extend((n as u32).to_le_bytes());
}
fn blob(d: &mut Vec<u8>, s: &[u8]) {
    word(d, s.len());
    d.extend(s);
}
fn quiet<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|err| {
        err.downcast_ref::<String>()
            .cloned()
            .or_else(|| err.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap()
    })
}

// Rust's results in the words K publishes (as in main.rs).
fn put_str(d: &mut Vec<u8>, s: &str) {
    blob(d, s.as_bytes());
}
fn put_pair(d: &mut Vec<u8>, (a, b): (i128, i128)) {
    d.extend(a.to_le_bytes());
    d.extend(b.to_le_bytes());
}
fn put_node(d: &mut Vec<u8>, n: &CertNode) {
    match n {
        CertNode::Farkas(w) => {
            word(d, 0);
            word(d, w.len());
            for (i, x) in w {
                d.extend((*i as u64).to_le_bytes());
                d.extend(x.to_le_bytes());
            }
        }
        CertNode::Equality(a, b) => {
            word(d, 1);
            put_str(d, a);
            put_str(d, b);
        }
        CertNode::BoolContradiction(a) => {
            word(d, 2);
            put_str(d, a);
        }
        CertNode::SafeArith(cs, inner) => {
            word(d, 3);
            word(d, cs.len());
            for c in cs {
                match c.op {
                    ArithOp::Add => word(d, 0),
                    ArithOp::Sub => word(d, 1),
                    ArithOp::MulConst(k) => {
                        word(d, 2);
                        d.extend(k.to_le_bytes());
                    }
                }
                put_str(d, &c.lhs_var);
                match &c.rhs_var {
                    Some(v) => {
                        word(d, 1);
                        put_str(d, v);
                    }
                    None => word(d, 0),
                }
                put_pair(d, c.lhs);
                put_pair(d, c.rhs);
                put_pair(d, c.out);
            }
            put_node(d, inner);
        }
        CertNode::CaseSplit(..) => unreachable!("certify emits no case split"),
        CertNode::FrameOnlyWrites { allowed, writes } => {
            word(d, 5);
            for xs in [allowed, writes] {
                word(d, xs.len());
                for x in xs {
                    put_str(d, x);
                }
            }
        }
    }
}
fn encode(c: &Certificate) -> Vec<u8> {
    let mut d = vec![];
    put_str(&mut d, &c.obligation);
    put_str(&mut d, &c.ir_digest);
    put_str(&mut d, &c.claim_digest);
    d.extend((c.step_limit as u64).to_le_bytes());
    word(&mut d, c.checker_version as usize);
    word(&mut d, c.domains.len());
    for v in &c.domains {
        put_str(&mut d, &v.name);
        word(&mut d, v.proven_finite as usize);
        word(&mut d, v.proven_integral as usize);
        match v.bounds {
            Some(b) => {
                word(&mut d, 1);
                put_pair(&mut d, b);
            }
            None => word(&mut d, 0),
        }
    }
    word(&mut d, c.base_ineqs.len());
    for iq in &c.base_ineqs {
        word(&mut d, iq.terms.len());
        for (v, k) in &iq.terms {
            put_str(&mut d, v);
            d.extend(k.to_le_bytes());
        }
        d.extend(iq.rhs.to_le_bytes());
    }
    word(&mut d, c.base_bools.len());
    for (v, b) in &c.base_bools {
        put_str(&mut d, v);
        word(&mut d, *b as usize);
    }
    for xs in [&c.base_eqs, &c.base_neqs] {
        word(&mut d, xs.len());
        for (a, b) in xs {
            put_str(&mut d, a);
            put_str(&mut d, b);
        }
    }
    put_node(&mut d, &c.root);
    d
}
fn answer(v: &CertVerdict) -> Vec<u8> {
    let mut d = vec![];
    match v {
        CertVerdict::Checked { certificates, vc_nodes_visited, steps_used, cached } => {
            word(&mut d, if *cached { 2 } else { 0 });
            word(&mut d, *vc_nodes_visited);
            d.extend((*steps_used as u64).to_le_bytes());
            for c in certificates {
                blob(&mut d, &encode(c));
            }
        }
        CertVerdict::Unknown { reason, vc_nodes_visited, steps_used } => {
            word(&mut d, 1);
            word(&mut d, *vc_nodes_visited);
            d.extend((*steps_used as u64).to_le_bytes());
            blob(&mut d, reason.as_bytes());
        }
    }
    d
}
fn json_answer(raw: &[u8]) -> Vec<u8> {
    match serde_json::from_slice::<Certificate>(raw) {
        Ok(c) => match validate(&c) {
            Ok(v) => [vec![0; 4], serde_json::to_vec(&(v.obligation, v.steps_checked)).unwrap()].concat(),
            Err(e) => [vec![1, 0, 0, 0], e.0.into_bytes()].concat(),
        },
        Err(_) => u32::MAX.wrapping_sub(1).to_le_bytes().to_vec(),
    }
}
fn wide(t: &mut Tape, n: i128) -> u32 {
    t.row(&[n as u32, (n >> 32) as u32, (n >> 64) as u32, (n >> 96) as u32])
}
// A Rust panic is the result [0xFFFF_FFFE, message] on every op.
fn crash(m: &str) -> Vec<u8> {
    let mut d = u32::MAX.wrapping_sub(1).to_le_bytes().to_vec();
    blob(&mut d, m.as_bytes());
    d
}
// Op 4 as main.rs's linear().
fn linear(rows: &[LinearIneq], name: &str, mut left: usize) -> (Vec<u8>, Vec<u8>, bool) {
    let mut t = Tape::new(4);
    let mut ids = vec![];
    for iq in rows {
        let mut terms = vec![];
        for (v, c) in &iq.terms {
            let pair = [t.text(v), wide(&mut t, *c)];
            terms.push(t.row(&pair));
        }
        let row = [t.list(terms), wide(&mut t, iq.rhs)];
        ids.push(t.row(&row));
    }
    t.cells[65] = t.list(ids);
    t.cells[66] = t.text(name);
    t.cells[73] = left as u32;
    t.cells[74] = ((left as u64) >> 32) as u32;
    let want = quiet(|| {
        let weights = reference::solve_farkas(rows, &mut left);
        let bounds = reference::infer_bounds(rows, name);
        (weights, bounds, left)
    });
    let (d, panicked) = match want {
        Err(m) => (crash(&m), true),
        Ok((weights, bounds, left)) => {
            let mut d = vec![0; 4];
            d.extend((left as u64).to_le_bytes());
            for b in [bounds.0, bounds.1] {
                word(&mut d, b.is_some() as usize);
                if let Some(x) = b {
                    d.extend(x.to_le_bytes());
                }
            }
            for (i, w) in weights.unwrap_or_default() {
                word(&mut d, i);
                d.extend(w.to_le_bytes());
            }
            (d, false)
        }
    };
    (t.finish(), d, panicked)
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn chance(&mut self, k: usize) -> bool {
        self.below(k) == 0
    }
    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[self.below(xs.len())]
    }
    fn big(&mut self) -> i128 {
        match self.below(8) {
            0 => 0,
            1 => self.below(7) as i128 - 3,
            2 => [i128::MAX, i128::MIN, i128::MAX - 1, i128::MIN + 1][self.below(4)],
            3 => (self.next() as i64) as i128,
            4 => (self.next() as i128) << 64 | self.next() as i128,
            5 => [9007199254740991, -9007199254740991, 1 << 62, 1 << 100][self.below(4)],
            _ => self.below(41) as i128 - 20,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Ty {
    Num,
    Bool,
    Str,
}
struct Gen {
    r: Rng,
    names: Vec<(String, Ty)>,
    after: bool,
}
impl Gen {
    fn var(&mut self, ty: Ty) -> Option<String> {
        let xs: Vec<&String> = self.names.iter().filter(|(_, t)| *t == ty).map(|(n, _)| n).collect();
        if xs.is_empty() {
            None
        } else {
            Some(xs[self.r.below(xs.len())].clone())
        }
    }
    fn literal(&mut self, ty: Ty) -> String {
        match ty {
            Ty::Num if !self.r.chance(4) => self.r.pick(&["0", "1", "2", "3", "5", "10", "100", "-1", "-2"]).into(),
            Ty::Num => self
                .r
                .pick(&[
                    "0", "1", "2", "3", "10", "100", "-1", "-5", "0.5", "2.5", "1e3", "255",
                    "9007199254740991", "9007199254740992", "4611686018427387904", "1e300",
                ])
                .into(),
            Ty::Bool => self.r.pick(&["true", "false"]).into(),
            Ty::Str => self.r.pick(&["\"a\"", "\"\"", "\"b c\"", "\"a\""]).into(),
        }
    }
    fn leaf(&mut self, ty: Ty) -> String {
        if self.after && ty != Ty::Bool && self.r.chance(4) {
            let state = self.r.pick(&["n0", "n1", "s0"]);
            if (ty == Ty::Num) == state.starts_with('n') {
                return format!("old({state})");
            }
        }
        if !self.r.chance(3) {
            if let Some(n) = self.var(ty) {
                return n;
            }
        }
        self.literal(ty)
    }
    fn expr(&mut self, ty: Ty, depth: usize) -> String {
        if depth == 0 || self.r.chance(3) {
            return self.leaf(ty);
        }
        let d = depth - 1;
        match ty {
            Ty::Num => match self.r.below(9) {
                0 => format!("-({})", self.expr(Ty::Num, d)),
                1 => format!("({} * {})", self.literal(Ty::Num), self.expr(Ty::Num, d)),
                2 => format!("({} * {})", self.expr(Ty::Num, d), self.expr(Ty::Num, d)),
                3 if self.r.chance(4) => format!("({} / {})", self.expr(Ty::Num, d), self.expr(Ty::Num, d)),
                4 if self.r.chance(4) => format!("max({}, {})", self.expr(Ty::Num, d), self.expr(Ty::Num, d)),
                5 | 6 => format!("({} - {})", self.expr(Ty::Num, d), self.expr(Ty::Num, d)),
                _ => format!("({} + {})", self.expr(Ty::Num, d), self.expr(Ty::Num, d)),
            },
            Ty::Bool => match self.r.below(8) {
                0 => format!("!{}", self.expr(Ty::Bool, d)),
                1 => format!("({} && {})", self.expr(Ty::Bool, d), self.expr(Ty::Bool, d)),
                2 => format!("({} || {})", self.expr(Ty::Bool, d), self.expr(Ty::Bool, d)),
                3 => {
                    let t = if self.r.chance(2) { Ty::Str } else { Ty::Bool };
                    let op = self.r.pick(&["==", "!="]);
                    format!("({} {op} {})", self.expr(t, d), self.expr(t, d))
                }
                _ => {
                    let op = self.r.pick(&["<", "<=", ">", ">=", "==", "!="]);
                    format!("({} {op} {})", self.expr(Ty::Num, d), self.expr(Ty::Num, d))
                }
            },
            Ty::Str => self.leaf(Ty::Str),
        }
    }
    fn block(&mut self, pad: usize, depth: usize, me: usize, out: &mut Vec<String>, locals: &mut usize) {
        let p = " ".repeat(pad);
        for _ in 0..1 + self.r.below(3) {
            match self.r.below(7) {
                0 | 1 | 2 => {
                    let (slot, ty) = [("n0", Ty::Num), ("n1", Ty::Num), ("b0", Ty::Bool), ("s0", Ty::Str)][self.r.below(4)];
                    let e = self.expr(ty, 2);
                    out.push(format!("{p}{slot} = {e}"));
                }
                3 => {
                    let ty = [Ty::Num, Ty::Bool][self.r.below(2)];
                    let e = self.expr(ty, 2);
                    let name = format!("t{locals}");
                    *locals += 1;
                    out.push(format!("{p}let {name} = {e}"));
                    self.names.push((name, ty));
                }
                4 if me > 0 => {
                    let callee = self.r.below(me);
                    let arg = self.expr(Ty::Num, 1);
                    out.push(format!("{p}a{callee}({arg})"));
                }
                _ if depth > 0 => {
                    let c = self.expr(Ty::Bool, 2);
                    out.push(format!("{p}if {c}:"));
                    let keep = self.names.len();
                    self.block(pad + 2, depth - 1, me, out, locals);
                    self.names.truncate(keep);
                    if self.r.chance(2) {
                        out.push(format!("{p}else:"));
                        self.block(pad + 2, depth - 1, me, out, locals);
                        self.names.truncate(keep);
                    }
                }
                _ => out.push(format!("{p}n0 = n0 + 1")),
            }
        }
    }
    fn program(&mut self) -> (String, Vec<String>) {
        let base = vec![("n0".to_string(), Ty::Num), ("n1".into(), Ty::Num), ("b0".into(), Ty::Bool), ("s0".into(), Ty::Str)];
        self.names = base.clone();
        self.after = false;
        let n0 = self.literal(Ty::Num);
        let mut out = vec![
            "component App:".to_string(),
            format!("  state n0: number = {n0}"),
            format!("  state n1: number = {}{}", self.r.pick(&["0", "1", "-3", "100", "n0"]), if self.r.chance(6) { " persist" } else { "" }),
            format!("  state b0: bool = {}", self.literal(Ty::Bool)),
            "  state s0: string = \"a\"".into(),
        ];
        if self.r.chance(3) {
            let e = self.expr(Ty::Num, 2);
            out.push(format!("  derive d0 = {e}"));
        }
        let actions = 1 + self.r.below(3);
        let mut params = vec![];
        for i in 0..actions {
            let pname = self.r.pick(&["p", "pre_n0", "q", "pre_p"]).to_string();
            out.push(format!("  action a{i}({pname}: number):"));
            params.push(pname.clone());
            self.names.push((pname, Ty::Num));
            // `requires (` starts a call statement, so the clause never
            // opens with a parenthesis.
            for _ in 0..if self.r.chance(4) { 0 } else { 1 + self.r.below(2) } {
                let op = self.r.pick(&["<", "<=", ">", ">=", "==", "!="]);
                let (a, b) = (self.leaf(Ty::Num), self.expr(Ty::Num, 1));
                out.push(match self.r.below(3) {
                    0 => format!("    requires {a} {op} {b}"),
                    1 => format!("    requires {a} {op} {b} && n0 >= 0"),
                    _ => format!("    requires !b0 || {a} {op} {b}"),
                });
            }
            let mut locals = 0;
            self.block(4, 2, i, &mut out, &mut locals);
            self.names = base.clone();
        }
        for k in 0..1 + self.r.below(4) {
            match self.r.below(20) {
                0..=2 => {
                    // Templates that usually hold reach the certificate paths.
                    out.push(format!("  always \"p{k}\":"));
                    let e = self.r.pick(&[
                        "n1 == n1", "b0 == b0", "n0 + 1 > n0", "n0 - n0 == 0", "s0 == s0",
                        "b0 || !b0", "!(n0 < n0)", "n0 * 2 >= n0 + n0", "n1 <= n1 + 1 && n1 >= n1 - 1",
                    ]);
                    out.push(format!("    expect {e}"));
                }
                3..=9 => {
                    out.push(format!("  always \"p{k}\":"));
                    for _ in 0..1 + self.r.below(2) {
                        let depth = 1 + self.r.below(3);
                        let e = self.expr(Ty::Bool, depth);
                        out.push(format!("    expect {e}"));
                    }
                }
                10..=17 => {
                    let a = if self.r.chance(10) { actions } else { self.r.below(actions) };
                    out.push(format!("  after \"a{a}\" \"p{k}\":"));
                    self.after = true;
                    for _ in 0..1 + self.r.below(2) {
                        if self.r.chance(4) {
                            let xs: Vec<&str> = ["n0", "n1", "b0", "s0"].into_iter().filter(|_| self.r.chance(2)).collect();
                            out.push(if xs.is_empty() { "    writes none".into() } else { format!("    only writes {}", xs.join(" ")) });
                        } else {
                            let depth = 1 + self.r.below(3);
                        let e = self.expr(Ty::Bool, depth);
                            out.push(format!("    expect {e}"));
                        }
                    }
                    self.after = false;
                }
                18 => {
                    out.push(format!("  after clock \"p{k}\":"));
                    out.push(if self.r.chance(2) { "    writes none".into() } else { "    expect n0 >= 0".into() });
                }
                _ => {
                    out.push(format!("  always \"p{k}\":"));
                    out.push(format!("    expect state n0 {}", self.r.pick(&[">= 0", "<= 10", "== 1", "whole"])));
                }
            }
        }
        out.push("  view:".into());
        if self.r.chance(3) {
            out.push("    column:".into());
            out.push(format!("      button press=a{}:", self.r.below(actions)));
            out.push("        text \"go\"".into());
        } else {
            out.push("    text \"a\"".into());
        }
        (out.join("\n") + "\n", params)
    }
}

// One corruption of a serialized certificate.
fn corrupt(r: &mut Rng, s: &mut Vec<u8>) {
    if s.is_empty() {
        s.push(b'{');
        return;
    }
    let at = r.below(s.len());
    match r.below(12) {
        0 => s[at] ^= 1 << r.below(8),
        1 => s[at] = r.pick(&["{", "}", "[", "]", ",", ":", "\"", "0", "-", "1", "e", "n", "t", " ", "\\"]).as_bytes()[0],
        2 => {
            s.remove(at);
        }
        3 => s.truncate(at),
        4 | 5 => {
            // Replace a number with another one.
            let digits = |b: u8| b.is_ascii_digit() || b == b'-';
            if let Some(start) = (at..s.len()).find(|&i| digits(s[i])) {
                let end = (start..s.len()).find(|&i| !digits(s[i])).unwrap_or(s.len());
                let v = match r.below(8) {
                    0 => r.big().to_string(),
                    1 => "1.5".into(),
                    2 => "1e2".into(),
                    3 => "-0".into(),
                    4 => "340282366920938463463374607431768211456".into(),
                    5 => "18446744073709551616".into(),
                    6 => "9007199254740992".into(),
                    _ => (r.below(5) as i64 - 1).to_string(),
                };
                s.splice(start..end, v.into_bytes());
            }
        }
        6 => {
            // Replace a string's contents.
            if let Some(start) = (at..s.len()).find(|&i| s[i] == b'"') {
                if let Some(end) = (start + 1..s.len()).find(|&i| s[i] == b'"') {
                    let v = r.pick(&["", "x", "pre_n0", "\\u0041", "\\ud800", "é", "$t", "frame", "Add", "Sub", "MulConst", "Farkas"]);
                    s.splice(start + 1..end, v.bytes());
                }
            }
        }
        7 => {
            let b = r.below(s.len());
            s.swap(at, b);
        }
        8 => {
            let v = r.pick(&["true", "false", "null", "[]", "{}", "0", "\"\"", ",", " "]);
            s.splice(at..at, v.bytes());
        }
        9 => {
            let a = r.below(s.len());
            let b = (a + 1 + r.below(64)).min(s.len());
            let piece = s[a..b].to_vec();
            s.splice(at..at, piece);
        }
        10 => {
            // Duplicate a key: serde keeps the last, a Vec field errors.
            let key = r.pick(&["\"step_limit\":", "\"checker_version\":", "\"root\":", "\"domains\":", "\"obligation\":"]);
            if let Some(i) = s.windows(key.len()).position(|w| w == key.as_bytes()) {
                let end = s[i..].iter().position(|&b| b == b',').map_or(s.len(), |e| i + e + 1);
                let piece = s[i..end].to_vec();
                s.splice(i..i, piece);
            }
        }
        _ => {
            let n = 1 + r.below(130);
            let v = if r.chance(2) { "[".repeat(n) + &"]".repeat(n) } else { "{\"a\":".repeat(n) + "0" + &"}".repeat(n) };
            s.splice(at..at, v.into_bytes());
        }
    }
}

fn fail(what: &str, seed: u64, i: usize, src: &str, want: &[u8], got: &Result<Vec<u8>, String>) -> ! {
    eprintln!(
        "DIFF {what} seed {seed} input {i}\n{src}\nrust {:?}\nk    {:?}",
        String::from_utf8_lossy(want),
        got.as_ref().map(|d| String::from_utf8_lossy(d).into_owned())
    );
    std::process::exit(1)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let lib = CString::new(args.next().expect("K shared library")).unwrap();
    let total: usize = args.next().map_or(1_000_000, |s| s.parse().unwrap());
    let seed: u64 = args.next().map_or(0x5eed_cc00_1234_0001, |s| s.parse().unwrap());
    let run: RunFn = unsafe {
        let h = dlopen(lib.as_ptr(), 2);
        assert!(!h.is_null(), "dlopen failed");
        let f = dlsym(h, c"laser_cc_run".as_ptr());
        assert!(!f.is_null(), "no laser_cc_run");
        std::mem::transmute(f)
    };
    std::panic::set_hook(Box::new(|_| {}));
    if args.next().as_deref() == Some("wrap") {
        let wraps = std::panic::catch_unwind(|| std::hint::black_box(i128::MAX) + std::hint::black_box(1)).is_ok();
        assert!(wraps, "`fuzz ... wrap` needs a build without overflow checks");
        WRAP.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    let mut g = Gen { r: Rng(seed), names: vec![], after: false };
    let (mut props, mut reqs, mut docs, mut systems) = (0usize, 0usize, 0usize, 0usize);
    let (mut programs, mut rejected, mut checked, mut hits, mut rust_panics) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let (mut accepted, mut refused, mut decoded) = (0usize, 0usize, 0usize);
    let (mut debugs, mut parsed_debugs, mut specials) = (0usize, 0usize, 0usize);
    let mut certs: Vec<Vec<u8>> = vec![];
    let mut reasons = std::collections::BTreeMap::<String, usize>::new();
    while props < total || reqs < total || docs < total || systems < total || debugs < total {
        // Seeded values reach every variant and field of the 49 types the
        // CacheKey's Debug text covers; components stay shallow to bound size.
        if debugs < total {
            for _ in 0..32 {
                debugs += 1;
                let s = g.r.next();
                if debugs % 4 == 0 {
                    let c = Component::arb(&mut ArbRng::new(s, 1 + (s >> 60) as u32 % 3), 0);
                    debug_component(run, &c, seed, debugs);
                } else {
                    let p = PropertyDecl::arb(&mut ArbRng::new(s, 1 + (s >> 60) as u32 % 6), 0);
                    debug_property(run, &p, seed, debugs);
                }
            }
        }
        if props < total || reqs < total {
            let (src, params) = g.program();
            let mut f = match quiet(|| contract_syntax::parse(&src)) {
                Ok(Ok(f)) => f,
                other => {
                    if rejected < 3 && std::env::var_os("CC_FUZZ_VERBOSE").is_some() {
                        eprintln!("rejected: {:?}\n{src}", other.map(|r| r.err()));
                    }
                    rejected += 1;
                    continue;
                }
            };
            // Source cannot spell NaN or an infinity: a quarter of the
            // programs get special floats written into their number literals.
            if g.r.chance(4) {
                specials += special_component(&mut f.components[0], &mut g.r);
            }
            let Ok(Ok(e)) = quiet(|| contract_syntax::inline::expand(&f)) else {
                rejected += 1;
                continue;
            };
            programs += 1;
            let c = &f.components[0];
            if programs % 8 == 0 {
                parsed_debugs += 1 + c.properties.len();
                debug_component(run, c, seed, programs);
                c.properties.iter().for_each(|p| debug_property(run, p, seed, programs));
            }
            for a in &c.actions {
                if a.requires.is_empty() || reqs >= total {
                    continue;
                }
                reqs += 1;
                let want = quiet(|| requires_discharged(c, a));
                let want = match want {
                    Ok(b) => (b as u32).to_le_bytes().to_vec(),
                    Err(m) => {
                        rust_panics += 1;
                        crash(&m)
                    }
                };
                let got = k_run(run, &requirement(c, a), &mut vec![]);
                if got.as_ref() != Ok(&want) {
                    fail("requires_discharged", seed, reqs, &src, &want, &got);
                }
            }
            let limit = match g.r.below(8) {
                0 => g.r.below(64),
                1 => g.r.below(4000),
                2 => usize::MAX,
                _ => 50000,
            };
            let mut caps = BTreeSet::new();
            for p in &params {
                if g.r.chance(2) {
                    caps.insert(p.clone());
                }
            }
            // One session per program; each property runs twice, the second
            // time usually from the cache.
            let mut session = CertifySession::with_step_limit(limit);
            // Half the sessions start K's cache at one bucket, so records
            // fill it and K asks for it to grow (4294967293).
            let mut cache = if g.r.chance(2) { vec![0; 256] } else { vec![] };
            for round in 0..2 * (props < total) as usize {
                for p in &c.properties {
                    props += 1;
                    let want = quiet(|| session.certify_component_property(&f, &e, c, p, &caps));
                    let expected = match &want {
                        Ok(v) => answer(v),
                        Err(m) => {
                            rust_panics += 1;
                            crash(m)
                        }
                    };
                    let got = k_run(run, &request(&e, c, p, &caps, limit, 0), &mut cache);
                    if got.as_ref() != Ok(&expected) {
                        fail(&format!("certify property {} round {round} limit {limit} caps {caps:?}", p.name), seed, props, &src, &expected, &got);
                    }
                    if let Ok(CertVerdict::Unknown { reason, .. }) = &want {
                        let key: String = reason.split('`').next().unwrap().chars().take(48).collect();
                        *reasons.entry(key).or_default() += 1;
                    }
                    if let Ok(CertVerdict::Checked { certificates, cached, .. }) = &want {
                        checked += 1;
                        hits += *cached as usize;
                        if round == 0 && certs.len() < 4096 {
                            certs.extend(certificates.iter().map(|c| serde_json::to_vec(c).unwrap()));
                        }
                    }
                }
            }
        }
        if docs < total && !certs.is_empty() {
            for _ in 0..64 {
                docs += 1;
                let i = g.r.below(certs.len());
                let mut s = certs[i].clone();
                for _ in 0..g.r.below(4) {
                    corrupt(&mut g.r, &mut s);
                }
                let want = json_answer(&s);
                match want[0] {
                    0 => accepted += 1,
                    1 => refused += 1,
                    _ => {}
                }
                decoded += (want[0] < 2) as usize;
                let mut t = Tape::new(2);
                t.raw = s.clone();
                let got = k_run(run, &t.finish(), &mut vec![]);
                if got.as_ref() != Ok(&want) {
                    fail("certificate json", seed, docs, &String::from_utf8_lossy(&s), &want, &got);
                }
            }
        }
        if systems < total {
            for _ in 0..16 {
                systems += 1;
                let vars = ["x", "y", "z", "b"];
                let rows: Vec<LinearIneq> = (0..g.r.below(7))
                    .map(|_| LinearIneq {
                        terms: (0..g.r.below(4)).map(|_| (g.r.pick(&vars).to_string(), g.r.big())).collect(),
                        rhs: g.r.big(),
                    })
                    .collect();
                let left = match g.r.below(4) {
                    0 => g.r.below(20),
                    1 => usize::MAX,
                    _ => 50000,
                };
                let (input, want, panicked) = linear(&rows, g.r.pick(&vars), left);
                rust_panics += panicked as usize;
                let got = k_run(run, &input, &mut vec![]);
                if got.as_ref() != Ok(&want) {
                    let rows: Vec<String> = rows.iter().map(|r| format!("{:?} <= {}", r.terms, r.rhs)).collect();
                    fail("farkas", seed, systems, &rows.join("\n"), &want, &got);
                }
            }
        }
    }
    let mut top: Vec<_> = reasons.into_iter().collect();
    top.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    for (r, n) in top.iter().take(12) {
        eprintln!("  unknown {n:>8}  {r}");
    }
    let mode = if WRAP.load(std::sync::atomic::Ordering::Relaxed) { "without overflow checks" } else { "with overflow checks" };
    println!(
        "certify fuzz {mode}: {props} property certifications ({checked} checked, {hits} cache hits) from {programs} programs ({rejected} rejected by the parser), {reqs} requires_discharged, {docs} certificate documents ({decoded} decoded: {accepted} validated, {refused} refused), {systems} linear systems ({rust_panics} Rust panics), {debugs} debug texts of seeded values (and {parsed_debugs} of parsed ones), {specials} special floats in number literals, 0 differences"
    );
}
