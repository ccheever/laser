// @ref LLP 0002.003#34-producers — canonical, source-shaped constructor terms
#[path = "control.rs"]
mod control;
#[path = "expr.rs"]
pub(super) mod expr;
#[path = "numeric.rs"]
mod numeric;

use super::{Checked, Provenance, Snapshot, check, def, identity};
use laser_core::{Diagnostic, SourceMap, Span};
use laser_sema::{DefId, Tables, Ty, types::IntKind};
use laser_syntax::ast::*;
use std::collections::{BTreeMap, HashMap};

type R<T> = Result<T, Diagnostic>;
#[derive(Clone)]
struct Scalar {
    term: String,
    ty: Ty,
}
type Bundle = Vec<Scalar>;

struct Printer<'a, 'b> {
    checked: &'b Checked<'a>,
    sources: &'b SourceMap,
    locals: Vec<String>,
    bindings: HashMap<DefId, Bundle>,
    buffers: HashMap<DefId, String>,
    next: usize,
    frames: Vec<String>,
    prefix: String,
    increments: Vec<Option<String>>,
    exit_checks: Vec<Vec<String>>,
    chunks: Vec<String>,
    current: DefId,
}

pub(super) fn string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
fn list(xs: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", xs.into_iter().collect::<Vec<_>>().join(", "))
}
// @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — Pilot eval/expr.rs:319–329, source-width complement
fn not(v: &Scalar) -> Scalar {
    let raw = Scalar {
        term: format!("(.unary .not {} {})", signed(&v.ty), v.term),
        ty: v.ty.clone(),
    };
    match v.ty {
        Ty::Bool => Scalar {
            term: format!("(.boolNot {})", v.term),
            ty: Ty::Bool,
        },
        Ty::Int(IntKind::Size) => binary(
            "and",
            &raw,
            &literal((1i128 << 53) - 1, &v.ty),
            v.ty.clone(),
        ),
        Ty::Int(IntKind::I53) => {
            // Mask the 54-bit signed representation, then sign-extend. The
            // range guard still rejects -2^53, exactly as Pilot does.
            let masked = binary(
                "and",
                &raw,
                &literal((1i128 << 54) - 1, &v.ty),
                v.ty.clone(),
            );
            let shifted = binary("shl", &masked, &literal(10, &v.ty), v.ty.clone());
            binary("shr", &shifted, &literal(10, &v.ty), v.ty.clone())
        }
        _ => raw,
    }
}
fn signed(ty: &Ty) -> &'static str {
    if matches!(ty, Ty::Int(k) if k.is_signed()) {
        ".signed"
    } else {
        ".unsigned"
    }
}
fn width(k: IntKind) -> &'static str {
    match k {
        IntKind::I8 | IntKind::U8 => ".w8",
        IntKind::I16 | IntKind::U16 => ".w16",
        IntKind::I32 | IntKind::U32 => ".w32",
        _ => ".w64",
    }
}
fn ty(t: &Ty) -> String {
    match t {
        Ty::Bool => ".bool".into(),
        Ty::Int(k) => format!(
            "(.int {} {} .{})",
            width(*k),
            signed(t),
            match k {
                IntKind::Size => "size",
                IntKind::I53 => "i53",
                _ => "machine",
            }
        ),
        _ => unreachable!("checker admits only scalar leaves"),
    }
}
fn literal(n: i128, t: &Ty) -> Scalar {
    let Ty::Int(k) = t else { unreachable!() };
    let bits = match width(*k) {
        ".w8" => 8,
        ".w16" => 16,
        ".w32" => 32,
        _ => 64,
    };
    Scalar {
        term: format!(
            "(.lit (.bits {} {}))",
            width(*k),
            n.rem_euclid(1i128 << bits)
        ),
        ty: t.clone(),
    }
}
fn boolean(b: bool) -> Scalar {
    Scalar {
        term: format!("(.lit (.bool {b}))"),
        ty: Ty::Bool,
    }
}
fn binary(op: &str, a: &Scalar, b: &Scalar, result: Ty) -> Scalar {
    Scalar {
        term: format!("(.binary .{op} {} {} {})", signed(&a.ty), a.term, b.term),
        ty: result,
    }
}
fn fields(t: &Tables, value: &Ty) -> Vec<(String, Ty)> {
    match value {
        Ty::Unit | Ty::Never => vec![],
        Ty::Bool | Ty::Int(_) => vec![(String::new(), value.clone())],
        Ty::Tuple(ts) => ts
            .iter()
            .enumerate()
            .flat_map(|(i, v)| {
                fields(t, v)
                    .into_iter()
                    .map(move |(s, v)| (format!(".{i}{s}"), v))
            })
            .collect(),
        Ty::Adt { def, args } if t.def(*def).name == "Option" && t.def(*def).span.is_none() => {
            vec![
                (".tag".into(), Ty::Bool),
                (".payload".into(), args[0].clone()),
            ]
        }
        Ty::Adt { def, .. } => t.fields[def]
            .iter()
            .map(|(n, t)| (format!(".{n}"), t.clone()))
            .collect(),
        _ => unreachable!("checked bundle"),
    }
}

