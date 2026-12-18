//! @ref LLP 0046.019#revision — expose the validated u64 computation
//! as data. Indices name earlier nodes. Assignments rebind a local only
//! after the complete right side has been translated.
use laser_ir::{IrFunction, IrStmt, LocalId, PureExpr, ScalarTy, Ty};
use laser_syntax::{BinOp, compact::MachineLeaf};

const WORD: Ty = Ty::Scalar(ScalarTy::U64);
const LIMIT: usize = 256;
type Result<T> = std::result::Result<T, &'static str>;

// Closed operation tags are chosen by the extractor, never by source text.
// One set of indices feeds both the public query and the model.
struct Iteration {
    inputs: Vec<usize>,
    body: Vec<Node>,
    next: Vec<usize>,
}

struct Node {
    iteration: Option<Box<Iteration>>,
    tag: &'static str,
    op: Option<&'static str>,
    args: Vec<u64>,
}

impl Node {
    fn new(tag: &'static str, args: &[u64]) -> Self {
        Self {
            iteration: None,
            tag,
            op: None,
            args: args.to_vec(),
        }
    }
    fn operation(tag: &'static str, op: &'static str, args: &[usize]) -> Self {
        Self {
            iteration: None,
            tag,
            op: Some(op),
            args: args.iter().map(|&i| i as u64).collect(),
        }
    }
    fn json(&self) -> String {
        if let Some(it) = &self.iteration {
            let body = it.body.iter().map(Node::json).collect::<Vec<_>>().join(",");
            return format!(
                r#"["loop",{},{:?},[{}],{:?}]"#,
                self.args[0], it.inputs, body, it.next
            );
        }
        let mut fields = vec![format!("{:?}", self.tag)];
        if let Some(op) = self.op {
            fields.push(format!("{op:?}"));
        }
        fields.extend(self.args.iter().map(u64::to_string));
        format!("[{}]", fields.join(","))
    }
    fn lean(&self) -> String {
        if let Some(it) = &self.iteration {
            let body = it.body.iter().map(Node::lean).collect::<Vec<_>>().join(",");
            return format!(
                ".loop {} {:?} ⟨[{}],{:?}⟩",
                self.args[0], it.inputs, body, it.next
            );
        }
        let mut fields = vec![format!(".{}", self.tag)];
        if let Some(op) = self.op {
            fields.push(format!(".{op}"));
        }
        fields.extend(self.args.iter().map(u64::to_string));
        fields.join(" ")
    }
}

pub(super) struct Computation {
    nodes: Vec<Node>,
    pub(super) results: Vec<usize>,
}

impl Computation {
    pub(super) fn lean(&self) -> String {
        format!(
            "[{}]",
            self.nodes
                .iter()
                .map(Node::lean)
                .collect::<Vec<_>>()
                .join(",")
        )
    }
}

struct Body {
    base: usize,
    extra: usize,
    nodes: Vec<Node>,
    locals: Vec<Option<usize>>,
}

impl Body {
    fn new(f: &IrFunction) -> Self {
        Self {
            nodes: Vec::new(),
            locals: vec![None; f.locals.len()],
            base: 0,
            extra: 0,
        }
    }

