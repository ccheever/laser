//! @ref LLP 0049.004#revision — a placement experiment on checked
//! K. Emit the existing typed listing, never raw words or a selected body.
use super::{Region, Result, Width, flow, identifier, register};
use laser_ir::{IrFunction, IrModule, IrStmt, LocalId, PureExpr, ScalarTy, Ty};
use laser_syntax::{BinOp, ParamMode};
use std::collections::BTreeMap;

mod bounds;
mod scalar;
mod stream;

const U64: Ty = Ty::Scalar(ScalarTy::U64);
const U32: Ty = Ty::Scalar(ScalarTy::U32);

type Names = BTreeMap<LocalId, String>;

#[derive(Clone, Copy, Default)]
struct Bank(u16);

impl Bank {
    fn take(&mut self, preferred: usize) -> Result<usize> {
        let r = (preferred..16)
            .chain(0..preferred)
            .find(|r| self.0 & (1 << r) == 0)
            .ok_or("local placement exhausted x0 through x15, no spills")?;
        self.0 |= 1 << r;
        Ok(r)
    }
}

// @ref LLP 0049.006#proposal — cursors stay distinct. A shared
// register represents the minimum, never a guessed equality.
#[derive(Clone, Copy)]
struct View {
    base: usize,
    count: usize,
    writable: bool,
}

struct Project<'a> {
    module: &'a IrModule,
    f: &'a IrFunction,
    views: BTreeMap<LocalId, View>,
    result: String,
    names: Names,
    bank: Bank,
    listing: String,
}

struct Choices {
    pins: BTreeMap<LocalId, usize>,
    shared: Option<usize>,
}

fn choices(f: &IrFunction, requests: std::str::Split<'_, char>) -> Result<Choices> {
    let mut shared = None;
    let mut pins = BTreeMap::<LocalId, usize>::new();
    let reads = f.runtime_reads();
    for item in requests {
        if let Some(r) = item.strip_prefix("minlen@") {
            let (index, Width::W) = register(r)? else {
                return Err("minlen needs w0 through w15".into());
            };
            if index >= 16 || shared.replace(index).is_some() {
                return Err("expected one minlen register in w0 through w15".into());
            }
            continue;
        }
        let (name, r) = item.split_once('=').ok_or("expected local=xN")?;
        let mut matches = f.locals.iter().filter(|l| l.name == name && !l.is_temp);
        let l = matches
            .next()
            .ok_or_else(|| format!("unknown source local {name}"))?;
        if matches.next().is_some() {
            return Err(format!("ambiguous local {name}"));
        }
        if l.is_param || l.ty != U64 || !identifier(name) {
            return Err(format!("expected a u64 local, got {name}"));
        }
        if !reads.contains(&l.id) {
            return Err(format!("unused local {name}"));
        }
        let (index, Width::X) = register(r)? else {
            return Err(format!("expected an X register for {name}"));
        };
        // X registers in the current private bank are x0..x15.
        // Keep this check local even if the listing dialect grows.
        if index >= u16::BITS as usize {
            return Err("register outside the local placement bank".into());
        }
        if let Some((&other, _)) = pins.iter().find(|(_, v)| **v == index) {
            return Err(format!(
                "{} and {name} both request {r}",
                f.locals[other.0 as usize].name
            ));
        }
        if pins.insert(l.id, index).is_some() {
            return Err(format!("duplicate request for {name}"));
        }
    }
    if let Some(r) = shared
        && pins.values().any(|p| *p == r)
    {
        return Err(format!("minlen conflicts with local in x{r}"));
    }
    Ok(Choices { pins, shared })
}

