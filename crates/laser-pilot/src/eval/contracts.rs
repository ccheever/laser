//! @ref LLP 0001.002#12-tests-contracts-and-examples — checks are asserted at runtime; old operands are captured at entry
use super::{EvalResult, Evaluator, Flow};
use crate::{fault::Trap, place::Place, value::*};
use laser_core::Json;
use laser_syntax::ast::*;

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
    pub(super) fn capture_expression(&mut self, expr: &Expr, value: &Value) {
        if self.captures.is_empty() {
            return;
        }
        let snapshot = self.cx.world().snapshot(value, 0);
        for capture in &mut self.captures {
            if capture.len() < 256 {
                let mut entry = Json::object();
                entry.set("text", expression_text(expr));
                entry.set("value", snapshot.clone());
                capture.push(entry);
            }
        }
    }
    pub(super) fn predicate(
        &mut self,
        expr: &Expr,
        code: &'static str,
        message: String,
    ) -> EvalResult {
        self.captures.push(vec![]);
        let value = self.expr(expr);
        let subexpressions = self.captures.pop().unwrap();
        if value?.as_bool()? {
            return Ok(Value::Unit);
        }
        let mut trap =
            Trap::new(code, format!("{message}: {}", expression_text(expr))).at(expr.span);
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
    pub(super) fn contracted_body(&mut self, decl: &FnDecl) -> EvalResult {
        // LANE-STUB: FnDecl clauses replace Tables.contracts until the checker lane lands.
        for clause in &decl.requires {
            self.predicate(clause, "E_CONTRACT", "requires failed".into())?;
        }
        if decl.ensures.is_empty() {
            return match &decl.body {
                FnBody::Block(block) => match self.block(block) {
                    Err(Flow::Return(v)) => Ok(v),
                    other => other,
                },
                FnBody::Todo(span) => Err(Trap::new("E_HOLE_REACHED", "function body is todo")
                    .at(*span)
                    .into()),
                FnBody::None => Err(Trap::unsupported("function has no body").into()),
            };
        }
        self.push_frame();
        let result = (|| {
            for clause in &decl.ensures {
                let mut old = vec![];
                visit(clause, &mut |e| {
                    if let ExprKind::Call { callee, args } = &e.kind {
                        if matches!(&callee.kind,ExprKind::Path(p) if super::program::path_name(p)=="old")
                            && args.len() == 1
                        {
                            old.push((e.id, args[0].clone()));
                        }
                    }
                });
                for (id, expr) in old {
                    let value = self.expr(&expr)?;
                    let value = self.snapshot_old(value, &mut std::collections::BTreeMap::new())?;
                    self.bind(format!("$old{}", id.0), value);
                }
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
            self.bind("result".into(), value.clone());
            for clause in &decl.ensures {
                self.predicate(clause, "E_CONTRACT", "ensures failed".into())?;
            }
            Ok(value)
        })();
        self.pop_frame();
        result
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
                Value::List(out)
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
    pub(super) fn newtype_call(&mut self, name: &str, args: &[Value]) -> Option<EvalResult> {
        let (ty, method) = name.rsplit_once('.')?;
        let (def, pred) = self.program.newtypes.get(ty)?.clone();
        Some((|| {
            let value = crate::builtins::arg(args, 0)?.clone();
            if method == "inner" {
                let Value::Record { fields, .. } = value else {
                    return Err(Trap::type_error("newtype").into());
                };
                return Ok(fields[0].1.clone());
            }
            if !matches!(method, "new" | "try_new") {
                return Err(Trap::unsupported(name).into());
            }
            if let Some(pred) = pred {
                self.push_frame();
                self.bind("self".into(), value.clone());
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
        })())
    }
    // LANE-STUB: wire ExprKind::RecordUpdate and Tables.record_updates here after the syntax lane lands.
    #[allow(dead_code)] // The syntax lane supplies the expression variant at integration.
    pub(crate) fn record_update(
        &mut self,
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
fn visit(e: &Expr, f: &mut impl FnMut(&Expr)) {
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
        ExprKind::Record { fields, .. } => {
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
fn visit_block(b: &Block, f: &mut impl FnMut(&Expr)) {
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
            _ => {}
        }
    }
}