    // @ref LLP 0046.026#revision — preserve distinct binding identities,
    // even if several inputs initially refer to the same outer node.
    fn counted(&mut self, f: &IrFunction, iv: LocalId, count: u64, stmts: &[IrStmt]) -> Result<()> {
        fn visit(expr: &PureExpr, seen: &mut [bool]) -> Result<()> {
            match expr {
                PureExpr::Local(id, ..) => {
                    *seen.get_mut(id.0 as usize).ok_or("unknown local")? = true
                }
                PureExpr::Cast { expr, .. } => visit(expr, seen)?,
                PureExpr::Binary { lhs, rhs, .. } => {
                    visit(lhs, seen)?;
                    visit(rhs, seen)?;
                }
                _ => {}
            }
            Ok(())
        }
        if self.extra != 0 {
            return Err("expected at most one counted loop in machine proof");
        }
        let mut seen = vec![false; self.locals.len()];
        let mut writes = vec![false; self.locals.len()];
        for stmt in stmts {
            let (dst, value) = match stmt {
                IrStmt::Let { dst, value, .. } => {
                    if self
                        .locals
                        .get(dst.0 as usize)
                        .ok_or("unknown local")?
                        .is_some()
                    {
                        return Err("unexpected redefinition in machine proof loop");
                    }
                    (dst, value)
                }
                IrStmt::Assign { dst, value, .. } => {
                    *writes.get_mut(dst.0 as usize).ok_or("unknown local")? = true;
                    (dst, value)
                }
                _ => return Err("machine proof loop needs total u64 bindings"),
            };
            seen[dst.0 as usize] = true;
            visit(value, &mut seen)?;
            if *seen.get(iv.0 as usize).ok_or("unknown loop counter")? {
                return Err("machine proof loop needs an unused counter");
            }
            if f.locals[dst.0 as usize].ty != WORD {
                return Err("machine proof loop expects u64 locals");
            }
        }
        let mut inputs = Vec::new();
        let mut captured = Vec::new();
        let mut inner = Self::new(f);
        for (i, slot) in self.locals.iter().enumerate() {
            if let Some(id) = *slot
                && seen[i]
            {
                inner.locals[i] = Some(inputs.len());
                inputs.push(id);
                captured.push(i);
            }
        }
        // @ref LLP 0049.011.002#revision — state slots are not ABI registers.
        if inputs.is_empty() || 2 * inputs.len() + self.nodes.len() + 1 > LIMIT {
            return Err("machine proof loop needs nonempty state within 256 nodes");
        }
        inner.base = inputs.len();
        for s in stmts {
            let (IrStmt::Let { dst, value, .. } | IrStmt::Assign { dst, value, .. }) = s else {
                return Err("unsupported machine proof loop statement");
            };
            if matches!(s, IrStmt::Assign { .. }) && inner.locals[dst.0 as usize].is_none() {
                return Err("uninitialized machine proof loop local");
            }
            let id = inner.expr(value)?;
            inner.bind(*dst, id)?;
        }
        let next = captured
            .iter()
            .map(|&i| inner.locals[i].ok_or("missing machine proof update"))
            .collect::<Result<Vec<_>>>()?;
        self.extra = inputs.len() + next.len() + inner.nodes.len();
        let mut node = Node::new("loop", &[count]);
        node.iteration = Some(Box::new(Iteration {
            inputs,
            body: inner.nodes,
            next,
        }));
        let base = self.push(node)?;
        for (slot, i) in captured.into_iter().enumerate() {
            if writes[i] {
                self.locals[i] = Some(if slot == 0 {
                    base
                } else {
                    self.push(Node::new("slot", &[base as u64, slot as u64]))?
                });
            }
        }
        Ok(())
    }

    fn push(&mut self, node: Node) -> Result<usize> {
        let id = self.nodes.len() + self.base;
        if id + self.extra >= LIMIT {
            return Err("machine proof input exceeds 256 nodes");
        }
        self.nodes.push(node);
        Ok(id)
    }

    fn bind(&mut self, dst: LocalId, id: usize) -> Result<()> {
        *self.locals.get_mut(dst.0 as usize).ok_or("unknown local")? = Some(id);
        Ok(())
    }