impl<'a, 'b> Printer<'a, 'b> {
    fn t(&self) -> &Tables {
        self.checked.tables
    }
    fn error(&self, span: Span, message: impl Into<String>) -> Diagnostic {
        let chain = self.checked.chains[&self.current]
            .iter()
            .map(|d| self.t().def(*d).name.as_str())
            .collect::<Vec<_>>()
            .join(" -> ");
        Diagnostic::error(
            "E_FRAGMENT_CONSTRUCT",
            span,
            format!(
                "{}; caller chain: {chain}. Rewrite: use the published fragment constructors",
                message.into(),
            ),
        )
    }
    fn primitive_error(&self, span: Span, message: impl Into<String>) -> Diagnostic {
        let mut d = self.error(span, message);
        d.code = "E_FRAGMENT_PRIMITIVE";
        d
    }
    fn site(&self, span: Span) -> String {
        let p = self.sources.pos(span.file, span.start);
        let file = std::path::Path::new(self.sources.path(span.file))
            .file_name()
            .unwrap()
            .to_string_lossy();
        format!(
            "⟨{}, {}, {}, {}⟩",
            string(&file),
            p.line,
            p.col,
            list(self.frames.iter().map(|f| string(f)))
        )
    }
    fn add_local(&mut self, name: String, t: Ty, root: &str) -> Scalar {
        self.locals
            .push(format!("⟨{}, {}, {}⟩", string(&name), ty(&t), string(root)));
        Scalar {
            term: format!("(.local {})", string(&name)),
            ty: t,
        }
    }
    fn temp(&mut self, t: Ty, reason: &str) -> Scalar {
        let name = format!("${reason}{}", self.next);
        self.next += 1;
        self.add_local(name.clone(), t, &name)
    }
    fn bundle_temp(&mut self, t: &Ty, reason: &str) -> Bundle {
        fields(self.t(), t)
            .into_iter()
            .map(|(_, t)| self.temp(t, reason))
            .collect()
    }
    fn name(v: &Scalar) -> &str {
        v.term
            .strip_prefix("(.local \"")
            .unwrap()
            .strip_suffix("\")")
            .unwrap()
    }
    fn assign(dst: &Scalar, value: &Scalar) -> String {
        format!("(.assign {} {})", string(Self::name(dst)), value.term)
    }
    fn copy(dst: &Bundle, src: &Bundle, out: &mut Vec<String>) {
        for (d, v) in dst.iter().zip(src) {
            out.push(Self::assign(d, v));
        }
    }
    fn save(&mut self, values: Bundle, reason: &str, out: &mut Vec<String>) -> Bundle {
        values
            .into_iter()
            .map(|v| {
                let dst = self.temp(v.ty.clone(), reason);
                out.push(Self::assign(&dst, &v));
                dst
            })
            .collect()
    }
    fn scalar(&mut self, e: &Expr, out: &mut Vec<String>) -> R<Scalar> {
        let values = self.value(e, out)?;
        if values.len() != 1 {
            return Err(self.error(e.span, "expected scalar"));
        }
        Ok(values[0].clone())
    }
    fn saved_scalar(&mut self, e: &Expr, reason: &str, out: &mut Vec<String>) -> R<Scalar> {
        let v = self.scalar(e, out)?;
        Ok(self.save(vec![v], reason, out).remove(0))
    }
    fn bind(&mut self, d: DefId, t: &Ty) -> Bundle {
        let info = self.t().def(d);
        let root = format!(
            "{}{}@{}",
            self.prefix,
            info.name,
            info.span.map_or(0, |s| s.start)
        );
        let values = fields(self.t(), t)
            .into_iter()
            .map(|(suffix, t)| self.add_local(format!("{root}{suffix}"), t, &root))
            .collect::<Vec<_>>();
        self.bindings.insert(d, values.clone());
        values
    }
    fn buffer_name(&self, e: &Expr) -> R<String> {
        def(self.t(), e.id)
            .or_else(|| {
                if let ExprKind::Path(p) = &e.kind {
                    def(self.t(), p.id)
                } else {
                    None
                }
            })
            .and_then(|d| self.buffers.get(&d).cloned())
            .ok_or_else(|| self.error(e.span, "buffer must be a parameter root"))
    }
    fn expr_ty(&self, e: &Expr) -> Ty {
        self.t().ty(e.id).cloned().unwrap_or(Ty::Unit)
    }
    fn guard(&self, condition: &Scalar, span: Span, code: &str) -> String {
        format!(
            "(.guard {} {} {})",
            condition.term,
            self.site(span),
            string(code)
        )
    }
    fn check(&self, span: Span) -> String {
        format!("(.guard {} \"E_INDEX_OUT_OF_RANGE\")", self.site(span))
    }
    // @ref LLP 0002.003#34-producers — split constructor subterms at module boundaries; preserve Lean layout
    fn statement(&mut self, term: String) -> String {
        if term.lines().count() <= 400 {
            return term;
        }
        let name = format!("stmt_{}_{}", self.current.0, self.chunks.len());
        self.chunks.push(format!("def {name} : Stmt := {term}\n"));
        name
    }
    fn sequence(&mut self, xs: &[String]) -> String {
        match xs.len() {
            0 => ".skip".into(),
            1 => self.statement(xs[0].clone()),
            n => {
                let mid = n / 2;
                let a = self.sequence(&xs[..mid]);
                let b = self.sequence(&xs[mid..]);
                self.statement(format!("(.seq {a}\n {b})"))
            }
        }
    }
    fn function(&mut self, d: DefId) -> R<String> {
        let (item, f) = self.checked.functions[&d];
        let sig = &self.t().fn_sigs[&d].clone();
        let mut params = vec![];
        for (p, mode, t) in &sig.params {
            if let Some(elem) = check::buffer(self.t(), t) {
                let name = self.t().def(*p).name.clone();
                let layout = layout_name(self.t(), elem);
                self.buffers.insert(*p, name.clone());
                params.push(format!(
                    "(.buffer ⟨{}, {}, {}⟩)",
                    string(&name),
                    string(&layout),
                    *mode == ParamMode::Inout
                ));
            } else {
                let values = self.bind(*p, t);
                if *mode == ParamMode::Inout && !values.is_empty() {
                    params.push(format!(
                        "(.inout {})",
                        list(values.iter().map(|v| string(Self::name(v))))
                    ));
                } else {
                    for v in values {
                        params.push(format!("(.value {})", string(Self::name(&v))));
                    }
                }
            }
        }
        let FnBody::Block(b) = &f.body else {
            return Err(self.error(item.span, "source body missing"));
        };
        let mut body = vec![];
        if f.name.name == "threshold_digit" {
            self.threshold(b, &mut body)?;
        } else {
            let result = self.block(b, &mut body)?;
            if result.len() == fields(self.t(), &sig.ret).len() {
                body.push(format!(
                    "(.ret {})",
                    list(result.into_iter().map(|v| v.term))
                ));
            }
        }
        let decl = identity(item).map(str::to_owned).unwrap_or_else(|| {
            laser_core::revision_of(&[self.sources.get(item.span.file).slice(item.span).as_bytes()])
        });
        Ok(format!(
            "def fn_{} : Function := {{\n name := {}\n declarationId := {}\n locals := {}\n params := {}\n results := {}\n body := {}\n}}\n",
            d.0,
            string(&f.name.name),
            string(&decl),
            list(self.locals.iter().cloned()),
            list(params),
            list(fields(self.t(), &sig.ret).iter().map(|(_, t)| ty(t))),
            self.sequence(&body)
        ))
    }
    fn threshold(&mut self, b: &Block, out: &mut Vec<String>) -> R<()> {
        threshold_bytes(b).map_err(|m| self.error(b.span, m))?;
        let (_, _, sig) = self
            .checked
            .functions
            .iter()
            .find_map(|(d, (_, f))| {
                (f.name.name == "threshold_digit").then(|| (*d, f, self.t().fn_sigs[d].clone()))
            })
            .unwrap();
        if sig.params.len() != 1
            || sig.params[0].2 != Ty::Int(IntKind::Size)
            || sig.ret != Ty::Int(IntKind::U8)
        {
            return Err(self.error(
                b.span,
                "threshold_digit requires the reviewed (size) -> u8 signature",
            ));
        }
        let StmtKind::Expr(Expr {
            kind: ExprKind::Match { scrutinee, .. },
            ..
        }) = &b.stmts[0].kind
        else {
            unreachable!()
        };
        if def(self.t(), scrutinee.id) != Some(sig.params[0].0) {
            return Err(self.error(b.span, "threshold_digit must match its index parameter"));
        }
        let i = self.bindings[&sig.params[0].0][0].clone();
        let digit = self.temp(Ty::Int(IntKind::U8), "thresholdNumericDigit");
        out.push(Self::assign(&digit, &literal(0, &digit.ty)));
        out.push(format!(
            "(.ite .skip {} (.load {} \"$threshold\" {} \"value\" {}) .skip)",
            binary("lt", &i, &literal(309, &i.ty), Ty::Bool).term,
            string(Self::name(&digit)),
            i.term,
            self.check(b.span)
        ));
        out.push(format!(
            "(.fact ⟨\"threshold pool digit in 0..9\", (.inRange .unsigned {} 0 9), .source, {}⟩)",
            digit.term,
            self.site(b.span)
        ));
        out.push(format!(
            "(.ret [{}])",
            binary("add", &digit, &literal(48, &digit.ty), digit.ty.clone()).term
        ));
        Ok(())
    }
}

