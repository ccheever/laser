//! @ref LLP 0049.019.005#check-both-uses — a name is a connection
//! between two expanded calls. Neither a binding nor a view emits code.
use super::{Bindings, Constants, Helper, Line, Mode, Result, called, name_ok, register};
use std::collections::BTreeMap;

pub(in super::super) struct Capture<'a> {
    pub name: &'a str,
    pub field: &'a str,
    pub reusable: bool,
}

pub(in super::super) enum Action<'a> {
    Call(&'a str, &'a str, Option<Capture<'a>>),
    View(&'a str, &'a str),
    Instruction(&'a str, Option<&'a str>),
}

pub(in super::super) fn action(text: &str) -> Result<Action<'_>> {
    let Some(binding) = text.strip_prefix("let ") else {
        return match called(text) {
            Some(name) => Ok(Action::Call(name, super::arguments(name, text)?, None)),
            None => Ok(Action::Instruction(text, None)),
        };
    };
    let (key, rhs) = binding
        .split_once('=')
        .ok_or("expected let result=instruction or call(...).field")?;
    let key = key.trim();
    let reusable = key.starts_with("reusable ");
    let key = key.strip_prefix("reusable ").unwrap_or(key).trim_start();
    let rhs = rhs.trim();
    // Only a call has a trailing field. Dots on ISA operands stay intact.
    if let Some(name) = called(rhs) {
        let (expr, field) = rhs
            .rsplit_once('.')
            .ok_or("expected inline result projection")?;
        let capture = Capture {
            name: key,
            field: field.trim_start(),
            reusable,
        };
        return Ok(Action::Call(
            name,
            super::arguments(name, expr.trim_end())?,
            Some(capture),
        ));
    }
    if reusable {
        return Err("reusable requires an inline out result".into());
    }
    if let Some(base) = rhs.strip_suffix(".w")
        && super::identifier(base.trim_end())
    {
        return Ok(Action::View(key, base.trim_end()));
    }
    Ok(Action::Instruction(rhs, Some(key)))
}

#[derive(Clone, Copy)]
pub struct Connection<'a> {
    pub name: &'a str,
    pub field: &'a str,
    pub register: &'a str,
    pub parameter: &'a str,
    pub producer: usize,
    first: usize,
    pub call: usize,
    pub reusable: bool,
    pub(super) slot: u128,
}

struct ResultName<'a> {
    origin: Connection<'a>,
    consumed: bool,
    viewed: bool,
    local: bool,
}

#[derive(Default)]
struct Iteration<'a> {
    number: usize,
    locals: Vec<&'a str>,
    imports: BTreeMap<&'a str, (usize, &'a str, usize)>,
}

#[derive(Default)]
pub(in super::super) struct Results<'a>(BTreeMap<&'a str, ResultName<'a>>, Option<Iteration<'a>>);