    fn expr(&mut self, value: &PureExpr) -> Result<usize> {
        use BinOp::*;
        if value.ty() != WORD {
            return Err("machine proof expects u64 operands");
        }
        match value {
            PureExpr::Int(n, ..) if u64::try_from(*n).is_ok() => {
                self.push(Node::new("lit", &[*n as u64]))
            }
            PureExpr::Local(id, ..) => self
                .locals
                .get(id.0 as usize)
                .copied()
                .flatten()
                .ok_or("uninitialized machine proof local"),
            // @ref LLP 0049.017.007#revision — a read node is already
            // zero extended on the tape. No implicit narrow arithmetic.
            PureExpr::Cast {
                expr,
                to: ScalarTy::U64,
                sign_ext_bits: 0,
                ..
            } => {
                let PureExpr::Local(id, Ty::Scalar(ScalarTy::U32), _) = **expr else {
                    return Err("expected a direct u32 read");
                };
                self.locals
                    .get(id.0 as usize)
                    .copied()
                    .flatten()
                    .ok_or("uninitialized u32 read")
            }
            PureExpr::Binary { op, lhs, rhs, .. } => {
                let x = self.expr(lhs)?;
                if matches!(op, Shl | Shr) {
                    let PureExpr::Int(k @ 0..=63, WORD, _) = **rhs else {
                        return Err("expected constant shift");
                    };
                    let tag = if *op == Shl { "left" } else { "right" };
                    return self.push(Node::new(tag, &[x as u64, k as u64]));
                }
                let tag = match op {
                    WrapAdd => "add",
                    WrapSub => "sub",
                    WrapMul => "mul",
                    BitAnd => "band",
                    BitOr => "bor",
                    BitXor => "xor",
                    _ => return Err("unsupported machine proof operator"),
                };
                let y = self.expr(rhs)?;
                self.push(Node::operation("binary", tag, &[x, y]))
            }
            _ => Err("unsupported machine proof value"),
        }
    }

    fn result(&mut self, stmts: &[IrStmt]) -> Result<usize> {
        let [
            IrStmt::Return {
                value: Some(expr), ..
            },
        ] = stmts
        else {
            return Err("expected a single machine proof result");
        };
        self.expr(expr)
    }

    fn finish(&mut self, exit: &IrStmt) -> Result<usize> {
        use BinOp::*;
        if let IrStmt::If {
            cond: PureExpr::Binary { op, lhs, rhs, .. },
            then_body,
            else_body,
            ..
        } = exit
        {
            let tag = match op {
                Eq => "eq",
                Ne => "ne",
                Lt => "lt",
                Le => "le",
                Gt => "gt",
                Ge => "ge",
                _ => return Err("unsupported machine proof condition"),
            };
            let x = self.expr(lhs)?;
            let y = self.expr(rhs)?;
            let yes = self.result(then_body)?;
            let no = self.result(else_body)?;
            self.push(Node::operation("select", tag, &[x, y, yes, no]))
        } else {
            self.result(std::slice::from_ref(exit))
        }
    }
}