fn layout_name(t: &Tables, v: &Ty) -> String {
    match v {
        Ty::Int(k) => k.name().into(),
        Ty::Bool => "bool".into(),
        Ty::Adt { def, .. } => t.def(*def).name.clone(),
        Ty::Tuple(ts) => format!(
            "tuple_{}",
            ts.iter()
                .map(|t| match t {
                    Ty::Bool => "bool",
                    Ty::Int(k) => k.name(),
                    _ => "unit",
                })
                .collect::<Vec<_>>()
                .join("_")
        ),
        _ => "tuple".into(),
    }
}
fn bytes(t: &Ty) -> usize {
    match t {
        Ty::Bool => 1,
        Ty::Int(k) => match width(*k) {
            ".w8" => 1,
            ".w16" => 2,
            ".w32" => 4,
            _ => 8,
        },
        _ => unreachable!(),
    }
}
fn layout(t: &Tables, value: &Ty) -> String {
    let mut offset: usize = 0;
    let mut alignment = 1;
    let mut fs = vec![];
    for (name, t) in fields(t, value) {
        let n = bytes(&t);
        alignment = alignment.max(n);
        offset = offset.next_multiple_of(n);
        fs.push(format!(
            "⟨{}, {}, {}⟩",
            string(if name.is_empty() { "value" } else { &name[1..] }),
            offset,
            ty(&t)
        ));
        offset += n;
    }
    format!(
        "⟨{}, {}, {}, {}⟩",
        string(&layout_name(t, value)),
        offset.next_multiple_of(alignment),
        alignment,
        list(fs)
    )
}

