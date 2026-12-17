//! @ref LLP 0049.009.000#revision — generate the native caller only
//! against the actual checked provider. No new Lean or link evidence.
mod calls;
mod flow;
use flow::{Exit, Fact, Flow, Values};
use laser_syntax::compact::storage::{self, Function, Kind, Param, Shape, Statement, Step, Test};
use laser_verify::BoundModule;
use std::{collections::BTreeMap, fmt::Write};

type Result<T> = std::result::Result<T, String>;

pub struct Boundary {
    pub c: String,
    pub header: String,
    pub exports: Vec<String>,
}

struct Signature<'s> {
    params: Vec<Param<'s>>,
    exits: Option<Vec<Exit<'s>>>,
}

struct Context<'a, 's> {
    shape: &'a Shape<'s>,
    functions: &'a BTreeMap<&'s str, Signature<'s>>,
    params: &'a [Param<'s>],
    code: String,
    exits: Vec<Exit<'s>>,
}

// Numeric locals keep source identifiers out of C except at symbol boundaries.
#[derive(Clone, Default)]
struct Frame<'s> {
    flow: Flow<'s>,
    locals: BTreeMap<&'s str, String>,
    // @ref LLP 0049.009.000#revision — slots are unobservable until the
    // last put. Snapshot eagerly, clear only slots still logically empty.
    clear: std::collections::BTreeSet<&'s str>,
}

impl<'s> Frame<'s> {
    fn bind(&mut self, id: &'s str) -> Result<String> {
        let c = format!("v{}", self.locals.len());
        if self.locals.insert(id, c.clone()).is_some() {
            return Err(format!("duplicate binding {id}"));
        }
        Ok(c)
    }
    fn local(&self, id: &str) -> Result<&str> {
        self.locals
            .get(id)
            .map(String::as_str)
            .ok_or_else(|| format!("unknown binding {id}"))
    }
}

fn width(s: &Shape<'_>) -> usize {
    s.buffers.len() + 1 + s.metadata.len()
}

