//! @ref LLP 0049.017.011#checking-the-k-caller
//! Export a closed direct call graph. Only checked IR determines argument
//! order, mutability, physical record fields and which bodies are reached.
use super::{Budget, IrModule, IrStmt, ParamMode, PureExpr, Result, Ty, U32, U64};
use laser_ir::{FnId, LocalId, OwnershipKind, RecordDef};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

// Local IDs are u32. Keep record slots disjoint from scalars and
// from each other, even for local zero and the last possible field.
pub(super) fn field(id: LocalId, index: u32) -> u128 {
    ((u128::from(id.0) + 1) << 32) + u128::from(index)
}

fn record(m: &IrModule, ty: Ty) -> Result<&RecordDef> {
    if let Ty::Record(id) = ty
        && let Some(r) = RecordDef::resolved(&m.records, id)
        && r.ownership == OwnershipKind::Copy
        && (1..=32).contains(&r.fields.len())
        && r.name.len() <= 256
        && r.fields
            .iter()
            .all(|f| matches!(f.ty, U32 | U64) && f.name.len() <= 256)
    {
        return Ok(r);
    }
    Err("expected a flat record with 1 to 32 word fields and names up to 256 bytes".into())
}

fn layout(m: &IrModule, ty: Ty) -> Result<String> {
    if matches!(ty, U32 | U64) {
        return Ok(format!("(.scalar {})", if ty == U32 { 4 } else { 8 }));
    }
    let r = record(m, ty)?;
    let fields = r
        .fields
        .iter()
        .map(|f| format!("⟨{:?}, {}, {}⟩", f.name.as_bytes(), f.offset, f.size))
        .collect::<Vec<_>>()
        .join(", ");
    Ok(format!(
        "(.record {:?} {} {} [{fields}])",
        r.name.as_bytes(),
        r.size,
        r.align
    ))
}

fn slots(m: &IrModule, ty: Ty, id: LocalId) -> Result<Vec<u128>> {
    if matches!(ty, U32 | U64) {
        return Ok(vec![u128::from(id.0)]);
    }
    Ok((0..record(m, ty)?.fields.len())
        .map(|i| field(id, i as u32))
        .collect())
}

// Stable under unrelated edits. Escape the underscore too so distinct
// byte strings remain distinct. Names in the data stay as byte lists.
fn key(name: &str) -> String {
    let mut out = String::new();
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() {
            out.push(char::from(b));
        } else {
            write!(out, "_{b:02x}").unwrap();
        }
    }
    out
}

struct Graph<'a> {
    m: &'a IrModule,
    budget: Budget,
    providers: BTreeSet<&'a str>,
    // Count the longest path through each shared helper once. The height
    // of a cached subtree still contributes to its next parent's depth.
    path: Vec<(FnId, usize)>,
    height: BTreeMap<FnId, usize>,
    text: String,
}