fn threshold_bytes(b: &Block) -> Result<Vec<u8>, &'static str> {
    let [
        Stmt {
            kind:
                StmtKind::Expr(Expr {
                    kind: ExprKind::Match { scrutinee, arms },
                    ..
                }),
            ..
        },
    ] = b.stmts.as_slice()
    else {
        return Err("threshold_digit must be the reviewed literal match");
    };
    if !matches!(scrutinee.kind, ExprKind::Path(_)) || arms.len() != 310 {
        return Err("threshold_digit requires 309 ordered digits and default ASCII 48");
    }
    let mut bytes = vec![];
    for (i, a) in arms.iter().enumerate() {
        if a.guard.is_some() {
            return Err("threshold_digit cannot have guarded arms");
        }
        if i == 309 {
            if !matches!(a.pat.kind, PatternKind::Wild)
                || !matches!(a.body.kind, ExprKind::Lit(Lit::Int(48)))
            {
                return Err("threshold_digit default must be ASCII 48");
            }
        } else {
            if !matches!(a.pat.kind, PatternKind::Lit(Lit::Int(n)) if n == i as u128) {
                return Err("threshold_digit indices must be exactly 0..308");
            }
            let ExprKind::Lit(Lit::Int(n @ 48..=57)) = a.body.kind else {
                return Err("threshold_digit value must be an ASCII digit literal");
            };
            bytes.push(n as u8 - 48);
        }
    }
    Ok(bytes)
}

