//! @ref LLP 0046.044#revision — experimental source graphs for inspection
//! and differential replay. They are deliberately absent from native selection.
use laser_ir::columns;
pub mod entry;
mod flow;
mod isa;
mod lanes;
mod locals;
mod placement;
mod procedure;
mod program;
mod proof;
mod replay;
mod rows;
#[cfg(test)]
mod tests;
pub mod trial;
mod values;
mod window;
#[cfg(test)]
#[path = "../../../../examples/direct/windows/trial.rs"]
mod windows;

use isa::{Op, Reg, Width, register};
use laser_ir::{IrFunction, IrModule, RecordDef, ScalarTy, Ty};
use laser_syntax::ParamMode;
use std::collections::BTreeMap;

type Result<T> = std::result::Result<T, String>;
type Labels = BTreeMap<String, usize>;

#[derive(Debug)]
struct Param {
    name: String,
    bytes: usize,
    slice: bool,
    edit: bool,
}
#[derive(Debug, Copy, Clone)]
enum Source {
    Value(usize),
    Address(usize, Option<usize>),
    Length(usize, u32),
    MinLength(u64),
    Groups(usize, usize, u32),
    Pair(usize, usize),
}
struct Instruction {
    label: Option<String>,
    line: usize,
    text: String,
    expanded: Option<String>,
    op: Op,
    word: u32,
}
pub struct Region<'a> {
    module: &'a IrModule,
    function: &'a IrFunction,
    params: Vec<Param>,
    bindings: Vec<(Reg, Source)>,
    rows: Vec<rows::Row>,
    columns: Vec<columns::Column>,
    reuse: Option<columns::Plan>,
    outputs: Vec<(Reg, Width)>,
    code: Vec<Instruction>,
    programs: Vec<program::Use>,
    placements: placement::Places,
    calls: Option<procedure::Layout>,
    events: flow::reads::Events,
    report: Report,
    watch: Option<proof::interval::Watch>,
}

/// Optional memory observations at zero-based body word indices.
#[derive(Default, Debug)]
pub struct EventContract {
    pub reads: Vec<usize>,
    pub writes: Vec<usize>,
    pub unclaimed: Vec<usize>,
    pub order: Vec<usize>,
    pub conclusion: String,
}

#[derive(Default, Debug)]
pub struct Report {
    pub validations: Vec<flow::Validation>,
    pub entry: Vec<String>,
    pub premises: Vec<String>,
    pub input_locations: usize,
    pub output_locations: usize,
    pub spans: &'static str,
    pub diagnostics: Vec<String>,
    pub instructions: Vec<Site>,
}
#[derive(Debug)]
pub struct Site {
    vector_live: u32,
    live: u64,
    origin: Option<usize>,
    pub label: Option<String>,
    pub line: usize,
    pub text: String,
    pub expanded: Option<String>,
    pub word: u32,
    pub reads: Vec<String>,
    pub writes: Vec<String>,
    pub zero_extends: Vec<String>,
    pub flag_origin: Option<String>,
    pub guard: Option<usize>,
    pub loan: Option<flow::Loan>,
    pub inputs: Vec<String>,
    pub required_names: Vec<String>,
    pub edges: Vec<Edge>,
    pub memory: Option<Footprint>,
    pub visits: u64,
}
#[derive(Debug)]
pub struct Edge {
    pub kind: &'static str,
    pub to: Option<usize>,
    pub missing: Vec<String>,
    pub nonempty: Vec<String>,
    pub visits: u64,
}
/// @ref LLP 0048.006#revision — identify the order of lanes
/// separately from the contiguous byte interval.
#[derive(Debug)]
pub struct VectorTuple {
    pub first: usize,
    pub count: usize,
    pub fields: usize,
    pub lane_bytes: usize,
    pub register_bytes: usize,
}

#[derive(Debug)]
pub struct Footprint {
    pub tuple: Option<VectorTuple>,
    pub view: Option<String>,
    pub store: bool,
    pub bytes: usize,
    pub offset: i32,
    pub update: Option<i32>,
    pub extent: &'static str,
    pub conditional: Option<Span>,
}
#[derive(Debug)]
pub struct Span {
    pub rule: &'static str,
    pub requires: String,
    pub producer_offsets: Vec<usize>,
    check: SpanCheck,
}
#[derive(Debug, Clone, Copy)]
enum SpanCheck {
    Elements {
        arg: usize,
        remaining: i64,
        published: u64,
    },
    Counted {
        count: Reg,
        stride: i64,
        interval: Option<(usize, usize)>,
        positive: bool,
        adjustment: i64,
        other: i64,
    },
    Indexed {
        index: Reg,
        divisor: u32,
        scale: u64,
    },
}