impl Graph<'_> {
    fn values(&mut self, x: &PureExpr, depth: usize) -> Result<String> {
        let xs = match x {
            PureExpr::RecordLit { fields, .. } => {
                if fields.len() != record(self.m, x.ty())?.fields.len() {
                    return Err("record literal field count mismatch".into());
                }
                fields
                    .iter()
                    .map(|v| self.budget.expr(v, depth + 1))
                    .collect::<Result<Vec<_>>>()?
            }
            PureExpr::Local(id, ty @ Ty::Record(_), _) => {
                let mut fields = Vec::new();
                for slot in slots(self.m, *ty, *id)? {
                    self.budget.take(depth + 1)?;
                    fields.push(format!("(.get {slot})"));
                }
                fields
            }
            _ => vec![self.budget.expr(x, depth)?],
        };
        Ok(format!("[{}]", xs.join(", ")))
    }

    fn argument(&mut self, mode: ParamMode, x: &PureExpr, depth: usize) -> Result<String> {
        self.budget.take(depth)?;
        match (mode, x) {
            (ParamMode::In, PureExpr::Local(id, Ty::Slice { .. }, _)) => {
                Ok(format!(".read {}", id.0))
            }
            (ParamMode::InOut, PureExpr::Local(id, Ty::Slice { writable: true, .. }, _)) => {
                Ok(format!(".edit {}", id.0))
            }
            (ParamMode::In, _) if matches!(x.ty(), U32 | U64) => {
                let arg = if x.ty() == U32 { "u32" } else { "u64" };
                Ok(format!(".{arg} {}", self.budget.expr(x, depth)?))
            }
            _ => Err("unsupported call argument in composition".into()),
        }
    }

    fn code(&mut self, body: &[IrStmt], depth: usize) -> Result<String> {
        let mut ops = Vec::new();
        for stmt in body {
            self.budget.take(depth)?;
            let d = depth + 1;
            ops.push(match stmt {
                IrStmt::Let { dst, value, .. } | IrStmt::Assign { dst, value, .. } => {
                    let ids = slots(self.m, value.ty(), *dst)?;
                    format!("Compose.bind {ids:?} {}", self.values(value, d)?)
                }
                IrStmt::Call {
                    dst: Some(dst),
                    callee,
                    args,
                    is_try: false,
                    on_err_drops,
                    ..
                } if on_err_drops.is_empty() => {
                    let child = self.visit(*callee, d)?;
                    let (_, height) = self.path.last_mut().unwrap();
                    *height = (*height).max(1 + child);
                    let target = self.m.func(*callee);
                    let ids = slots(self.m, target.ret_ty, *dst)?;
                    let terms = args
                        .iter()
                        .map(|(mode, x)| self.argument(*mode, x, d))
                        .collect::<Result<Vec<_>>>()?
                        .join(", ");
                    format!("Compose.call {ids:?} proc_{} [{terms}]", key(&target.name))
                }
                IrStmt::If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } => format!(
                    "Compose.branch {} {} {}",
                    self.budget.test(cond, d)?,
                    self.code(then_body, d)?,
                    self.code(else_body, d)?
                ),
                IrStmt::Return { value: Some(x), .. } => {
                    format!("Compose.finish {}", self.values(x, d)?)
                }
                _ => {
                    return Err(
                        "composition supports direct calls, word bindings, branches and returns"
                            .into(),
                    );
                }
            });
        }
        Ok(format!("[{}]", ops.join(",\n ")))
    }

    fn visit(&mut self, id: FnId, depth: usize) -> Result<usize> {
        if let Some(&height) = self.height.get(&id) {
            return Ok(height);
        }
        if self.path.iter().any(|(node, _)| *node == id) {
            return Err("composition requires acyclic direct calls".into());
        }
        if self.path.len() >= 32 {
            return Err("composition exceeds 32 calls".into());
        }
        self.path.push((id, 1));
        let f = self.m.func(id);
        if !f.facets.no_gc
            || !f.certify.no_alloc
            || f.facets.raw
            || f.facets.may_gc
            || f.facets.fail_sum.is_some()
            || f.facets.preserve_none
            || f.facets.must_tail
            || f.operation.is_some()
            || f.view_method
            || !f.validated.is_empty()
            || !f.requires.is_empty()
            || !f.ensures.is_empty()
        {
            return Err(format!(
                "expected plain no_gc, certify no_alloc without contracts on {}",
                f.name
            ));
        }
        self.budget.take(depth)?;
        for _ in &f.params {
            self.budget.take(depth)?;
        }
        let tag = key(&f.name);
        let rhs = if self.providers.contains(f.name.as_str()) {
            laser_pilot::region::entry::inspect::check_source_abi(self.m, &f.name)?;
            // Leaf expressions have no field environment.
            self.budget.fields = false;
            let body = super::quote(&mut self.budget, f)?;
            self.budget.fields = true;
            writeln!(self.text, "def source_{tag} : Definition := {body}").unwrap();
            format!("Compose.leaf source_{tag}")
        } else {
            let params = super::parameters(f)?;
            let shape = layout(self.m, f.ret_ty)?;
            let code = self.code(&f.body, depth)?;
            format!(
                "Compose.caller {:?} [{params}] {shape} {}\n {code}",
                f.name.as_bytes(),
                f.export_abi
            )
        };
        // A private helper can reduce inside a client's proof. Keep the
        // public calls opaque to simp until the client names them.
        let kind = if f.is_pub { "def" } else { "abbrev" };
        writeln!(self.text, "{kind} proc_{tag} : Compose.Function := {rhs}").unwrap();
        let (_, height) = self.path.pop().unwrap();
        if height > 32 {
            return Err("composition exceeds 32 calls".into());
        }
        self.height.insert(id, height);
        Ok(height)
    }
}

pub(crate) fn program(m: &IrModule, root: &str, leaves: &str) -> Result<String> {
    Ok(with_exports(m, root, leaves)?.0)
}

pub(crate) fn with_exports(
    m: &IrModule,
    root: &str,
    leaves: &str,
) -> Result<(String, BTreeSet<String>)> {
    let f = m
        .functions
        .iter()
        .find(|f| f.name == root && f.is_pub)
        .ok_or("expected a public K caller")?;
    let mut providers = BTreeSet::new();
    for name in leaves.split(',') {
        if name.is_empty() || name == root || !providers.insert(name) || providers.len() > 64 {
            return Err("expected 1 to 64 distinct providers other than the caller".into());
        }
    }
    let mut g = Graph {
        m,
        budget: Budget {
            remaining: 2048,
            fields: true,
        },
        providers,
        path: Vec::new(),
        height: BTreeMap::new(),
        text: "namespace Laser.Portable.Composed\n".into(),
    };
    g.visit(f.id, 0)?;
    for &name in &g.providers {
        if !g.height.keys().any(|&id| m.func(id).name == name) {
            return Err(format!(
                "provider {name} is missing or unreachable from {root}"
            ));
        }
    }
    writeln!(
        g.text,
        "def root := proc_{}\nend Laser.Portable.Composed",
        key(&f.name)
    )
    .unwrap();
    let exports = g
        .height
        .keys()
        .map(|id| m.func(*id))
        .filter(|f| f.export_abi && f.is_pub)
        .map(|f| f.name.clone())
        .collect();
    Ok((g.text, exports))
}

#[cfg(test)]
mod tests;