// The syntax checker accepts a wider set than this proof translation.
pub(super) fn extract(
    f: &IrFunction,
    leaf: &MachineLeaf,
    row: Option<&laser_ir::RecordDef>,
) -> Result<Computation> {
    if f.ret_ty != row.map_or(WORD, |r| Ty::Record(r.id)) || f.params.len() != leaf.layout().len() {
        return Err("unexpected machine proof signature");
    }
    let mut body = Body::new(f);
    let mut offsets = vec![0; f.params.len()];
    for (n, (&id, &input)) in f.params.iter().zip(leaf.layout()).enumerate() {
        if Some(f.locals[id.0 as usize].ty) != super::input_type(input) {
            return Err("unexpected proof input type");
        }
        if input.unit == 0 {
            let arg = body.push(Node::new("arg", &[n as u64]))?;
            body.bind(id, arg)?;
        }
    }
    // @ref LLP 0046.031#revision — serialize the parameter and
    // original source index. Keep the stream position local to each one.
    let mut read = |slice: LocalId, index: i128, unit: u8| {
        let n = f
            .params
            .iter()
            .position(|&p| p == slice)
            .ok_or("unexpected view name")?;
        let input = leaf.layout()[n];
        if input.unit != unit || offsets[n] >= input.bytes || index != i128::from(offsets[n] / unit)
        {
            return Err("unexpected view subscript");
        }
        offsets[n] += super::stride(unit);
        Ok(Node::new("read", &[n as u64, index as u64]))
    };
    let (exit, stmts) = f.body.split_last().ok_or("missing machine proof result")?;
    for stmt in stmts {
        // A named u32 can only alias a previously loaded element. Neither
        // a computed narrow result nor a cast from a wider value is a read.
        if let IrStmt::Let {
            dst,
            value: PureExpr::Local(src, Ty::Scalar(ScalarTy::U32), _),
            ..
        } = stmt
            && super::load_unit(f, *dst) == Some(4)
            && super::load_unit(f, *src) == Some(4)
        {
            let node = body.locals[src.0 as usize].ok_or("uninitialized u32 binding")?;
            body.bind(*dst, node)?;
            continue;
        }
        let (dst, id) = match stmt {
            IrStmt::Let { dst, value, .. } | IrStmt::Assign { dst, value, .. } => {
                (*dst, body.expr(value)?)
            }
            IrStmt::BuiltinCall {
                dst: Some(dst),
                name,
                args,
                ..
            } => {
                let (tag, n) = super::packed_tag(name).ok_or("unsupported packed operation")?;
                if args.len() != n {
                    return Err("unexpected packed arity");
                }
                let indices = args
                    .iter()
                    .map(|(_, a)| body.expr(a).map(|i| i as u64))
                    .collect::<Result<Vec<_>>>()?;
                (*dst, body.push(Node::new(tag, &indices))?)
            }
            IrStmt::ForCounted {
                iv,
                start: PureExpr::Int(0, ..),
                end: PureExpr::Int(n @ 1..=64, ..),
                invariants,
                body: step,
                span: _,
            } if invariants.is_empty() => {
                body.counted(f, *iv, *n as u64, step)?;
                continue;
            }
            IrStmt::SliceReadLe {
                dst,
                slice,
                index: PureExpr::Int(i, ..),
                width: 8,
                signed: false,
                ..
            } => (*dst, body.push(read(*slice, *i, 1)?)?),
            IrStmt::SliceLoad {
                dst,
                slice,
                index: PureExpr::Int(i, ..),
                unchecked: false,
                ..
            } => {
                let unit = super::load_unit(f, *dst).ok_or("expected u32 or u64 subscript")?;
                (*dst, body.push(read(*slice, *i, unit)?)?)
            }
            _ => {
                return Err("machine proof requires total u64 bindings and a final result");
            }
        };
        if !matches!(stmt, IrStmt::SliceLoad { .. })
            && f.locals.get(dst.0 as usize).map(|v| v.ty) != Some(WORD)
        {
            return Err("machine proof expects u64 bindings");
        }
        body.bind(dst, id)?;
    }
    if offsets
        .iter()
        .zip(leaf.layout())
        .any(|(&n, p)| n != p.bytes)
    {
        return Err("incomplete machine proof view");
    }
    if let Some(row) = row {
        let IrStmt::Return {
            value: Some(PureExpr::RecordLit { record, fields, .. }),
            ..
        } = exit
        else {
            return Err("expected a record literal");
        };
        if *record != row.id
            || fields.len() != row.fields.len()
            || row.fields.iter().any(|f| f.ty != WORD)
        {
            return Err("machine proof record mismatch");
        }
        let results = fields
            .iter()
            .map(|v| body.expr(v))
            .collect::<Result<Vec<_>>>()?;
        Ok(Computation {
            nodes: body.nodes,
            results,
        })
    } else {
        let result = body.finish(exit)?;
        Ok(Computation {
            nodes: body.nodes,
            results: vec![result],
        })
    }
}

pub fn packet(
    f: &IrFunction,
    leaf: &MachineLeaf,
    row: Option<&laser_ir::RecordDef>,
) -> Result<String> {
    let Computation { nodes, results } = extract(f, leaf, row)?;
    let params = leaf
        .layout()
        .iter()
        .map(|p| match p.unit {
            1 => "Slice[u8]",
            4 => "Slice[u32]",
            8 => "Slice[u64]",
            _ => "u64",
        })
        .collect::<Vec<_>>();
    let version = if leaf.layout().iter().any(|p| p.unit == 4) {
        3
    } else if row.is_some() {
        2
    } else {
        1
    };
    let encoded = nodes
        .into_iter()
        .map(|mut node| {
            // Preserve the one-view JSON shorthand. Lean always gets the ordinal.
            if node.tag == "read" && params.len() == 1 {
                node.args.remove(0);
            }
            node.json()
        })
        .collect::<Vec<_>>()
        .join(",");
    if let Some(row) = row {
        let names = row
            .fields
            .iter()
            .map(|f| f.name.as_str())
            .collect::<Vec<_>>();
        let ty = &row.name;
        return Ok(format!(
            r#","proof_input":{{"version":{version},"params":{params:?},"returns":"{ty}","u64_fields":{names:?},"nodes":[{}],"results":{results:?}}}"#,
            encoded
        ));
    }
    let result = results[0];
    Ok(format!(
        r#","proof_input":{{"version":{version},"params":{params:?},"returns":"u64","nodes":[{}],"result":{result}}}"#,
        encoded
    ))
}