impl<'a> Results<'a> {
    pub fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }
    pub fn finish(&self) -> Result<()> {
        if let Some((name, r)) = self.0.iter().find(|(_, r)| !r.consumed) {
            return Err(format!(
                "unused inline result {name} from call {}",
                r.origin.call
            ));
        }
        Ok(())
    }
    pub(super) fn check_name(
        &self,
        name: &str,
        regs: &Bindings,
        values: &Constants,
        defs: &BTreeMap<&str, Helper>,
    ) -> Result<()> {
        if !name_ok(name)
            || name == "let"
            || name.len() > 64
            || self.0.contains_key(name)
            || defs.contains_key(name)
            || regs.contains_key(name)
            || values.contains_key(name)
        {
            return Err(format!("reserved or repeated inline result name {name}"));
        }
        Ok(())
    }
    pub fn begin_iteration(&mut self, number: usize) {
        self.1.get_or_insert_with(Iteration::default).number = number;
    }
    pub fn end_iteration(&mut self, last: bool) -> Result<()> {
        let Some(iter) = self.1.as_mut() else {
            return Err("missing iteration".into());
        };
        for key in iter.locals.drain(..) {
            if !self.0.remove(key).is_some_and(|r| r.consumed) {
                return Err(format!("unused inline result {key}"));
            }
        }
        for (key, (_, _, count)) in &iter.imports {
            if *count != iter.number + 1 {
                return Err(format!("missing expanded use of reusable result {key}"));
            }
        }
        if last {
            self.1 = None;
        }
        Ok(())
    }
    fn insert(&mut self, origin: Connection<'a>) {
        if let Some(iter) = &mut self.1 {
            iter.locals.push(origin.name)
        }
        self.0.insert(
            origin.name,
            ResultName {
                origin,
                consumed: false,
                viewed: false,
                local: self.1.is_some(),
            },
        );
    }
    pub(super) fn capture(
        &mut self,
        c: Capture<'a>,
        def: &Helper,
        local: &Bindings<'a>,
        call: usize,
        first: usize,
        producer: usize,
    ) -> Result<()> {
        if !def.params.iter().any(|p| {
            p.name == c.field
                && matches!(p.mode, Mode::Edit | Mode::Out)
                && (!c.reusable || p.mode == Mode::Out)
        }) {
            return Err(if c.reusable {
                "reusable requires an inline out result".into()
            } else {
                format!("expected edit or out result, found {}", c.field)
            });
        }
        let reg = local[c.field];
        self.define(c, reg, call, first, producer)
    }
    pub(super) fn define(
        &mut self,
        c: Capture<'a>,
        reg: &'a str,
        call: usize,
        first: usize,
        producer: usize,
    ) -> Result<()> {
        let (vector, index) = register(reg).ok_or("invalid result register")?;
        let slot = 1u128 << (index + if vector { 32 } else { 0 });
        self.insert(Connection {
            name: c.name,
            field: c.field,
            register: reg,
            parameter: "",
            producer,
            first,
            call,
            slot,
            reusable: c.reusable,
        });
        Ok(())
    }
    fn available(&mut self, key: &str) -> Result<&mut ResultName<'a>> {
        let value = self
            .0
            .get_mut(key)
            .ok_or_else(|| format!("unknown inline result {key}"))?;
        if self.1.is_some() && !value.local {
            return Err("an inline view must be declared in the producer's scope".into());
        }
        if value.consumed {
            return Err(format!("inline result {key} already consumed"));
        }
        Ok(value)
    }
    pub(super) fn view(&mut self, name: &'a str, base: &str) -> Result<()> {
        const WORDS: [&str; 18] = [
            "w0", "w1", "w2", "w3", "w4", "w5", "w6", "w7", "w8", "w9", "w10", "w11", "w12", "w13",
            "w14", "w15", "w16", "w17",
        ];
        let source = self.available(base)?;
        if source.origin.reusable {
            return Err("reusable results require the original register class".into());
        }
        if source.viewed || !source.origin.register.starts_with('x') {
            return Err(format!("expected an unviewed x result for {base}.w"));
        }
        source.viewed = true;
        let register = *WORDS
            .get(source.origin.slot.trailing_zeros() as usize)
            .ok_or("unsupported low-word result register")?;
        let origin = Connection {
            name,
            register,
            ..source.origin
        };
        self.insert(origin);
        Ok(())
    }
    // One source site, once per expansion. A late first use, omitted
    // iteration or second syntactic occurrence cannot hide in the loop.
    pub(super) fn take(
        &mut self,
        key: &str,
        parameter: &'a str,
        line: usize,
    ) -> Result<Option<Connection<'a>>> {
        let Some(value) = self.0.get_mut(key) else {
            return Ok(None);
        };
        if let Some(iter) = &mut self.1
            && !value.local
        {
            if !value.origin.reusable {
                return Err(format!("result {key} is not reusable in comptime for"));
            }
            let expected = iter
                .imports
                .entry(value.origin.name)
                .or_insert((line, parameter, 0));
            if *expected != (line, parameter, iter.number) || (iter.number == 0 && value.consumed) {
                return Err(format!(
                    "expected one use of reusable result {key} in every iteration"
                ));
            }
            expected.2 += 1;
        } else if value.consumed {
            return Err(format!("inline result {key} already consumed"));
        }
        value.consumed = true;
        Ok(Some(Connection {
            parameter,
            ..value.origin
        }))
    }
}