impl<'a> Project<'a> {
    fn new(
        module: &'a IrModule,
        f: &'a IrFunction,
        iv: LocalId,
        result_local: Option<LocalId>,
        choices: &Choices,
    ) -> Result<Self> {
        let pins = &choices.pins;
        let shared = choices.shared;
        let mut bank = Bank::default();
        if let Some(r) = shared {
            bank.0 |= 1 << r;
        }
        for &r in pins.values() {
            bank.0 |= 1 << r;
        }
        let mut views = BTreeMap::new();
        for &id in &f.params {
            let l = &f.locals[id.0 as usize];
            let Ty::Slice {
                elem: ScalarTy::U64,
                writable,
            } = l.ty
            else {
                continue;
            };
            if !matches!(
                (writable, l.mode),
                (true, ParamMode::InOut) | (false, ParamMode::In)
            ) {
                return Err("unexpected stream mode".into());
            }
            if !identifier(&l.name) {
                return Err("invalid stream name".into());
            }
            views.insert(
                id,
                View {
                    base: bank.take(0)?,
                    count: 0,
                    writable,
                },
            );
        }
        if views.is_empty() {
            return Err("expected a u64 stream".into());
        }
        // Keep the single-view convention and give explicit pins
        // priority over every implicit location.
        if shared.is_some() && views.len() < 2 {
            return Err("minlen needs at least two views".into());
        }
        let start = if views.len() == 1 { 3 } else { 2 };
        for v in views.values_mut() {
            v.count = match shared {
                Some(r) => r,
                None => bank.take(start)?,
            };
        }
        let mut listing = format!("machine arm64 {}:\n", f.name);
        let mut names = Names::new();
        let mut seen = std::collections::BTreeSet::new();
        for l in f.locals.iter().filter(|l| !l.is_temp) {
            if !seen.insert(&l.name) {
                return Err(format!("ambiguous local {}", l.name));
            }
            if l.ty != U64 {
                continue;
            }
            if !identifier(&l.name) {
                return Err(format!("invalid register name {}", l.name));
            }
            let r = match pins.get(&l.id) {
                Some(&r) => r,
                None => bank.take(if l.id > iv { 5 } else { 7 })?,
            };
            listing += &format!("  place {} = x{r}\n", l.name);
            names.insert(l.id, format!("x.{}", l.name));
        }
        for (&id, v) in &views {
            let name = &f.locals[id.0 as usize].name;
            listing += &format!("  bind x{} = base({name})\n", v.base);
            if shared.is_none() {
                listing += &format!("  bind w{} = len({name})\n", v.count);
            }
        }
        if let Some(r) = shared {
            let args = views
                .keys()
                .map(|id| f.locals[id.0 as usize].name.as_str())
                .collect::<Vec<_>>()
                .join(",");
            listing += &format!("  bind w{r} = minlen({args})\n");
        }
        for &id in &f.params {
            if views.contains_key(&id) {
                continue;
            }
            if f.locals[id.0 as usize].mode != ParamMode::In {
                return Err("extra parameters must be input u64s".into());
            }
            let name = names
                .get(&id)
                .ok_or("extra parameters must be input u64s")?;
            listing += &format!("  bind {name} = {}\n", f.locals[id.0 as usize].name);
        }
        let result = match result_local {
            Some(id) => names.get(&id).ok_or("missing result local")?.clone(),
            None => format!("x{}", bank.take(4)?),
        };
        listing += &format!("  returns {result}\n  start:\n");
        Ok(Self {
            module,
            f,
            views,
            result,
            names,
            bank,
            listing,
        })
    }

    fn emit(&mut self, line: String) {
        self.listing += &format!("    {line}\n");
    }

    fn slot(&self, id: LocalId) -> Result<String> {
        self.names
            .get(&id)
            .cloned()
            .ok_or_else(|| format!("unavailable scalar %{}", id.0))
    }
}

impl<'a> Region<'a> {
    /// Request is function[,u64_local=xN...][,minlen@wN]. Return the listing so
    /// authors can inspect, save and replace any part of the schedule.
    pub fn place_locals(module: &'a IrModule, request: &str) -> Result<(Self, String)> {
        if module.has_errors() {
            return Err("placement requires checked K".into());
        }
        let mut fields = request.split(',');
        let name = fields
            .next()
            .filter(|s| identifier(s))
            .ok_or("expected function name")?;
        let mut matching = module.functions.iter().filter(|f| f.name == name);
        let f = matching.next().ok_or("unknown K function")?;
        if matching.next().is_some() {
            return Err("ambiguous K function".into());
        }
        let request = choices(f, fields)?;
        let listing = stream::lower(module, f, &request)?;
        let g = Self::parse(module, &listing)?;
        // Refuse any result outside the independently quotable subset.
        g.value_input()?;
        for (id, r) in request.pins {
            let name = &f.locals[id.0 as usize].name;
            g.dedicated(name, r)?;
        }
        Ok((g, listing))
    }

    // A tag on just the seed or one dead write cannot meet the request.
    fn dedicated(&self, name: &str, r: usize) -> Result<()> {
        let tag = self.placements.handle(&format!("x.{name}"))?;
        let (mut read, mut written) = (false, false);
        for (pc, inst) in self.code.iter().enumerate() {
            let (a, b) = flow::effects(inst.op, 1 << self.outputs[0].0);
            if (a | b) & (1 << r) != 0 && self.placements.occurrence(pc, r) != tag {
                return Err(format!("instruction {pc} reuses {name} in x{r}"));
            }
            read |= a & (1 << r) != 0;
            written |= b & (1 << r) != 0;
        }
        if !read || !written {
            return Err(format!("no producer and use for {name} in x{r}"));
        }
        Ok(())
    }
}
