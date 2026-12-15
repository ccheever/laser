// Projection of the typed spec loan described in PLAN.md. No formatting
// or schema parsing belongs to this ABI adapter.
use crate::spec::{FlagSpec, OpSpec};
use crate::table::{BUDGET, GLOBAL_FLAGS, GLOBAL_REFUSALS, HOSTS};

pub struct Loan(pub Vec<u8>);
impl Loan {
    fn end(&self) -> u32 {
        self.0.len().try_into().unwrap()
    }
    fn words(&mut self, fields: &[u32]) -> u32 {
        let at = self.end();
        for x in fields {
            self.0.extend(x.to_le_bytes());
        }
        at
    }
    fn text(&mut self, s: &str) -> u32 {
        let at = self.words(&[s.len().try_into().unwrap()]);
        self.0.extend(s.as_bytes());
        at
    }
    fn list(&mut self, items: &[u32]) -> u32 {
        let at = self.words(&[items.len().try_into().unwrap()]);
        self.words(items);
        at
    }
    fn strings<'a>(&mut self, items: impl Iterator<Item = &'a str>) -> u32 {
        let values: Vec<_> = items.map(|t| self.text(t)).collect();
        self.list(&values)
    }
    fn flags(&mut self, flags: &[FlagSpec]) -> u32 {
        let rows: Vec<_> = flags
            .iter()
            .map(|f| {
                let name = self.text(f.name);
                let help = self.text(f.help);
                self.words(&[name, help])
            })
            .collect();
        self.list(&rows)
    }
    pub fn row(&mut self, op: &OpSpec, ordinal: u32) -> u32 {
        let verb = self.text(op.verb);
        let summary = self.text(op.summary);
        let description = self.text(op.description);
        let hosts = self.strings(op.hosts.iter().copied());
        let target = op.target.as_ref().map_or(0, |t| {
            let name = self.text(t.name);
            let help = self.text(t.help);
            self.words(&[name, t.required.into(), help])
        });
        let flags = self.flags(op.flags);
        let args: Vec<_> = op
            .args
            .iter()
            .map(|a| {
                let name = self.text(a.name);
                let help = self.text(a.help);
                let bounds = a.range.map_or(0, |(lo, hi)| {
                    let at = self.end();
                    self.0.extend(lo.to_le_bytes());
                    self.0.extend(hi.to_le_bytes());
                    at
                });
                self.words(&[
                    name,
                    a.kind as u32,
                    a.positional.into(),
                    a.required.into(),
                    help,
                    bounds,
                ])
            })
            .collect();
        let args = self.list(&args);
        let effects = self.list(
            &op.side_effects
                .iter()
                .map(|x| *x as u32)
                .collect::<Vec<_>>(),
        );
        let refusals = self.strings(op.refusals.iter().map(|id| id.name));
        let output = self.text(op.output);
        let refused = op.refused.map_or(0, |s| self.text(s));
        self.words(&[
            verb,
            summary,
            description,
            ordinal,
            hosts,
            op.engine.into(),
            op.host_optional.into(),
            target,
            flags,
            args,
            effects,
            op.progress as u32,
            op.cancellation as u32,
            refusals,
            output,
            refused,
        ])
    }
    // The grammar owns global flags. Only the caller's row crosses here.
    pub fn single(op: &OpSpec) -> (Self, u32) {
        let mut data = Self(Vec::with_capacity(2048));
        data.words(&[0]);
        let row = data.row(op, 0);
        (data, row)
    }

    pub fn table(ops: &[OpSpec]) -> (Self, Vec<u32>) {
        Self::grammar(ops, HOSTS, GLOBAL_FLAGS)
    }

    pub fn grammar(ops: &[OpSpec], hosts: &[&str], globals: &[FlagSpec]) -> (Self, Vec<u32>) {
        let mut data = Self(vec![0; 24]);
        let rows: Vec<_> = ops
            .iter()
            .enumerate()
            .map(|(i, op)| data.row(op, i as u32))
            .collect();
        let ops = data.list(&rows);
        let hosts = data.strings(hosts.iter().copied());
        let globals = data.flags(globals);
        let refusals = data.strings(GLOBAL_REFUSALS.iter().map(|id| id.name));
        let budget = data.words(&[BUDGET.verbs.try_into().unwrap()]);
        data.0.extend((BUDGET.help_bytes as u64).to_le_bytes());
        for (dst, ptr) in data.0[4..24]
            .chunks_exact_mut(4)
            .zip([ops, hosts, globals, refusals, budget])
        {
            dst.copy_from_slice(&ptr.to_le_bytes());
        }
        (data, rows)
    }
}
