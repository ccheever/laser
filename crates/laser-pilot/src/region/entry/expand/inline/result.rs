//! @ref LLP 0049.019.005#check-both-uses — a name is a connection
//! between two expanded calls. Neither a binding nor a view emits code.
use super::{Bindings, Constants, Helper, Line, Mode, Result, called, name_ok, register};
use std::collections::BTreeMap;

pub(super) enum Action<'a> {
    Call(&'a str, &'a str, Option<(&'a str, &'a str)>),
    View(&'a str, &'a str),
    Instruction,
}

pub(super) fn action(text: &str) -> Result<Action<'_>> {
    let (expr, capture) = if let Some(binding) = text.strip_prefix("let ") {
        let (name, rhs) = binding
            .split_once('=')
            .ok_or("expected let result=call(...).field")?;
        let name = name.trim();
        let (base, field) = rhs
            .trim()
            .rsplit_once('.')
            .ok_or("expected inline result projection")?;
        let (base, field) = (base.trim_end(), field.trim_start());
        if field == "w" && called(base).is_none() {
            return Ok(Action::View(name, base));
        }
        (base, Some((name, field)))
    } else {
        (text, None)
    };
    if let Some(name) = called(expr) {
        return Ok(Action::Call(name, super::arguments(name, expr)?, capture));
    }
    if capture.is_some() {
        return Err("expected inline call result".into());
    }
    Ok(Action::Instruction)
}

#[derive(Clone, Copy)]
pub struct Connection<'a> {
    pub name: &'a str,
    pub field: &'a str,
    pub register: &'a str,
    pub parameter: &'a str,
    pub producer: usize,
    pub call: usize,
    slot: u128,
}

struct ResultName<'a> {
    origin: Connection<'a>,
    consumed: bool,
    viewed: bool,
}

#[derive(Default)]
pub(in super::super) struct Results<'a>(BTreeMap<&'a str, ResultName<'a>>);

impl<'a> Results<'a> {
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
    pub(super) fn capture(
        &mut self,
        name: &'a str,
        field: &'a str,
        def: &Helper,
        local: &Bindings<'a>,
        call: usize,
        producer: usize,
    ) -> Result<()> {
        if !def
            .params
            .iter()
            .any(|p| p.name == field && matches!(p.mode, Mode::Edit | Mode::Out))
        {
            return Err(format!("expected edit or out result, found {field}"));
        }
        let reg = local[field];
        let (vector, index) = register(reg).ok_or("invalid result register")?;
        let slot = 1u128 << (index + if vector { 32 } else { 0 });
        let origin = Connection {
            name,
            field,
            register: reg,
            parameter: "",
            producer,
            call,
            slot,
        };
        self.0.insert(
            name,
            ResultName {
                origin,
                consumed: false,
                viewed: false,
            },
        );
        Ok(())
    }
    fn available(&mut self, key: &str) -> Result<&mut ResultName<'a>> {
        let value = self
            .0
            .get_mut(key)
            .ok_or_else(|| format!("unknown inline result {key}"))?;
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
        self.0.insert(
            name,
            ResultName {
                origin,
                consumed: false,
                viewed: false,
            },
        );
        Ok(())
    }
    pub(super) fn take(&mut self, key: &str, parameter: &'a str) -> Result<Option<Connection<'a>>> {
        if !self.0.contains_key(key) {
            return Ok(None);
        }
        let value = self.available(key)?;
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
    for site in &mut row.calls {
        for dep in &mut site.connections {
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
    if !rows
        .iter()
        .any(|r| r.calls.iter().any(|c| !c.connections.is_empty()))
    {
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
        for &to in edges {
            predecessors
                .get_mut(to)
                .ok_or("invalid inline successor")?
                .push(pc);
        }
    }
    if writes.len() != rows.len() {
        return Err("missing inline effects".into());
    }
    let mut seen = vec![0; rows.len()];
    let mut generation = 0;
    let mut pending = Vec::new();
    for (pc, row) in rows.iter().enumerate() {
        for dep in row.calls.iter().flat_map(|c| &c.connections) {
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
                for &pred in &predecessors[next] {
                    budget = budget.checked_sub(1).ok_or(limit)?;
                    if pred == dep.producer {
                        continue;
                    }
                    if pred == pc {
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