fn hooks(s: &Shape<'_>) -> String {
    let mut c = String::from(
        r#"
_Static_assert(sizeof(uintptr_t) == 8 && SIZE_MAX / 8 >= UINT32_MAX, "storage requires 64-bit host");
extern uint64_t *lease(uint64_t);
extern void release(uint64_t *);
static inline int KStorageAcquire(uint64_t *p, uint32_t n) {
"#,
    );
    let max = s.buffers.iter().map(|x| x.1).max().unwrap();
    if max > 1 {
        writeln!(c, "if (n > {}u) return 0;", u32::MAX / max).unwrap();
    }
    for (i, (_, m)) in s.buffers.iter().enumerate() {
        writeln!(
            c,
            "uint64_t *b{i} = lease({m}ULL * n); if (!b{i}) goto fail{i};"
        )
        .unwrap();
    }
    let count = s.buffers.len();
    for i in 0..count {
        writeln!(c, "p[{i}] = (uintptr_t)b{i};").unwrap();
    }
    writeln!(c, "p[{count}] = n;").unwrap();
    for i in count + 1..width(s) {
        writeln!(c, "p[{i}] = 0;").unwrap();
    }
    c.push_str("return 1;\n");
    for i in (1..count).rev() {
        writeln!(c, "fail{i}: release(b{});", i - 1).unwrap();
    }
    c.push_str("fail0: return 0;\n}\nstatic inline void KStorageRelease(uint64_t *p) {\n");
    for i in (0..count).rev() {
        writeln!(c, "release((uint64_t *)(uintptr_t)p[{i}]);").unwrap();
    }
    writeln!(c, "__builtin_memset(p,0,{});\n}}", 8 * width(s)).unwrap();
    c
}

impl<'s> Context<'_, 's> {
    fn param(&self, x: &str) -> Result<&Param<'s>> {
        self.params
            .iter()
            .find(|p| p.name == x)
            .ok_or_else(|| format!("expected parameter {x}"))
    }

    fn slot(&self, s: &str, edit: bool) -> Result<()> {
        let p = self.param(s)?;
        if p.kind != Kind::Slot || edit && !p.edit {
            return Err(format!(
                "expected {}slot {s}",
                if edit { "editable " } else { "" }
            ));
        }
        Ok(())
    }

    fn scalar(&self, f: &Frame<'s>, id: &str) -> Result<u8> {
        if f.flow.values.contains_key(id) && self.param(id).is_err() {
            return Ok(64);
        }
        match self.param(id)?.kind {
            Kind::Word(bits) => Ok(bits),
            _ => Err(format!("expected scalar {id}")),
        }
    }

    fn branch(&self, f: &mut Frame<'s>, test: &Test<'s>) -> Result<(String, Frame<'s>)> {
        match *test {
            Test::Live(s, live) => {
                self.slot(s, false)?;
                if f.flow.slots[s].known.is_some() {
                    return Err(format!("redundant occupancy guard on {s}"));
                }
                let mut yes = f.clone();
                yes.flow.slots.get_mut(s).unwrap().known = Some(live);
                f.flow.slots.get_mut(s).unwrap().known = Some(!live);
                Ok((
                    format!("{}[0] {} 0", f.local(s)?, if live { "!=" } else { "==" }),
                    yes,
                ))
            }
            Test::Acquire(s, n) => {
                self.slot(s, true)?;
                f.flow.require(s, false)?;
                if self.scalar(f, n)? != 32 {
                    return Err("capacity must be u32".into());
                }
                let failed = f.clone();
                f.flow.set(s, true);
                Ok((
                    format!("!KStorageAcquire({}, {})", f.local(s)?, f.local(n)?),
                    failed,
                ))
            }
            Test::Compare(x, op, k) => {
                if self.scalar(f, x)? == 32 && k > u32::MAX as u64 {
                    return Err("literal exceeds u32".into());
                }
                let yes = f.flow.split(x, op, k)?;
                Ok((
                    format!("{} {op} {k}ULL", f.local(x)?),
                    Frame {
                        flow: yes,
                        ..f.clone()
                    },
                ))
            }
        }
    }

    fn block(&mut self, block: &[Statement<'s>], mut f: Frame<'s>) -> Result<()> {
        for (i, stmt) in block.iter().enumerate() {
            let line = stmt.line;
            if let Step::Return(x) = stmt.step {
                if i + 1 != block.len() {
                    return Err(format!("K line {line}: statement after return"));
                }
                let (expr, values) = if let Some(k) = storage::literal(x) {
                    (format!("{k}ULL"), Values::Only(k))
                } else {
                    if self.scalar(&f, x)? != 64 {
                        return Err(format!("K line {line}: expected u64 return"));
                    }
                    (
                        f.local(x)?.into(),
                        f.flow.values.get(x).copied().unwrap_or(Values::All),
                    )
                };
                writeln!(self.code, "return {expr};").unwrap();
                return f
                    .flow
                    .finish(x, values, &mut self.exits)
                    .map_err(|e| format!("K line {line}: {e}"));
            }
            self.step(&mut f, &stmt.step)
                .map_err(|e| format!("K line {line}: {e}"))?;
        }
        Err("storage block needs a terminating return".into())
    }

    fn step(&mut self, f: &mut Frame<'s>, step: &Step<'s>) -> Result<()> {
        if let Some((x, _)) = &f.flow.pending
            && !matches!(step, Step::Guard(Test::Compare(..), _))
        {
            return Err(format!("return or test {x} immediately"));
        }
        if !f.flow.held.is_empty()
            && !matches!(
                step,
                Step::Take(..) | Step::Put(..) | Step::Guard(Test::Compare(..), _)
            )
        {
            return Err("resolve held storage before observation or call".into());
        }
        let words = width(self.shape);
        match step {
            Step::Guard(test, body) => {
                let (cond, yes) = self.branch(f, test)?;
                writeln!(self.code, "if ({cond}) {{").unwrap();
                self.block(body, yes)?;
                self.code.push_str("}\n");
            }
            Step::Release(s) => {
                self.slot(s, true)?;
                f.flow.require(s, true)?;
                f.flow.set(s, false);
                writeln!(self.code, "KStorageRelease({});", f.local(s)?).unwrap();
            }
            Step::Take(x, s) => {
                self.slot(s, true)?;
                f.flow.take(x, s)?;
                let tmp = f.bind(x)?;
                let src = f.local(s)?;
                for i in 0..words {
                    writeln!(self.code, "uint64_t {tmp}_{i} = {src}[{i}];").unwrap();
                }
                f.clear.insert(s);
            }
            Step::Put(s, x) => {
                self.slot(s, true)?;
                f.flow.put(s, x)?;
                let tmp = f.local(x)?;
                for i in 0..words {
                    writeln!(self.code, "{}[{i}] = {tmp}_{i};", f.local(s)?).unwrap();
                }
                f.clear.remove(s);
                if f.flow.held.is_empty() {
                    for id in std::mem::take(&mut f.clear) {
                        writeln!(
                            self.code,
                            "__builtin_memset({},0,{});",
                            f.local(id)?,
                            words * 8
                        )
                        .unwrap();
                    }
                }
            }
            Step::Call(x, name, args) => self.call(f, x, name, args)?,
            Step::Return(_) => unreachable!(),
        }
        Ok(())
    }

    fn function(&mut self, fun: &Function<'s>) -> Result<String> {
        let mut f = Frame::default();
        let mut args = vec![];
        for p in self.params {
            let c = f.bind(p.name)?;
            match p.kind {
                Kind::Slot => {
                    f.flow.slots.insert(p.name, Fact::ENTRY);
                    args.push(format!("uint64_t *{c}"));
                }
                Kind::Word(bits) => args.push(format!("uint{bits}_t {c}")),
                Kind::Slice(bits) => {
                    let q = if p.edit { "" } else { "const " };
                    args.push(format!("{q}uint{bits}_t *{c}, uint32_t {c}n"));
                }
            }
        }
        if args.is_empty() {
            args.push("void".into());
        }
        let proto = format!("uint64_t {}({})", fun.name, args.join(", "));
        writeln!(self.code, "{proto} {{").unwrap();
        self.block(&fun.body, f)?;
        self.code.push_str("}\n");
        Ok(proto)
    }
}