// @ref LLP 0049.012.006#revision — a bounded search hint, never
// an input to the proof. Keep layout and ordered result slots separate.
#[derive(Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Term {
    Input(&'static str, Vec<u64>),
    Apply(&'static str, Vec<Term>),
}

/// Opaque search hint. Equality never replaces replay of both packets.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct ReductionKey(std::sync::Arc<[Term]>);

impl ReductionKey {
    pub fn operators(&self) -> Vec<&'static str> {
        fn collect(t: &Term, out: &mut Vec<&'static str>) {
            if let Term::Apply(op, xs) = t {
                out.push(op);
                for x in xs {
                    collect(x, out);
                }
            }
        }
        let mut out = Vec::new();
        for t in self.0.iter() {
            collect(t, &mut out);
        }
        out.sort_unstable();
        out.dedup();
        out
    }
}

impl Term {
    fn push(self, op: &str, into: &mut Vec<Self>) {
        match self {
            Self::Apply(tag, xs) if tag == op && op != "sub" => into.extend(xs),
            t => into.push(t),
        }
    }
}

impl Computation {
    fn term(&self, index: usize, budget: &mut usize) -> Option<Term> {
        *budget = budget.checked_sub(1)?;
        let n = self.nodes.get(index)?;
        if matches!(n.tag, "arg" | "read" | "lit") {
            return Some(Term::Input(n.tag, n.args.clone()));
        }
        let ("binary", Some(op), [a, b]) = (n.tag, n.op, n.args.as_slice()) else {
            return None;
        };
        if !matches!(op, "add" | "mul" | "bor" | "band" | "xor" | "sub") {
            return None;
        }
        let mut xs = vec![];
        for &child in [a, b] {
            self.term(child.try_into().ok()?, budget)?.push(op, &mut xs);
        }
        if op != "sub" {
            xs.sort();
        }
        Some(Term::Apply(op, xs))
    }

    pub(super) fn reduction(&self) -> Option<(ReductionKey, String)> {
        if !self
            .nodes
            .iter()
            .any(|n| matches!(n.op, Some("add" | "mul" | "bor" | "band" | "xor")))
        {
            return None;
        }
        // Count visits, not unique DAG nodes. Repeated doubling can
        // otherwise allocate an exponential expression in a tiny body.
        let mut budget = 128;
        let terms = self
            .results
            .iter()
            .map(|&i| self.term(i, &mut budget))
            .collect::<Option<Vec<_>>>()?;
        Some((
            ReductionKey(terms.into()),
            format!("{}:{:?}", self.lean(), self.results),
        ))
    }
}

#[test]
fn bounded_reduction_hints_retain_multiplicity_and_operand_roles() {
    let mut c = Computation {
        nodes: vec![
            Node::new("arg", &[0]),
            Node::new("arg", &[1]),
            Node::operation("binary", "sub", &[0, 1]),
            Node::operation("binary", "add", &[2, 0]),
        ],
        results: vec![3],
    };
    let key = c.reduction().unwrap().0;
    c.nodes[3].args.reverse();
    assert_eq!(c.reduction().unwrap().0, key);
    c.nodes[2].args.reverse();
    assert_ne!(c.reduction().unwrap().0, key);
    c.nodes[2].args.reverse();
    c.nodes.push(Node::operation("binary", "add", &[3, 0]));
    c.results = vec![4];
    assert_ne!(c.reduction().unwrap().0, key);
    c.results = vec![3, 4];
    let ordered = c.reduction().unwrap().0;
    c.results.reverse();
    assert_ne!(c.reduction().unwrap().0, ordered);
    for i in 4..23 {
        c.nodes.push(Node::operation("binary", "add", &[i, i]));
    }
    c.results = vec![23];
    assert!(c.reduction().is_none());
}