fn identifier(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
fn params(f: &IrFunction) -> Result<Vec<Param>> {
    if f.params.len() > 64 {
        return Err("at most 64 region arguments".into());
    }
    f.params
        .iter()
        .map(|id| {
            let p = &f.locals[id.0 as usize];
            let (kind, slice, edit) = match (p.ty, p.mode) {
                (Ty::Scalar(t), ParamMode::In) => (t, false, false),
                (
                    Ty::Slice {
                        elem,
                        writable: false,
                    },
                    ParamMode::In,
                ) => (elem, true, false),
                (
                    Ty::Slice {
                        elem,
                        writable: true,
                    },
                    ParamMode::InOut,
                ) => (elem, true, true),
                _ => return Err(format!("unsupported region parameter {}", p.name)),
            };
            let bytes = match kind {
                ScalarTy::U8 if slice => 1,
                ScalarTy::U32 => 4,
                ScalarTy::U64 => 8,
                _ => return Err(format!("unsupported element width for {}", p.name)),
            };
            Ok(Param {
                name: p.name.clone(),
                bytes,
                slice,
                edit,
            })
        })
        .collect()
}
// @ref LLP 0049.006#proposal — K arguments have unique indices below
// 64. Quote minima in argument order, independent of listing order.
fn members(mask: u64) -> impl Iterator<Item = usize> {
    (0..64).filter(move |i| mask & (1u64 << i) != 0)
}

fn binding(s: &str, params: &[Param]) -> Result<(Reg, Source)> {
    let (r, expr) = s
        .split_once('=')
        .ok_or("expected bind register = expression")?;
    let (r, w) = register(r.trim())?;
    let arg = |n: &str, slice: bool, bytes: usize| {
        params
            .iter()
            .position(|p| p.name == n && p.slice == slice && (bytes == 0 || p.bytes == bytes))
            .ok_or_else(|| format!("missing or mistyped K argument {n}"))
    };
    let view = |n: &str| arg(n, true, 0);
    let index = |n: &str| arg(n, false, 4);
    let divisor = |s: &str| {
        s.parse::<u32>()
            .ok()
            .filter(|n| *n > 0)
            .ok_or("expected positive group size")
    };
    let expr = expr.trim();
    let src = if let Some((op, tail)) = expr.split_once('(') {
        let a = tail
            .strip_suffix(')')
            .ok_or("expected closing )")?
            .split(',')
            .map(str::trim)
            .collect::<Vec<_>>();
        match (op, w, a.as_slice()) {
            ("base", Width::X, [v]) => Source::Address(view(v)?, None),
            ("at", Width::X, [v, i]) => Source::Address(view(v)?, Some(index(i)?)),
            ("len", Width::W, [v]) => Source::Length(view(v)?, 1),
            ("len", Width::W, [v, d]) => Source::Length(view(v)?, divisor(d)?),
            ("minlen", Width::W, [_, _, ..]) => {
                let mut mask = 0;
                for name in &a {
                    let bit = 1u64 << view(name)?;
                    if mask & bit != 0 {
                        return Err(format!("duplicate minlen view {name}"));
                    }
                    mask |= bit;
                }
                Source::MinLength(mask)
            }
            ("groups", Width::X, [lo, hi, d]) => {
                Source::Groups(index(lo)?, index(hi)?, divisor(d)?)
            }
            ("pair", Width::Q, [a, b]) => Source::Pair(arg(a, false, 8)?, arg(b, false, 8)?),
            _ => return Err(format!("invalid binding or width: {s}")),
        }
    } else {
        Source::Value(arg(expr, false, w.bytes())?)
    };
    Ok((r, src))
}
fn returns(s: &str, module: &IrModule, f: &IrFunction) -> Result<Vec<(Reg, Width)>> {
    let types = match f.ret_ty {
        Ty::Record(id) => RecordDef::resolved(&module.records, id)
            .ok_or("missing record")?
            .fields
            .iter()
            .map(|f| f.ty)
            .collect::<Vec<_>>(),
        t => vec![t],
    };
    let mut flat = vec![];
    let mut out = vec![];
    for item in s.split(',') {
        let (r, w) = register(item.trim())?;
        if out.iter().any(|&(prev, _)| prev == r) {
            return Err("duplicate return register".into());
        }
        out.push((r, w));
        if w == Width::Q {
            flat.push(Ty::Scalar(ScalarTy::U64))
        }
        flat.push(Ty::Scalar(if w == Width::W {
            ScalarTy::U32
        } else {
            ScalarTy::U64
        }));
    }
    if flat != types {
        return Err("return registers disagree with K fields in declaration order".into());
    }
    Ok(out)
}

impl<'a> Region<'a> {
    pub fn parse(module: &'a IrModule, src: &str) -> Result<Self> {
        if module.has_errors() {
            return Err("region requires a checked K module".into());
        }
        if src.lines().any(|s| s.trim_start().starts_with("proc ")) {
            return procedure::parse(module, src);
        }
        Self::parse_graph(module, src, false)
    }

    fn parse_graph(module: &'a IrModule, src: &str, private: bool) -> Result<Self> {
        let mut lines = src.lines().enumerate().filter_map(|(i, s)| {
            let line = s.split_once("//").map_or(s, |(code, _)| code).trim();
            (!line.is_empty()).then_some((i + 1, line))
        });
        let name = lines
            .next()
            .and_then(|(_, s)| s.strip_prefix("machine arm64 ")?.strip_suffix(':'))
            .filter(|s| identifier(s))
            .ok_or("expected machine arm64 function:")?;
        let function = module
            .functions
            .iter()
            .find(|f| f.name == name)
            .ok_or("unknown K function")?;
        let params = params(function)?;
        let mut entry = vec![];
        let mut bindings = vec![];
        let mut rows = vec![];
        let mut claims = vec![];
        let mut reads = vec![];
        let mut columns = vec![];
        let mut reuse = None;
        let mut outputs = None;
        let mut labels = Labels::new();
        let mut pending = None;
        let mut raw = vec![];
        let mut placements = placement::Places::default();
        let mut library = program::Library::default();
        let mut programs = Vec::new();
        while let Some((line, s)) = lines.next() {
            if outputs.is_none() {
                entry.push(s.to_owned());
                if let Some(header) = s.strip_prefix("op ") {
                    library
                        .define(
                            line,
                            header,
                            &mut lines
                                .by_ref()
                                .inspect(|(_, part)| entry.push((*part).into())),
                        )
                        .map_err(|e| format!("line {line}: {s} {e}"))?;
                } else if let Some(place) = s.strip_prefix("place ") {
                    placements
                        .declare(place)
                        .map_err(|e| format!("line {line}: {e}"))?;
                } else if let Some(expr) = s.strip_prefix("bind ") {
                    let expr = placements
                        .binding(expr)
                        .map_err(|e| format!("line {line}: {e}"))?;
                    let b = binding(&expr, &params).map_err(|e| format!("line {line}: {e}"))?;
                    if bindings.iter().any(|&(r, _)| r == b.0) {
                        return Err(format!("line {line}: duplicate register binding"));
                    }
                    bindings.push(b);
                } else if s.starts_with("read ")
                    || s.starts_with("write ")
                    || s.starts_with("stores ")
                {
                    reads.push((line, s));
                } else if s.starts_with("dead ")
                    || s.starts_with("before_store ")
                    || s.starts_with("preserve ")
                {
                    claims.push((line, s));
                } else if let Some(request) = s.strip_prefix("rows ") {
                    rows.push((line, request));
                } else if matches!(s, "check fields" | "reuse fields") && columns.is_empty() {
                    columns = columns::discover(module, function)?;
                    if s == "reuse fields" {
                        reuse = Some(columns::plan(module, function)?);
                    }
                } else if let Some(regs) = s.strip_prefix("returns ") {
                    let regs = placements
                        .results(regs)
                        .map_err(|e| format!("line {line}: {e}"))?;
                    outputs = Some(returns(&regs, module, function)?)
                } else {
                    return Err(format!("line {line}: expected bind or returns"));
                }
            } else if let Some(label) = s.strip_suffix(':') {
                if !identifier(label)
                    || pending.is_some()
                    || labels.insert(label.into(), raw.len()).is_some()
                {
                    return Err(format!(
                        "line {line}: invalid, duplicate or empty label {label}"
                    ));
                }
                pending = Some(label.to_string());
            } else {
                if labels.is_empty() {
                    return Err(format!("line {line}: expected entry label"));
                }
                let resolved = placements
                    .resolve(line, s)
                    .map_err(|e| format!("line {line}: {e}"))?;
                if let Some(call) = resolved.as_deref().unwrap_or(s).strip_prefix("use ") {
                    let (demand, words) = library
                        .expand(call, raw.len())
                        .map_err(|e| format!("line {line}: {s}: {e}"))?;
                    programs.push(demand);
                    for word in words {
                        raw.push((pending.take(), line, s, Some(word)));
                    }
                } else {
                    if raw.len() >= program::LIMIT {
                        return Err("region inspection limit is 4096 words".into());
                    }
                    raw.push((pending.take(), line, s, resolved));
                }
            }
        }
        let outputs = outputs.ok_or("missing returns")?;
        if raw.is_empty() || pending.is_some() {
            return Err("empty region or label".into());
        }
        let mut region = Self {
            function,
            module,
            params,
            bindings,
            rows: Vec::new(),
            columns,
            reuse,
            outputs,
            code: vec![],
            programs,
            placements,
            calls: None,
            events: Default::default(),
            report: Report::default(),
            watch: None,
        };
        for (line, request) in rows {
            region
                .add_rows(request)
                .map_err(|why| format!("line {line}: {why}"))?;
        }
        // @ref LLP 0047.010.003#two-live-values — a named add can also
        // have an expansion. Only rowaddr promises a stable implicit base.
        let mut row_bases = 0u64;
        for (pc, (label, line, text, inline)) in raw.into_iter().enumerate() {
            let expanded =
                if let Some(args) = inline.as_deref().unwrap_or(text).strip_prefix("rowaddr ") {
                    let (add, root) = region
                        .row_address(args)
                        .map_err(|e| format!("line {line}: {e}"))?;
                    row_bases |= 1u64 << root;
                    Some(add)
                } else {
                    inline
                };
            let (op, word) = if private
                && matches!(
                    text,
                    "__proc_save" | "__proc_call" | "__proc_leave" | "__proc_restore"
                ) {
                (isa::Op::Branch(isa::Test::Always, pc + 1), 0x14000001)
            } else {
                isa::parse(expanded.as_deref().unwrap_or(text), pc, &labels)
                    .map_err(|e| format!("line {line}: {e}"))?
            };
            region.code.push(Instruction {
                label,
                line,
                text: text.into(),
                expanded,
                op,
                word,
            });
        }
        // @ref LLP 0047.010.003#revision — validate logical names
        // on the fully expanded graph, preserving all ABI checks.
        if region.placements.active() {
            let inputs = region.bindings.iter().fold(0, |m, (r, _)| m | (1 << r));
            let outputs = region.outputs.iter().fold(0, |m, (r, _)| m | (1 << r));
            region.placements.check(&region.code, inputs, outputs)?;
        }
        region.check_rows(row_bases)?;
        region.report = flow::inspect(&mut region, &labels, &claims, &reads)?;
        for &r in &region.rows {
            region.report.premises.push(region.row_premise(r));
        }
        region.report.entry = entry;
        for fact in &function.validated {
            region
                .report
                .premises
                .push(format!("validated {}", fact.describe(module, function)));
        }
        for col in &region.columns {
            let name = &region.params[col.arg].name;
            let mode = if region.reuse.is_some() {
                "validator walk"
            } else {
                "entry scan"
            };
            region.report.premises.push(format!(
                "{mode} {name} stride {} lane {}: u32::MAX or grouped offset below len({name})",
                1 << col.bits,
                col.lane
            ));
        }
        Ok(region)
    }
    pub fn field_plan(&self) -> Option<&columns::Plan> {
        self.reuse.as_ref()
    }
    fn standalone(&self) -> Result<()> {
        if !self.function.validated.is_empty() {
            return Err("validated helper needs a checked K caller (--caller)".into());
        }
        Ok(())
    }
    pub fn name(&self) -> &str {
        &self.function.name
    }
    pub fn report(&self) -> &Report {
        &self.report
    }
}