// The caller has already checked that helpers occupy contiguous runs
// of instructions. Labels can name their first word only. Convert the
// expansion's raw row numbers to word positions once layout is known.
pub(in super::super::super) fn layout(row: &mut Line, positions: &[usize]) -> Result<()> {
    for dep in &mut row.direct.inputs {
        dep.first = *positions
            .get(dep.first)
            .ok_or("invalid instruction start")?;
        dep.producer = *positions
            .get(dep.producer)
            .ok_or("invalid instruction result position")?;
    }
    for site in &mut row.calls {
        for dep in &mut site.connections {
            dep.first = *positions
                .get(dep.first)
                .ok_or("invalid instruction start")?;
            dep.producer = *positions
                .get(dep.producer)
                .ok_or("invalid inline result position")?;
        }
    }
    Ok(())
}

pub(in super::super::super) fn check<'a>(
    rows: &[Line],
    graph: impl Iterator<Item = (u128, &'a [usize])>,
) -> Result<()> {
    if !rows.iter().any(|r| r.connections().next().is_some()) {
        return Ok(());
    }
    check_edges(rows, graph, 1_048_576)
}

// Charge each edge once to build the reverse graph, then once per
// traversal. Repeated visits within a search stop at the same row.
pub(super) fn check_edges<'a>(
    rows: &[Line],
    graph: impl Iterator<Item = (u128, &'a [usize])>,
    mut budget: usize,
) -> Result<()> {
    let limit = "inline result analysis exceeds work limit";
    let mut predecessors = vec![Vec::new(); rows.len()];
    let mut writes = Vec::with_capacity(rows.len());
    for (pc, (modified, edges)) in graph.enumerate() {
        budget = budget.checked_sub(edges.len()).ok_or(limit)?;
        writes.push(modified);
        for (ordinal, &to) in edges.iter().enumerate() {
            // @ref LLP 0049.017.010.002#passing-exits-to-machine-helpers
            // Keep parallel edges distinct even at a zero-length join.
            let escape = ordinal == 0 && rows.get(pc).is_some_and(|r| r.direct.exit.is_some());
            predecessors
                .get_mut(to)
                .ok_or("invalid inline successor")?
                .push((pc, escape));
        }
    }
    if writes.len() != rows.len() {
        return Err("missing inline effects".into());
    }
    let mut seen = vec![0; rows.len()];
    let mut generation = 0;
    let mut pending = Vec::new();
    for (pc, row) in rows.iter().enumerate() {
        for dep in row.connections() {
            generation += 1;
            pending.push(pc);
            while let Some(next) = pending.pop() {
                let fail = |at, why| {
                    row.error(&format!(
                        "stale inline result {} from call {} (word {}, {}) for {} at word {pc}: {why} at word {at}",
                        dep.name, dep.call, dep.producer, dep.register, dep.parameter
                    ))
                };
                if next == 0 || predecessors[next].is_empty() {
                    return Err(fail(next, "missing producer"));
                }
                for &(pred, escape) in &predecessors[next] {
                    budget = budget.checked_sub(1).ok_or(limit)?;
                    // A producer that reenters and escapes without a write
                    // cannot supply the value from its previous completion.
                    if escape && (dep.first..=dep.producer).contains(&pred) {
                        return Err(fail(pred, "exit bypasses result"));
                    }
                    if pred == dep.producer {
                        continue;
                    }
                    if pred == pc && !dep.reusable {
                        return Err(fail(pred, "repeated consumer"));
                    }
                    if writes[pred] & dep.slot != 0 {
                        return Err(fail(pred, "overwritten register"));
                    }
                    if seen[pred] != generation {
                        seen[pred] = generation;
                        pending.push(pred);
                    }
                }
            }
        }
    }
    Ok(())
}
