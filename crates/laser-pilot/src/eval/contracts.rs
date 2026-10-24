//! @ref LLP 0001.002#12-tests-contracts-and-examples — checks are asserted at runtime; old operands are captured at entry
use super::{EvalResult, Evaluator, Flow};
use crate::{fault::Trap, place::Place, value::*};
use laser_core::{Json, NodeId};
use laser_syntax::ast::*;

// @ref LLP 0002.001#delivered-cases — portable evidence is the top-level operands once each
pub(super) struct PredicateCapture {
    subexpressions: Vec<Json>,
    operands: Vec<(NodeId, Option<Json>)>,
    depth: usize,
    operand_depth: usize,
    conjuncts: Vec<(NodeId, usize, usize)>,
    failing_conjunct: Option<usize>,
    false_conjuncts: Vec<usize>,
}

pub(super) fn expression_text(expr: &Expr) -> String {
    let printed = laser_syntax::print_file(&File {
        id: expr.id,
        span: expr.span,
        file: expr.span.file,
        profile: None,
        items: vec![Item {
            id: expr.id,
            span: expr.span,
            docs: vec![],
            attrs: vec![],
            is_pub: false,
            kind: ItemKind::Test(TestDecl {
                is_property: false,
                name_span: expr.span,
                name: "".into(),
                body: Block {
                    id: expr.id,
                    span: expr.span,
                    stmts: vec![Stmt {
                        id: expr.id,
                        span: expr.span,
                        kind: StmtKind::Expr(expr.clone()),
                    }],
                },
            }),
        }],
    });
    printed
        .strip_prefix("test \"\" {\n")
        .unwrap_or(&printed)
        .trim_end()
        .trim_end_matches('}')
        .trim()
        .chars()
        .take(2048)
        .collect()
}
impl Evaluator<'_> {
    // Whether some enclosing assertion still records subexpressions; each
    // keeps at most 256, and a full one must not cost a snapshot per argument.
    pub(super) fn capturing(&self) -> bool {
        self.captures
            .iter()
            .any(|capture| capture.subexpressions.len() < 256)
    }
    pub(super) fn capture_expression(&mut self, expr: &Expr, value: Option<&Value>) {
        let wanted = self.capturing()
            || self.captures.iter().any(|c| {
                c.depth == c.operand_depth && c.operands.iter().any(|(id, _)| *id == expr.id)
            });
        let snapshot = value
            .filter(|_| wanted)
            .map(|v| self.cx.world().snapshot_with_completeness(v, 0));
        let exact = value
            .filter(|_| {
                self.captures.iter().any(|c| {
                    c.depth == c.operand_depth && c.operands.iter().any(|(id, _)| *id == expr.id)
                })
            })
            .map(|v| self.cx.world().operand_snapshot(v));
        for capture in &mut self.captures {
            if value.is_some_and(|v| matches!(v, Value::Bool(false))) {
                for (id, depth, index) in &capture.conjuncts {
                    if *id == expr.id && *depth == capture.depth {
                        capture.failing_conjunct = Some(*index);
                        capture.false_conjuncts.push(*index);
                    }
                }
            }
            if let Some((snapshot, _)) = &snapshot {
                // Depth distinguishes recursive occurrences of the same AST node.
                // Operand evidence has its own slots, independent of the trace cap.
                if capture.depth == capture.operand_depth {
                    for (id, value) in &mut capture.operands {
                        if *id == expr.id {
                            *value = exact
                                .as_ref()
                                .and_then(|(v, complete)| complete.then(|| v.clone()));
                        }
                    }
                }
                if capture.subexpressions.len() < 256 {
                    let mut entry = Json::object();
                    entry.set("text", expression_text(expr));
                    entry.set("value", snapshot.clone());
                    capture.subexpressions.push(entry);
                }
            }
            capture.depth -= 1;
        }
    }
    pub(super) fn begin_capture_expression(&mut self) {
        for capture in &mut self.captures {
            capture.depth += 1;
        }
    }
    pub(super) fn predicate(
        &mut self,
        expr: &Expr,
        code: &'static str,
        message: String,
    ) -> EvalResult {
        self.checked_observation(expr, code, message, |v| v.as_bool())
            .map(|_| Value::Unit)
    }
    pub(super) fn checked_observation(
        &mut self,
        expr: &Expr,
        code: &'static str,
        message: String,
        accepts: impl FnOnce(&Value) -> crate::fault::RuntimeResult<bool>,
    ) -> EvalResult {
        let (ids, operand_depth) = match &expr.kind {
            ExprKind::Binary { op, lhs, rhs } if !matches!(op, BinOp::And | BinOp::Or) => {
                (vec![lhs.id, rhs.id], 2)
            }
            _ => (vec![expr.id], 1),
        };
        self.captures.push(PredicateCapture {
            subexpressions: vec![],
            operands: ids.into_iter().map(|id| (id, None)).collect(),
            depth: 0,
            operand_depth,
            conjuncts: conjuncts(expr),
            failing_conjunct: None,
            false_conjuncts: Vec::new(),
        });
        let value = self.expr(expr);
        let capture = self.captures.pop().unwrap();
        let value = value?;
        if accepts(&value)? {
            return Ok(value);
        }
        let subexpressions = capture.subexpressions;
        let mut trap =
            Trap::new(code, format!("{message}: {}", expression_text(expr))).at(expr.span);
        trap.failing_conjunct = capture.failing_conjunct;
        trap.false_conjuncts = capture.false_conjuncts;
        trap.assertion_values = capture
            .operands
            .into_iter()
            .map(|(_, value)| value)
            .collect();
        let values = subexpressions
            .iter()
            .map(|e| {
                format!(
                    "{} = {}",
                    e.get("text").and_then(Json::as_str).unwrap_or(""),
                    e.get("value").unwrap().to_string_compact()
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        trap.message
            .push_str(&format!("; subexpressions: {values}"));
        trap.subexpressions = subexpressions;
        Err(trap.into())
    }
    pub(super) fn contracted_body(&mut self, def: laser_sema::DefId, decl: &FnDecl) -> EvalResult {
        for clause in &decl.requires {
            self.predicate(clause, "E_CONTRACT", "requires failed".into())?;
        }
        if let Some(measure) = &decl.decreases {
            let previous = self
                .measures
                .iter()
                .rev()
                .find(|(d, _)| *d == def)
                .map(|(_, n)| *n);
            let value = self.measure(measure, previous)?;
            self.measures.push((def, value));
            let result = self.contracted_body_inner(def, decl);
            self.measures.pop();
            result
        } else {
            self.contracted_body_inner(def, decl)
        }
    }
    fn contracted_body_inner(&mut self, def: laser_sema::DefId, decl: &FnDecl) -> EvalResult {
        let contract = self
            .program
            .tables
            .contracts
            .get(&def)
            .cloned()
            .unwrap_or_default();
        self.push_frame();
        let result = (|| {
            for node in &contract.olds {
                let call = self.contract_expr(*node)?;
                let ExprKind::Call { args, .. } = &call.kind else {
                    return Err(Trap::unsupported("checked old call missing").into());
                };
                let [expr] = args.as_slice() else {
                    return Err(Trap::type_error("old snapshot operand").into());
                };
                let value = self.expr(expr)?;
                let value = self.snapshot_old(value, &mut std::collections::BTreeMap::new())?;
                self.bind(format!("$old{}", node.0), value);
            }
            let result = match &decl.body {
                FnBody::Block(block) => self.block(block),
                FnBody::Todo(span) => Err(Trap::new("E_HOLE_REACHED", "function body is todo")
                    .at(*span)
                    .into()),
                FnBody::None => Err(Trap::unsupported("function has no body").into()),
            };
            let value = match result {
                Ok(v) | Err(Flow::Return(v)) => v,
                Err(e) => return Err(e),
            };
            if !contract.ensures.is_empty() {
                self.bind_synthetic(def, "result", value.clone())?;
            }
            for node in &contract.ensures {
                let clause = self.contract_expr(*node)?;
                self.predicate(&clause, "E_CONTRACT", "ensures failed".into())?;
            }
            Ok(value)
        })();
        self.pop_frame();
        result
    }
    fn contract_expr(&self, node: laser_core::NodeId) -> Result<Expr, Flow> {
        self.program
            .contract_exprs
            .get(&node)
            .cloned()
            .ok_or_else(|| Trap::unsupported("checked contract expression missing").into())
    }
    fn bind_synthetic(
        &mut self,
        parent: laser_sema::DefId,
        name: &str,
        value: Value,
    ) -> Result<(), Flow> {
        let def = self
            .program
            .synthetic_param(parent, name)
            .ok_or_else(|| Trap::unsupported(format!("checked {name} parameter missing")))?;
        self.bind(self.program.binding_name(def).unwrap(), value);
        Ok(())
    }
    fn snapshot_old(
        &mut self,
        value: Value,
        seen: &mut std::collections::BTreeMap<HeapRef, Value>,
    ) -> EvalResult {
        let hashed_map = matches!(value, Value::HashMap(_));
        let hashed_set = matches!(value, Value::HashSet(_));
        Ok(match value {
            Value::Object(r) => {
                if let Some(v) = seen.get(&r) {
                    return Ok(v.clone());
                }
                let Value::Record { def, fields } = self.cx.world().read(&Place::root(r))? else {
                    return Err(Trap::type_error("object record").into());
                };
                let copy = self.cx.world_mut().heap.object(def, vec![]);
                seen.insert(r, copy.clone());
                let mut out = vec![];
                for (name, v) in fields {
                    out.push((name, self.snapshot_old(v, seen)?));
                }
                self.cx.world_mut().heap.write(
                    &Place::root(copy.reference().unwrap()),
                    Value::Record { def, fields: out },
                )?;
                copy
            }
            Value::Record { def, fields } => {
                let mut out = vec![];
                for (n, v) in fields {
                    out.push((n, self.snapshot_old(v, seen)?));
                }
                Value::Record { def, fields: out }
            }
            Value::List(xs) => {
                let mut out = vec![];
                for v in xs {
                    out.push(self.snapshot_old(v, seen)?);
                }
                Value::List((out).into())
            }
            Value::Map(xs) | Value::HashMap(xs) => {
                let hashed = hashed_map;
                let mut out = vec![];
                for (k, v) in xs {
                    out.push((self.snapshot_old(k, seen)?, self.snapshot_old(v, seen)?));
                }
                if hashed {
                    Value::HashMap(out)
                } else {
                    Value::Map(out)
                }
            }
            Value::Set(xs) | Value::HashSet(xs) => {
                let hashed = hashed_set;
                let mut out = vec![];
                for v in xs {
                    out.push(self.snapshot_old(v, seen)?);
                }
                if hashed {
                    Value::HashSet(out)
                } else {
                    Value::Set(out)
                }
            }
            Value::Tuple(xs) => {
                let mut out = vec![];
                for v in xs {
                    out.push(self.snapshot_old(v, seen)?);
                }
                Value::Tuple(out)
            }
            Value::Enum {
                def,
                variant,
                payload,
            } => {
                let mut out = vec![];
                for v in payload {
                    out.push(self.snapshot_old(v, seen)?);
                }
                Value::Enum {
                    def,
                    variant,
                    payload: out,
                }
            }
            other => other,
        })
    }
    pub(super) fn newtype_call(
        &mut self,
        def: laser_sema::DefId,
        method: &str,
        args: &[Value],
    ) -> EvalResult {
        let ty = self.program.def_name(def).unwrap_or("newtype").to_owned();
        let pred = self
            .program
            .newtypes
            .get(&ty)
            .and_then(|(_, pred)| pred.clone());
        (|| {
            let value = crate::builtins::arg(args, 0)?.clone();
            if method == "inner" {
                let Value::Record { fields, .. } = value else {
                    return Err(Trap::type_error("newtype").into());
                };
                return Ok(fields[0].1.clone());
            }
            if !matches!(method, "new" | "try_new") {
                return Err(Trap::unsupported(format!("{ty}.{method}")).into());
            }
            if self.program.tables.refinements.contains_key(&def) {
                let pred =
                    pred.ok_or_else(|| Trap::unsupported("checked refinement predicate missing"))?;
                self.push_frame();
                self.bind_synthetic(def, "self", value.clone())?;
                let result =
                    self.predicate(&pred, "E_REFINEMENT", format!("refinement failed for {ty}"));
                self.pop_frame();
                match result {
                    Err(Flow::Trap(t)) if t.code == "E_REFINEMENT" && method == "try_new" => {
                        return Ok(Value::none());
                    }
                    Err(e) => return Err(e),
                    _ => {}
                }
            }
            let result = Value::Record {
                def,
                fields: vec![("inner".into(), value)],
            };
            Ok(if method == "try_new" {
                Value::some(result)
            } else {
                result
            })
        })()
    }
    // @ref LLP 0007#second-iteration--folding-in-the-2026-10-21-amendments — P16 clones omitted fields and preserves nominal form
    pub(crate) fn record_update(
        &mut self,
        expected: laser_sema::DefId,
        base: Value,
        updates: Vec<(String, Value)>,
    ) -> EvalResult {
        let (record, form) = match base {
            Value::Object(r) => (self.cx.world().read(&Place::root(r))?, Form::Object),
            Value::Frozen(r) => (self.cx.world().read(&Place::root(r))?, Form::Frozen),
            v => (v, Form::Value),
        };
        let Value::Record { def, mut fields } = record else {
            return Err(Trap::type_error("record update base").into());
        };
        if def != expected {
            return Err(Trap::type_error("checked record update type").into());
        }
        for (name, value) in updates {
            let field = fields
                .iter_mut()
                .find(|(n, _)| *n == name)
                .ok_or_else(|| Trap::type_error("existing record field"))?;
            field.1 = value;
        }
        Ok(match form {
            Form::Object => self.cx.world_mut().heap.object(def, fields),
            Form::Frozen => self
                .cx
                .world_mut()
                .heap
                .frozen(Value::Record { def, fields }),
            _ => Value::Record { def, fields },
        })
    }
}
pub(super) fn visit(e: &Expr, f: &mut impl FnMut(&Expr)) {
    f(e);
    match &e.kind {
        ExprKind::Call { callee, args } => {
            visit(callee, f);
            for e in args {
                visit(e, f);
            }
        }
        ExprKind::MethodCall { receiver, args, .. } => {
            visit(receiver, f);
            for e in args {
                visit(e, f);
            }
        }
        ExprKind::Binary { lhs, rhs, .. }
        | ExprKind::Index {
            base: lhs,
            index: rhs,
        }
        | ExprKind::Range {
            lo: lhs, hi: rhs, ..
        } => {
            visit(lhs, f);
            visit(rhs, f);
        }
        ExprKind::Field { base, .. }
        | ExprKind::Unary { expr: base, .. }
        | ExprKind::Cast { expr: base, .. }
        | ExprKind::Try(base)
        | ExprKind::Await(base) => visit(base, f),
        ExprKind::Tuple(xs) | ExprKind::List(xs) => {
            for e in xs {
                visit(e, f);
            }
        }
        ExprKind::Record { fields, .. } | ExprKind::RecordUpdate { fields, .. } => {
            if let ExprKind::RecordUpdate { base, .. } = &e.kind {
                visit(base, f);
            }
            for field in fields {
                if let Some(e) = &field.value {
                    visit(e, f);
                }
            }
        }
        ExprKind::If { cond, then, else_ } => {
            visit(cond, f);
            visit_block(then, f);
            if let Some(e) = else_ {
                visit(e, f);
            }
        }
        ExprKind::Block(b)
        | ExprKind::Unsafe(b)
        | ExprKind::Async(b)
        | ExprKind::Loop { body: b, .. } => visit_block(b, f),
        ExprKind::Match { scrutinee, arms } => {
            visit(scrutinee, f);
            for arm in arms {
                if let Some(e) = &arm.guard {
                    visit(e, f);
                }
                visit(&arm.body, f);
            }
        }
        ExprKind::While {
            cond, spec, body, ..
        } => {
            visit_spec(spec, f);
            visit(cond, f);
            visit_block(body, f);
        }
        ExprKind::For {
            iter, spec, body, ..
        } => {
            visit_spec(spec, f);
            visit(iter, f);
            visit_block(body, f);
        }
        ExprKind::Closure { body, .. } => visit(body, f),
        ExprKind::Return(Some(e)) | ExprKind::Break { value: Some(e), .. } => visit(e, f),
        ExprKind::Template(parts) => {
            for p in parts {
                if let TemplatePart::Expr(e) = p {
                    visit(e, f);
                }
            }
        }
        _ => {}
    }
}
pub(super) fn visit_block(b: &Block, f: &mut impl FnMut(&Expr)) {
    for s in &b.stmts {
        match &s.kind {
            StmtKind::Expr(e) | StmtKind::Let { init: e, .. } | StmtKind::Using { init: e, .. } => {
                visit(e, f)
            }
            StmtKind::Assert { cond, message } => {
                visit(cond, f);
                if let Some(e) = message {
                    visit(e, f);
                }
            }
            StmtKind::Assign { target, value, .. } => {
                visit(target, f);
                visit(value, f);
            }
            StmtKind::Region { body, .. } => visit_block(body, f),
            StmtKind::Provide { bindings, body } => {
                for binding in bindings {
                    visit(&binding.value, f);
                }
                visit_block(body, f);
            }
        }
    }
}

pub(super) fn visit_spec(spec: &LoopSpec, f: &mut impl FnMut(&Expr)) {
    for e in &spec.invariants {
        visit(e, f);
    }
    if let Some(e) = &spec.decreases {
        visit(e, f);
    }
}

// Stable zero-based left-to-right leaf index, including skipped leaves.
fn conjuncts(expr: &Expr) -> Vec<(NodeId, usize, usize)> {
    fn walk(e: &Expr, depth: usize, out: &mut Vec<(NodeId, usize, usize)>) {
        if let ExprKind::Binary {
            op: BinOp::And | BinOp::Or,
            lhs,
            rhs,
        } = &e.kind
        {
            walk(lhs, depth + 1, out);
            walk(rhs, depth + 1, out);
        } else {
            out.push((e.id, depth, out.len()));
        }
    }
    let mut out = Vec::new();
    if matches!(
        expr.kind,
        ExprKind::Binary {
            op: BinOp::And | BinOp::Or,
            ..
        }
    ) {
        walk(expr, 1, &mut out);
    }
    out
}