// @ref LLP 0049.012.007#revision — input coverage nominates a pair.
// No compiler-side arithmetic makes a wrapping operation exact.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ZeroInputs(Vec<(u64, Option<u64>)>);

#[derive(Clone)]
pub struct ZeroHint {
    pub inputs: ZeroInputs,
    pub totals: usize,
    pub expression: String,
}

impl Computation {
    pub(super) fn zero_hint(&self) -> Option<ZeroHint> {
        let &[result] = self.results.as_slice() else {
            return None;
        };
        let mut inputs = Vec::new();
        let mut remaining = 64;
        let totals = self.zero_inputs(result, &mut inputs, &mut remaining)?;
        if totals > 8 {
            return None;
        }
        inputs.sort_unstable();
        Some(ZeroHint {
            inputs: ZeroInputs(inputs),
            totals,
            expression: format!("{}:{result}", self.lean()),
        })
    }

    // Return the number of byte totals in a sum. Zero denotes a
    // plain word or OR tree. Only add two trees of widened totals.
    fn zero_inputs(
        &self,
        index: usize,
        inputs: &mut Vec<(u64, Option<u64>)>,
        remaining: &mut usize,
    ) -> Option<usize> {
        *remaining = remaining.checked_sub(1)?;
        let n = self.nodes.get(index)?;
        match (n.tag, n.op, n.args.as_slice()) {
            ("arg", None, &[p]) => inputs.push((p, None)),
            ("read", None, &[p, offset]) => inputs.push((p, Some(offset))),
            ("sum8", None, &[a]) => {
                let k = self.zero_inputs(a.try_into().ok()?, inputs, remaining)?;
                return (k == 0).then_some(1);
            }
            ("binary", Some(op @ ("bor" | "add")), &[a, b]) => {
                let x = self.zero_inputs(a.try_into().ok()?, inputs, remaining)?;
                let y = self.zero_inputs(b.try_into().ok()?, inputs, remaining)?;
                return match op {
                    "bor" if x + y == 0 => Some(0),
                    "add" if x > 0 && y > 0 => Some(x + y),
                    _ => None,
                };
            }
            _ => return None,
        }
        Some(0)
    }
}

#[test]
fn zero_candidates_preserve_reads_and_refuse_unbounded_addition() {
    let mut c = Computation {
        nodes: vec![
            Node::new("read", &[0, 0]),
            Node::new("read", &[1, 0]),
            Node::operation("binary", "bor", &[0, 1]),
            Node::new("sum8", &[0]),
            Node::new("sum8", &[1]),
            Node::operation("binary", "add", &[4, 3]),
        ],
        results: vec![2],
    };
    let key = c.zero_hint().unwrap().inputs;
    c.results[0] = 5;
    assert!(c.zero_hint().unwrap().inputs == key);
    c.nodes[5].args[0] = 3;
    assert!(c.zero_hint().unwrap().inputs != key);
    c.nodes[5].args[0] = 1;
    assert!(c.zero_hint().is_none());
    c.nodes[5].args = vec![0, 1];
    assert!(c.zero_hint().is_none());
    // Nine totals only take 26 visits. Exercise the independent bound.
    c.results[0] = 3;
    for n in 2..=9 {
        c.nodes
            .push(Node::operation("binary", "add", &[c.results[0], 3]));
        c.results[0] = c.nodes.len() - 1;
        assert_eq!(c.zero_hint().map(|x| x.totals), (n <= 8).then_some(n));
    }
    // An expanded DAG can also exceed the visit bound without any sum.
    c.results[0] = 0;
    for _ in 0..6 {
        c.nodes
            .push(Node::operation("binary", "bor", &[c.results[0]; 2]));
        c.results[0] = c.nodes.len() - 1;
    }
    assert!(c.zero_hint().is_none());
}
