// Seeded differential of validate_plan_with_mode and the report selections
// (R11, R12). Components are composed from the grammar the validator reads,
// compiled by the real Contract compiler, then run unchanged and with their
// plans corrupted: bytecode bytes, operands, string and type pools, write
// sets and body ranges. Every input runs in both modes through stock Rust and
// through K, loaded from the shared library named on the command line.
// Results, refusals and panics are compared byte for byte; the first
// difference is printed with its seed and the run fails.
use contract_validate::{dag, validate_plan_with_mode, BodyVerdict, PlanValidationReport};
use exact_plan::Plan;
use std::ffi::{c_char, c_void, CString};
include!("project.inc");

#[repr(C)]
#[derive(Clone, Copy)]
struct Sl {
    ptr: *const u8,
    len: u32,
}
type RunFn = unsafe extern "C" fn(Sl, Sl, Sl, *mut u32) -> u32;
extern "C" {
    fn dlopen(path: *const c_char, flag: i32) -> *mut c_void;
    fn dlsym(h: *mut c_void, name: *const c_char) -> *mut c_void;
}

// `fuzz LIB TOTAL SEED wrap`, built with the `wrap` profile (overflow-checks
// off), compares every plan with request cell 78 set: where the debug
// build panics on a u32 overflow, Rust and K both wrap.
static WRAP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn k_run(run: RunFn, input: &[u8]) -> Result<Vec<u8>, String> {
    let mut input = input.to_vec();
    if WRAP.load(std::sync::atomic::Ordering::Relaxed) {
        input[312] = 1;
    }
    let input = &input[..];
    let mut cap = 4096.max(input.len() * 2);
    loop {
        let mut h = vec![0u32; cap];
        let mut d = vec![0u8; cap];
        let mut n = 0u32;
        let st = unsafe {
            run(
                Sl { ptr: input.as_ptr(), len: input.len() as u32 },
                Sl { ptr: h.as_mut_ptr() as *const u8, len: cap as u32 },
                Sl { ptr: d.as_mut_ptr(), len: cap as u32 },
                &mut n,
            )
        };
        if st != 0 {
            return Err(format!("K trap status {st}"));
        }
        if n == u32::MAX {
            cap *= 2;
            if cap > 1 << 26 {
                return Err("K refused every workspace".into());
            }
            continue;
        }
        d.truncate(n as usize);
        return Ok(d);
    }
}