pub fn emit(provider: &BoundModule<'_>, source: &str, prefix: &str) -> Result<Boundary> {
    if prefix != "laser_" {
        return Err("storage requires the default kernel prefix".into());
    }
    lower(provider.module(), source)
}

fn lower(module: &laser_ir::IrModule, source: &str) -> Result<Boundary> {
    let program = storage::parse(source, &module.name)?;
    let mut functions = calls::imports(module, &program.imports)?;
    let mut out = Boundary {
        c: hooks(&program.shape),
        header: format!(
            "\n/* Each slot covers {} aligned uint64_t words, all zero or issued here.\n   Full slot, lease and external slice ranges must be pairwise disjoint.\n   lease returns NULL or fresh aligned initialized words, with a unique\n   address even for zero length. No concurrency, reentry or retained views. */\nuint64_t *lease(uint64_t);\nvoid release(uint64_t *);\n",
            width(&program.shape)
        ),
        exports: vec![],
    };
    for fun in &program.functions {
        let name = fun.name;
        // A lowercase alphabetic prefix cannot shadow vN_M word snapshots,
        // numeric locals, imported laser_* symbols or the ABI typedefs.
        if !name.split_once('_').is_some_and(|(p, n)| {
            !p.is_empty() && p.bytes().all(|c| c.is_ascii_lowercase()) && !n.is_empty()
        }) || name.ends_with("_t")
            || name.starts_with("laser_")
            || matches!(
                name,
                "static_assert" | "thread_local" | "aligned_alloc" | "quick_exit" | "at_quick_exit"
            )
            || functions.contains_key(name)
        {
            return Err(format!("expected a unique prefixed storage name: {name}"));
        }
        let mut ctx = Context {
            shape: &program.shape,
            functions: &functions,
            params: &fun.params,
            code: String::new(),
            exits: vec![],
        };
        let proto = ctx
            .function(fun)
            .map_err(|e| format!("storage {name}: {e}"))?;
        writeln!(out.header, "{proto};").unwrap();
        out.c.push_str(&ctx.code);
        out.exports.push(name.into());
        functions.insert(
            name,
            Signature {
                params: fun.params.clone(),
                exits: Some(ctx.exits),
            },
        );
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