pub(super) fn print(
    checked: &Checked<'_>,
    sources: &SourceMap,
    provenance: Provenance<'_>,
) -> Result<Snapshot, Vec<Diagnostic>> {
    let mut modules = BTreeMap::new();
    let mut functions = vec![];
    let mut imports = vec![];
    let mut diagnostics = vec![];
    let mut layouts = BTreeMap::new();
    layouts.insert("u8".into(), layout(checked.tables, &Ty::Int(IntKind::U8)));
    let mut pool = None;
    for (index, d) in checked.closure.iter().enumerate() {
        let (_, f) = checked.functions[d];
        let mut printer = Printer {
            checked,
            sources,
            locals: vec![],
            bindings: HashMap::new(),
            buffers: HashMap::new(),
            next: 0,
            frames: vec![],
            prefix: String::new(),
            increments: vec![],
            exit_checks: vec![],
            chunks: vec![],
            current: *d,
        };
        for (_, _, ty) in &checked.tables.fn_sigs[d].params {
            if let Some(elem) = check::buffer(checked.tables, ty) {
                layouts.insert(
                    layout_name(checked.tables, elem),
                    layout(checked.tables, elem),
                );
            }
        }
        if f.name.name == "threshold_digit" {
            if let FnBody::Block(b) = &f.body {
                match threshold_bytes(b) {
                    Ok(b) => pool = Some(b),
                    Err(m) => diagnostics.push(printer.error(b.span, m)),
                }
            }
        }
        match printer.function(*d) {
            Ok(body) => {
                let header = "-- Generated by laser fragment; review constructor terms before freezing.\n-- @ref LLP 0002.003#34-producers — explicit trusted extraction\nset_option maxRecDepth 16384\nset_option maxHeartbeats 0\nopen Validator.Showcase.FragmentV1\nnamespace LaserFragment\n";
                let mut dependency = "Validator.Showcase.FragmentV1".to_owned();
                for (part, chunk) in printer.chunks.iter().enumerate() {
                    let module = format!("F{index:04}P{part:04}");
                    let text = format!("import {dependency}\n\n{header}{chunk}end LaserFragment\n");
                    if text.lines().count() > 1500 {
                        diagnostics.push(
                            printer
                                .error(f.name.span, "constructor subterm exceeds module line cap"),
                        );
                    }
                    modules.insert(format!("{module}.lean"), text);
                    dependency = module;
                }
                let text = format!("import {dependency}\n\n{header}{body}\nend LaserFragment\n");
                if text.lines().count() > 1500 {
                    diagnostics.push(
                        printer.error(f.name.span, "function constructor exceeds module line cap"),
                    );
                }
                let module = if printer.chunks.is_empty() {
                    format!("F{index:04}")
                } else {
                    format!("F{index:04}Z")
                };
                modules.insert(format!("{module}.lean"), text);
                imports.push(format!("import {module}"));
                functions.push(format!("fn_{}", d.0));
            }
            Err(d) => diagnostics.push(d),
        }
    }
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    let constants = pool
        .map(|b| {
            format!(
                "[⟨\"$threshold\", [{}], 1⟩]",
                b.iter().map(u8::to_string).collect::<Vec<_>>().join(", ")
            )
        })
        .unwrap_or_else(|| "[]".into());
    let scalar_binding = |name: &str| {
        let sig = &checked.tables.fn_sigs[&checked.entry];
        sig.params
            .iter()
            .find_map(|(d, _, _)| {
                let info = checked.tables.def(*d);
                (info.name == name)
                    .then(|| format!("{}@{}", info.name, info.span.map_or(0, |s| s.start)))
            })
            .unwrap_or_else(|| name.into())
    };
    let root = format!(
        "{}\n\n-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — caller scratch and LF padding\nopen Validator.Showcase.FragmentV1\nnamespace LaserFragment\ndef program : Program := {{\n provenance := {{\n   format := \"fragment-v1\",\n   sourceRevision := {},\n   semanticsHash := {},\n   relationHash := {},\n   primitiveIdentities := [],\n   elaborations := [\"eager predicate expansion\", \"record scalarization\", \"scalar Option\", \"structured control preparation\", \"machine ranges\", \"threshold digit pool: numeric digits/default 0, explicit ASCII +48\", \"scratch binding: two caller partitions; S3 frameBytes parameter remains 0\", \"lanes unpinned: no bridge supplied\"] }}\n layouts := {}\n constants := {}\n functions := {}\n entry := {{ function := {}, source := \"b\", logicalLength := {}, tokens := \"toks\", tokenCapacity := {}, refusals := \"refs\", levels := \"levels\", saved := \"saved\", frameArea := \"$frames\", frameBytes := 0, frameAlignment := 8, maxInput := 16777214, paddingBytes := 64, paddingByte := 10, levelCount := 5793, levelStride := 16 }}\n}}\nend LaserFragment\n",
        imports.join("\n"),
        string(provenance.source),
        string(provenance.semantics),
        string(provenance.relation),
        list(layouts.into_values()),
        constants,
        list(functions),
        string(&checked.tables.def(checked.entry).name),
        string(&scalar_binding("n")),
        string(&scalar_binding("tok_cap"))
    );
    modules.insert("Program.lean".into(), root);
    Ok(Snapshot {
        modules,
        functions: checked.closure.len(),
        outside: checked.outside.clone(),
    })
}