fn word(d: &mut Vec<u8>, n: usize) {
    d.extend((n as u32).to_le_bytes());
}
fn text(d: &mut Vec<u8>, s: &str) {
    word(d, s.len());
    d.extend(s.as_bytes());
}
fn quiet<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|err| {
        err.downcast_ref::<String>()
            .cloned()
            .or_else(|| err.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap()
    })
}
fn encode(r: &PlanValidationReport) -> Vec<u8> {
    let mut d = vec![];
    for v in &r.verdicts {
        match v {
            BodyVerdict::Validated { body, instructions, dag_nodes } => {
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
    d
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
}
impl Gen {
    fn pick(&mut self, ty: Ty) -> Option<String> {
        let xs: Vec<&String> = self.names.iter().filter(|(_, t)| *t == ty).map(|(n, _)| n).collect();
        if xs.is_empty() {
            None
        } else {
            Some(xs[self.r.below(xs.len())].clone())
        }
    }
    fn literal(&mut self, ty: Ty) -> String {
        match ty {
            Ty::Num => ["0", "1", "2", "3.5", "0.1", "10", "255", "1000000", "4294967296", "0.30000000000000004"]
                [self.r.below(10)]
                .into(),
            Ty::Bool => ["true", "false"][self.r.below(2)].into(),
            Ty::Str => {
                let parts = ["", "a", "Aa", "BB", "x y", "\\n", "\\\"q\\\"", "é", "🌍", "\\t", "{", "$"];
                let mut s = String::from("\"");
                for _ in 0..self.r.below(3) {
                    s.push_str(parts[self.r.below(parts.len())]);
                }
                s.push('"');
                s
            }
        }
    }
    fn expr(&mut self, ty: Ty, depth: usize) -> String {
        let leaf = depth == 0 || self.r.chance(3);
        if leaf {
            if self.r.chance(2) {
                if let Some(n) = self.pick(ty) {
                    return n;
                }
            }
            return self.literal(ty);
        }
        let d = depth - 1;
        // Calls, methods and lists: the multi-operand forms the VM pops.
        if self.r.chance(3) {
            let (n, b, t) = (Ty::Num, Ty::Bool, Ty::Str);
            return match (ty, self.r.below(4)) {
                (Ty::Num, 0) => format!("{}({}, {})", ["max", "min"][self.r.below(2)], self.expr(n, d), self.expr(n, d)),
                (Ty::Num, 1) => format!("{}({})", ["floor", "round"][self.r.below(2)], self.expr(n, d)),
                (Ty::Num, 2) => format!("sum([{}, {}, {}])", self.expr(n, d), self.expr(n, d), self.expr(n, d)),
                (Ty::Num, _) => match self.r.below(3) {
                    0 => format!("{}.length", self.expr(t, d)),
                    1 => format!("{}.indexOf({})", self.expr(t, d), self.expr(t, d)),
                    _ => format!("[{}, {}].length", self.expr(n, d), self.expr(n, d)),
                },
                (Ty::Bool, _) => format!("{}.{}({})", self.expr(t, d), ["startsWith", "includes", "endsWith"][self.r.below(3)], self.expr(t, d)),
                (Ty::Str, 0) => format!("{}.{}()", self.expr(t, d), ["trim", "toUpperCase", "toLowerCase"][self.r.below(3)]),
                (Ty::Str, 1) => format!("{}.toString()", self.expr(n, d)),
                (Ty::Str, 2) => format!("{}.slice({}, {})", self.expr(t, d), self.expr(n, d), self.expr(n, d)),
                (Ty::Str, _) => format!("{}.slice({})", self.expr(t, d), self.expr(n, d)),
                _ => self.expr(b, d),
            };
        }
        match (ty, self.r.below(6)) {
            (_, 0) => {
                let c = self.expr(Ty::Bool, d);
                format!("({c} ? {} : {})", self.expr(ty, d), self.expr(ty, d))
            }
            (Ty::Num, 1) => format!("(-{})", self.expr(Ty::Num, d)),
            (Ty::Num, _) => {
                let op = ["+", "-", "*", "/", "%"][self.r.below(5)];
                format!("({} {op} {})", self.expr(Ty::Num, d), self.expr(Ty::Num, d))
            }
            (Ty::Bool, 1) => format!("!{}", self.expr(Ty::Bool, d)),
            (Ty::Bool, 2) => {
                let op = ["&&", "||"][self.r.below(2)];
                format!("({} {op} {})", self.expr(Ty::Bool, d), self.expr(Ty::Bool, d))
            }
            (Ty::Bool, 3) => {
                let t = [Ty::Num, Ty::Str, Ty::Bool][self.r.below(3)];
                let op = ["==", "!="][self.r.below(2)];
                format!("({} {op} {})", self.expr(t, d), self.expr(t, d))
            }
            (Ty::Bool, _) => {
                let op = ["<", "<=", ">", ">="][self.r.below(4)];
                format!("({} {op} {})", self.expr(Ty::Num, d), self.expr(Ty::Num, d))
            }
            (Ty::Str, 1) => format!("`<${{{}}}>`", self.expr(Ty::Num, d)),
            (Ty::Str, 2) => format!("`${{{}}}-${{{}}}`", self.expr(Ty::Str, d), self.expr(Ty::Num, d)),
            (Ty::Str, _) => format!("({} + {})", self.expr(Ty::Str, d), self.expr(Ty::Str, d)),
        }
    }
    fn block(&mut self, indent: usize, depth: usize, out: &mut Vec<String>, locals: &mut usize) {
        let pad = " ".repeat(indent);
        let n = 1 + self.r.below(3);
        for _ in 0..n {
            match self.r.below(6) {
                0 | 1 => {
                    let (slot, ty) = [("count", Ty::Num), ("flag", Ty::Bool), ("label", Ty::Str)][self.r.below(3)];
                    let e = self.expr(ty, 3);
                    out.push(format!("{pad}{slot} = {e}"));
                }
                2 => {
                    let ty = [Ty::Num, Ty::Bool, Ty::Str][self.r.below(3)];
                    let e = self.expr(ty, 2);
                    let name = format!("t{locals}");
                    *locals += 1;
                    out.push(format!("{pad}let {name} = {e}"));
                    self.names.push((name, ty));
                }
                3 => {
                    let (n, t) = (Ty::Num, Ty::Str);
                    let cmd = match self.r.below(6) {
                        0 => format!("copyText({})", self.expr(t, 2)),
                        1 => format!("openURL({})", self.expr(t, 2)),
                        2 => format!("format({}, {})", self.expr(t, 2), self.expr(n, 2)),
                        3 => format!("setSelectionRange(\"a\", {}, {})", self.expr(n, 2), self.expr(n, 2)),
                        4 => format!("setRangeText(\"a\", {}, {}, {})", self.expr(t, 2), self.expr(n, 2), self.expr(n, 2)),
                        _ => format!("setPageZoom({})", self.expr(n, 2)),
                    };
                    out.push(format!("{pad}{cmd}"));
                }
                _ if depth > 0 => {
                    let c = self.expr(Ty::Bool, 2);
                    out.push(format!("{pad}if {c}"));
                    let keep = self.names.len();
                    self.block(indent + 2, depth - 1, out, locals);
                    self.names.truncate(keep);
                    if self.r.chance(2) {
                        out.push(format!("{pad}else"));
                        self.block(indent + 2, depth - 1, out, locals);
                        self.names.truncate(keep);
                    }
                }
                _ => out.push(format!("{pad}count = count + 1")),
            }
        }
    }
    fn program(&mut self) -> String {
        self.names = vec![("count".into(), Ty::Num), ("flag".into(), Ty::Bool), ("label".into(), Ty::Str)];
        let mut out = vec![
            "component App".to_string(),
            "  state count = 0".into(),
            "  state flag = false".into(),
            "  state label = \"\"".into(),
        ];
        for i in 0..self.r.below(4) {
            let ty = [Ty::Num, Ty::Bool, Ty::Str][self.r.below(3)];
            if self.r.chance(3) {
                let t = [Ty::Num, Ty::Str][self.r.below(2)];
                let xs: Vec<String> = (0..self.r.below(5)).map(|_| self.expr(t, 2)).collect();
                out.push(format!("  derive d{i} = [{}]", xs.join(", ")));
                continue;
            }
            let e = self.expr(ty, 3);
            out.push(format!("  derive d{i} = {e}"));
            self.names.push((format!("d{i}"), ty));
        }
        for i in 0..1 + self.r.below(3) {
            let keep = self.names.len();
            let mut params = vec![];
            for (j, (ty, name)) in [(Ty::Num, "number"), (Ty::Bool, "bool"), (Ty::Str, "string")].iter().enumerate() {
                if self.r.chance(2) {
                    params.push(format!("p{j}: {name}"));
                    self.names.push((format!("p{j}"), *ty));
                }
            }
            out.push(if params.is_empty() {
                format!("  action a{i}")
            } else {
                format!("  action a{i}({})", params.join(", "))
            });
            let mut locals = 0;
            self.block(4, 2, &mut out, &mut locals);
            self.names.truncate(keep);
        }
        out.push("  view".into());
        out.push("    text label".into());
        out.join("\n") + "\n"
    }
}

// One corruption of a compiled plan, chosen by the generator.
fn corrupt(r: &mut Rng, p: &mut Plan) -> String {
    let code_len = p.code.len();
    let k = r.below(16);
    if code_len == 0 && k < 8 {
        return "none".into();
    }
    let at = r.below(code_len.max(1));
    match k {
        0 => {
            let bit = r.below(8);
            p.code.to_mut()[at] ^= 1 << bit;
            format!("flip bit {bit} at {at}")
        }
        1 => {
            let v = r.below(64) as u8;
            p.code.to_mut()[at] = v;
            format!("byte {at} = opcode {v}")
        }
        2 => {
            let v = r.next() as u8;
            p.code.to_mut()[at] = v;
            format!("byte {at} = {v}")
        }
        3 | 4 => {
            let v = match r.below(4) {
                0 => r.next() as u32,
                1 => p.strings.len() as u32 + r.below(3) as u32,
                2 => p.types.len() as u32,
                _ => r.below(8) as u32,
            };
            let end = (at + 4).min(code_len);
            let bytes = v.to_le_bytes();
            p.code.to_mut()[at..end].copy_from_slice(&bytes[..end - at]);
            format!("u32 {v} at {at}")
        }
        5 => {
            let b = r.below(code_len);
            p.code.to_mut().swap(at, b);
            format!("swap {at} {b}")
        }
        6 => {
            let v = r.below(64) as u8;
            p.code.to_mut().insert(at, v);
            format!("insert opcode {v} at {at}")
        }
        7 => {
            p.code.to_mut().remove(at);
            format!("remove byte {at}")
        }
        8 if !p.strings.is_empty() => {
            let keep = r.below(p.strings.len());
            let xs: Vec<String> = p.strings.iter().take(keep).map(|s| s.to_string()).collect();
            p.strings = Default::default();
            for s in xs {
                p.strings.push(s);
            }
            format!("keep {keep} strings")
        }
        9 if !p.types.is_empty() => {
            let keep = r.below(p.types.len());
            p.types.truncate(keep);
            format!("keep {keep} types")
        }
        10 if !p.actions.is_empty() => {
            let i = r.below(p.actions.len());
            let w = &mut p.actions[i].writes;
            match r.below(3) {
                0 => w.len = 0,
                1 => w.len += 1,
                _ => w.start = r.next() as u32,
            }
            format!("writes of action {i}")
        }
        11 if !p.writes.is_empty() => {
            let i = r.below(p.writes.len());
            p.writes[i].slot.0 = r.below(5) as u32;
            format!("write {i} slot")
        }
        12 => {
            let bodies = p.derives.len() + p.actions.len();
            if bodies == 0 {
                return "none".into();
            }
            let i = r.below(bodies);
            let body = if i < p.derives.len() { &mut p.derives[i].body } else { &mut p.actions[i - p.derives.len()].body };
            match r.below(4) {
                0 => body.len = body.len.saturating_sub(1 + r.below(4) as u32),
                1 => body.len += 1 + r.below(3) as u32,
                2 => body.offset = body.offset.wrapping_add(r.below(5) as u32).wrapping_sub(2),
                _ => body.offset = r.next() as u32,
            }
            format!("range of body {i}")
        }
        13 if p.derives.len() + p.actions.len() >= 2 => {
            let n = p.derives.len();
            let i = r.below(n + p.actions.len());
            let j = r.below(n + p.actions.len());
            let get = |p: &Plan, i: usize| if i < n { p.derives[i].body } else { p.actions[i - n].body };
            let (a, b) = (get(p, i), get(p, j));
            if i < n { p.derives[i].body = b } else { p.actions[i - n].body = b }
            if j < n { p.derives[j].body = a } else { p.actions[j - n].body = a }
            format!("swap bodies {i} {j}")
        }
        14 if !p.slots.is_empty() => {
            let i = r.below(p.slots.len());
            match r.below(2) {
                0 => p.slots[i].name.0 = r.below(p.strings.len() + 2) as u32,
                _ => p.slots[i].ty.0 = r.below(p.types.len() + 2) as u32,
            }
            format!("slot {i} row")
        }
        _ => "none".into(),
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let lib = CString::new(args.next().expect("K shared library")).unwrap();
    let total: usize = args.next().map_or(1_000_000, |s| s.parse().unwrap());
    let seed: u64 = args.next().map_or(0x5eed_1234_abcd_0001, |s| s.parse().unwrap());
    let run: RunFn = unsafe {
        let h = dlopen(lib.as_ptr(), 2);
        assert!(!h.is_null(), "dlopen failed");
        let f = dlsym(h, c"laser_vl_run".as_ptr());
        assert!(!f.is_null(), "no laser_vl_run");
        std::mem::transmute(f)
    };
    std::panic::set_hook(Box::new(|_| {}));
    if args.next().as_deref() == Some("wrap") {
        let wraps = std::panic::catch_unwind(|| std::hint::black_box(u32::MAX) + std::hint::black_box(1)).is_ok();
        assert!(wraps, "`fuzz ... wrap` needs a build without overflow checks");
        WRAP.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    let mut g = Gen { r: Rng(seed), names: vec![] };
    let (mut inputs, mut programs, mut rejected, mut panics, mut reports) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let mut kinds = [0usize; 3];
    while inputs < total {
        let src = g.program();
        let Ok(Ok(plan)) = quiet(|| contract::compile(&src)) else {
            rejected += 1;
            continue;
        };
        let Ok(file) = contract_syntax::parse(&src) else {
            rejected += 1;
            continue;
        };
        let Ok(expanded) = contract_syntax::expand(&file) else {
            rejected += 1;
            continue;
        };
        programs += 1;
        for variant in 0..64 {
            let mut p = plan.clone();
            let mut what = vec![];
            if variant > 0 {
                for _ in 0..1 + g.r.below(3) {
                    what.push(corrupt(&mut g.r, &mut p));
                }
            }
            for sharing in [true, false] {
                inputs += 1;
                let want = quiet(|| validate_plan_with_mode(&file, &expanded, &p, sharing));
                let input = quiet(|| plan_input(&expanded, &p, sharing));
                let Ok(input) = input else {
                    eprintln!("projection panicked\nseed {seed} input {inputs}\n{src}\n{what:?}");
                    std::process::exit(1);
                };
                let got = k_run(run, &input);
                let expected = match &want {
                    Ok(r) => encode(r),
                    Err(msg) => {
                        panics += 1;
                        let mut d = vec![];
                        word(&mut d, u32::MAX as usize);
                        text(&mut d, msg);
                        d
                    }
                };
                if got.as_ref() != Ok(&expected) {
                    eprintln!(
                        "DIFF validate_plan_with_mode seed {seed} input {inputs} sharing {sharing}\n{src}\ncorruptions {what:?}\nrust {:?}\nk    {:?}",
                        String::from_utf8_lossy(&expected),
                        got.map(|d| String::from_utf8_lossy(&d).into_owned())
                    );
                    std::process::exit(1);
                }
                if let Ok(r) = &want {
                    for v in &r.verdicts {
                        kinds[match v {
                            BodyVerdict::Validated { .. } => 0,
                            BodyVerdict::Mismatch { .. } => 1,
                            BodyVerdict::Unknown { .. } => 2,
                        }] += 1;
                    }
                    // The report selections read the verdicts back from K.
                    if sharing {
                        for (op, issues) in [(1, r.require_all_validated().err().unwrap_or_default()), (2, r.mismatches())] {
                            reports += 1;
                            let mut d = vec![];
                            for s in &issues {
                                text(&mut d, s);
                            }
                            let got = k_run(run, &report_input(r, op));
                            if got.as_ref() != Ok(&d) {
                                eprintln!("DIFF report op {op} seed {seed} input {inputs}\n{src}\n{what:?}");
                                std::process::exit(1);
                            }
                        }
                    }
                }
            }
        }
    }
    let mode = if WRAP.load(std::sync::atomic::Ordering::Relaxed) { "without overflow checks" } else { "with overflow checks" };
    println!(
        "validate fuzz {mode}: {inputs} plans from {programs} compiled programs ({rejected} rejected by the compiler), {panics} Rust panics, verdicts validated/mismatch/unknown {}/{}/{}, {reports} report selections, 0 differences",
        kinds[0], kinds[1], kinds[2]
    );
}
