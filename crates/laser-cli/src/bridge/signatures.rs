use super::{
    Result,
    records::{ModuleTypes, ScriptTypes, Wire},
};
use laser_ir::*;
use laser_syntax::{ParamMode, Span, compact};
use std::collections::BTreeSet;

pub(super) const NUM: Ty = Ty::Scalar(ScalarTy::U32);
pub(super) const BYTES: Ty = Ty::Slice {
    elem: ScalarTy::U8,
    writable: false,
};
pub(super) struct Sig {
    pub name: String,
    pub params: Vec<(String, Wire)>,
    pub ret: Wire,
}

pub(super) fn ident(x: &str) -> bool {
    matches!(x.as_bytes().first(), Some(b'a'..=b'z'))
        && x.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

// @ref LLP 0034.002#several-byte-views-in-a-native-call — a host turn
// supplies one buffer. A script may already hold several independent views.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Inputs {
    SingleBuffer,
    KernelViews,
}

impl Sig {
    pub(super) fn byte_indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.params.iter().enumerate().filter_map(|(i, (_, t))| (*t == Wire::Bytes).then_some(i))
    }

    fn checked(name: &str, params: Vec<(String, Wire)>, ret: Wire, inputs: Inputs) -> Result<Self> {
        let mut seen = BTreeSet::new();
        if !ident(name) {
            return Err(format!("unsupported bridge function name {name}").into());
        }
        if params.len() > 8 {
            return Err(format!("{name} accepts up to eight arguments").into());
        }
        if inputs == Inputs::SingleBuffer && params.iter().filter(|(_, t)| *t == Wire::Bytes).count() > 1 {
            return Err(format!(
                "{name} accepts at most one immutable byte slice at this entry. Only TypeScript calls to K kernels can borrow several"
            ).into());
        }
        for (p, _) in &params {
            if p == "this" {
                return Err(format!(
                    "{name} has a TypeScript this parameter that is erased at runtime"
                )
                .into());
            }
            if !ident(p) || !seen.insert(p) {
                return Err(
                    format!("{name} requires unique simple parameter names, found {p}").into(),
                );
            }
        }
        if ret == Wire::Bytes {
            return Err(format!("{name} cannot return a borrowed byte slice").into());
        }
        Ok(Self {
            name: name.into(),
            params,
            ret,
        })
    }
}

// Consume only the closed, line-oriented subset produced by tsc. Do not try
// to extract plausible declarations from overloaded or nested TS syntax.
#[cfg(test)]
pub(super) fn scripts(dts: &str, selected: Option<&[&str]>) -> Result<Vec<Sig>> {
    script_api(dts, selected, &ModuleTypes::new())
}

pub(super) fn script_api(
    dts: &str,
    selected: Option<&[&str]>,
    kernels: &ModuleTypes,
) -> Result<Vec<Sig>> {
    let (types, decls) = ScriptTypes::parse(dts, kernels)?;
    let mut result = vec![];
    let mut seen = BTreeSet::new();
    for line in decls {
        let err = || format!("unsupported TypeScript declaration {line}");
        let function = line.strip_prefix("export declare function ");
        let arrow = line.strip_prefix("export declare const ");
        if let Some(names) = selected {
            let Some(rest) = function.or(arrow) else {
                continue;
            };
            let ident = rest
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '$')
                .next()
                .unwrap_or("");
            if !names.contains(&ident) {
                continue;
            }
        }
        let ((name, list), ret) = function
            .and_then(|s| s.strip_suffix(';')?.split_once("): "))
            .and_then(|(s, r)| Some((s.split_once('(')?, r)))
            .or_else(|| {
                let (s, r) = arrow?.strip_suffix(';')?.split_once(") => ")?;
                Some((s.split_once(": (")?, r))
            })
            .ok_or_else(err)?;
        if !seen.insert(name) {
            return Err(err().into());
        }
        let mut params = vec![];
        if !list.is_empty() {
            for pair in list.split(", ") {
                let (arg, ty) = pair.split_once(": ").ok_or_else(err)?;
                params.push((
                    arg.into(),
                    types.wire(ty).map_err(|e| format!("{line} ({e})"))?,
                ));
            }
        }
        result.push(Sig::checked(
            name,
            params,
            types.wire(ret).map_err(|e| format!("{line} ({e})"))?,
            Inputs::SingleBuffer,
        )?);
    }
    if let Some(names) = selected {
        for name in names {
            if !seen.contains(name) {
                return Err(format!("missing synchronous TypeScript function {name}").into());
            }
        }
    }
    if result.is_empty() {
        return Err("main.ts must export a synchronous function".into());
    }
    Ok(result)
}

// Cross-check the erased parameter list. An ambient declaration has no JS
// export. Session initialization also checks the actual Ibex module namespace.
pub(super) fn check_js(api: &[Sig], js: &str) -> Result<()> {
    let functions = js
        .lines()
        .filter_map(|l| l.strip_prefix("export function "))
        .filter_map(|l| l.split_once(") {").map(|v| v.0))
        .collect::<BTreeSet<_>>();
    for s in api {
        let params = s
            .params
            .iter()
            .map(|(n, _)| n.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let key = format!("{}({params}", s.name);
        let arrow = format!("export const {} = ({params}) =>", s.name);
        if !functions.contains(key.as_str()) && !js.lines().any(|line| line.starts_with(&arrow)) {
            return Err(format!(
                "{} needs a matching synchronous JavaScript implementation",
                s.name
            )
            .into());
        }
    }
    Ok(())
}

fn portable(raw: &str) -> Result<(String, compact::SourceMap)> {
    let (src, alts, map) = compact::lower_mapped(raw)?;
    if !alts.is_empty() {
        return Err("bridge requires portable K bodies".into());
    }
    Ok((src, map))
}

pub(super) fn kernel_module(raw: &str) -> Result<(IrModule, Vec<Sig>)> {
    let (src, map) = portable(raw)?;
    let mut m = elaborate_k("kernel", &src, &[], None).0;
    super::check::diagnose(&m, &map)?;
    // @ref LLP 0036.000#kernel-selection — an ABI export without pub is
    // for native libraries. Keep its body for effects and certification.
    for f in &mut m.functions {
        f.export_abi = f.is_pub;
    }
    let exports = validate(&m, Kind::Kernel)?;
    Ok((m, exports))
}

pub(super) fn standalone(raw: &str, entry: &str) -> Result<(IrModule, Sig)> {
    let (src, map) = portable(raw)?;
    let mut m = elaborate_k("program", &src, &[], None).0;
    super::check::diagnose(&m, &map)?;
    select_entry(&mut m, entry)?;
    let mut api = validate(&m, Kind::Standalone)?;
    api[0].check_cli()?;
    Ok((m, api.remove(0)))
}

// Executable entries are selected by public name, with no source ABI
// annotation required. This selection never changes the library path.
fn select_entry(module: &mut IrModule, entry: &str) -> Result<()> {
    let mut found = false;
    for f in &mut module.functions {
        f.export_abi = f.name == entry && (f.is_pub || f.export_abi);
        found |= f.export_abi;
    }
    if !found {
        return Err(format!("missing public K entry {entry}").into());
    }
    Ok(())
}

// @ref LLP 0034.002#mixed-imports-in-k-callers — neither synthetic
// identity can be spelled by a native K module. A TS and a K sibling
// may share a stem without sharing a calling convention.
pub(super) const SCRIPT: &str = "@script";

pub(super) fn import(raw: &str) -> Result<Option<compact::ScriptHeader<'_>>> {
    let Some(header) = compact::script_header(raw)? else {
        return Ok(None);
    };
    let row = &header.script;
    if !row.file.strip_suffix(".ts").is_some_and(super::graph::module_name) {
        return Err(format!("K line {}: expected a sibling TypeScript filename", row.line).into());
    }
    for item in &row.names {
        if !ident(item) {
            return Err(format!("K line {}: invalid TypeScript import {item:?}", row.line).into());
        }
    }
    Ok(Some(header))
}

// Preserve the import (including its original spelling and comments) as
// part of the equivalence check. Formatting never needs a script toolchain.
pub(crate) fn format_k(source: &str, layout: compact::Layout) -> Result<String> {
    let body = match import(source)? {
        Some(header) => header.body,
        None => source,
    };
    let mut text = source[..source.len() - body.len()].to_owned();
    let formatted = compact::format(body, layout)?;
    // The body formatter uses LF. Do not introduce mixed endings after
    // preserving an import header from a CRLF file.
    if text.ends_with("\r\n") {
        text.push_str(&formatted.replace('\n', "\r\n"));
    } else {
        text.push_str(&formatted);
    }
    Ok(text)
}

pub(super) fn app_module(
    header: &compact::ScriptHeader<'_>,
    scripts: &[Sig],
    entry: Option<&str>,
    kernels: &super::kernels::Kernels,
) -> Result<(IrModule, Vec<String>, Vec<Sig>)> {
    let script = &header.script;
    if entry.is_none() && script.file != "main.ts" {
        return Err("laser bridge requires main.ts".into());
    }
    let names: Vec<_> = script.names.iter().map(|s| (*s).to_owned()).collect();
    let mut iface = ModuleInterface {
        name: SCRIPT.into(),
        ..Default::default()
    };
    for name in &names {
        let sig = scripts
            .iter()
            .find(|s| s.name == *name)
            .ok_or_else(|| format!("missing TypeScript export {name}"))?;
        let f = ExportedFn {
            name: name.clone(),
            params: sig
                .params
                .iter()
                .map(|(p, t)| Ok((p.clone(), ParamMode::In, t.import(&mut iface)?, false)))
                .collect::<Result<_>>()?,
            ret_ty: sig.ret.import(&mut iface)?,
            facets: Default::default(),
            certify: Default::default(),
            requires: vec![],
            ensures: vec![],
        };
        if iface.functions.insert(name.clone(), f).is_some() {
            return Err(format!("duplicate import {name}").into());
        }
    }
    let (src, map) = header.lower_body()?;
    let mut symbols = names.clone();
    symbols.extend(iface.record_names.iter().cloned());
    let mut unique = BTreeSet::new();
    for symbol in &symbols {
        if !unique.insert(symbol.clone()) {
            return Err(format!("K line {}: ambiguous imported name {symbol}", script.line).into());
        }
    }
    // The elaborator consumes Beam spans, while import declarations live
    // outside the body. Attribute header errors to their original K rows.
    let mut edges = vec![(iface, symbols, Span::default())];
    for row in &header.native {
        let stem = row.file.strip_suffix(".lsrk").ok_or("expected K provider")?;
        let provider = kernels.provider(stem).ok_or_else(|| format!("missing provider {stem}"))?;
        let iface = k_interface(provider);
        for &name in &row.names {
            let fail = |msg: &str| format!("K line {}: {stem}.{name} {msg}", row.line);
            if !unique.insert(name.to_owned()) {
                return Err(fail("conflicts with an imported type").into());
            }
            let sig = iface.functions.get(name)
                .ok_or_else(|| fail("is not a public native K function with a scalar result"))?;
            if !sig.facets.no_gc || sig.params.iter().any(|(_, mode, ty, project)| {
                *project || *mode != ParamMode::In || !(matches!(ty, Ty::Scalar(_)) || *ty == BYTES)
            }) {
                return Err(fail("requires no_gc and read-only scalar or byte inputs").into());
            }
        }
        let selected = row.names.iter().map(|s| (*s).to_owned()).collect();
        edges.push((iface, selected, Span::default()));
    }
    let (mut m, used) = elaborate_k("@caller", &src, &edges, None);
    super::check::diagnose(&m, &map)?;
    if let Some(entry) = entry {
        select_entry(&mut m, entry)?;
    }
    let entries = validate(&m, Kind::ScriptCaller)?;
    if entry.is_some() {
        entries[0].check_cli()?;
    }
    // Resolve imported record IDs again in the consumer. A name collision
    // must never silently change the C signature seen by a callback.
    for imported in &m.imported_fns {
        if imported.module != SCRIPT {
            continue;
        }
        let sig = scripts
            .iter()
            .find(|s| s.name == imported.name)
            .ok_or("unknown callback")?;
        let types = imported
            .params
            .iter()
            .map(|(_, _, ty, _)| Wire::from_k(&m, *ty))
            .collect::<Result<Vec<_>>>()?;
        if Wire::from_k(&m, imported.ret_ty)? != sig.ret
            || !types.iter().eq(sig.params.iter().map(|(_, t)| t))
        {
            return Err(format!("mismatched import layout for {}", imported.name).into());
        }
    }
    for row in std::iter::once(script).chain(&header.native) {
        for &name in &row.names {
            if !used.contains(name) || m.functions.iter().any(|f| f.name == name)
                || m.records.iter().any(|r| r.name == name)
                || m.sums.iter().any(|r| r.name == name) {
                let kind = if row.file == script.file { "TypeScript" } else { "native K" };
                return Err(format!("K line {}: unused or shadowed {kind} import {name} from {}",
                    row.line, row.file).into());
            }
        }
    }
    Ok((m, names, entries))
}

// @ref LLP 0034.002#native-dependencies-of-script-kernels — public native
// providers have linkage, but only direct imports undergo wire validation.
pub(super) fn graph_kernel(m: &mut IrModule, exposed: bool) -> Result<Vec<Sig>> {
    for f in &mut m.functions {
        f.export_abi = f.is_pub;
    }
    validate(m, if exposed { Kind::Root } else { Kind::Provider })
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Kernel,
    Root,
    Provider,
    ScriptCaller,
    Standalone,
}

fn validate(m: &IrModule, kind: Kind) -> Result<Vec<Sig>> {
    let app = kind == Kind::ScriptCaller;
    let linked = matches!(kind, Kind::Root | Kind::Provider);
    let kernel = kind == Kind::Kernel || linked;
    debug_assert!(!m.has_errors());
    if !m.externs.is_empty() || !m.imported_roms.is_empty() || (!app && !linked && !m.imported_fns.is_empty())
    {
        return Err("bridge requires a closed module".into());
    }
    if linked {
        for imp in &m.imported_fns {
            if !imp.facets.no_gc || imp.params.iter().any(|(_, mode, ty, project)| {
                *mode != ParamMode::In || *project || matches!(ty, Ty::Slice { writable: true, .. })
            }) {
                return Err(format!("{}: native kernel imports require no_gc and read-only parameters", imp.name).into());
            }
        }
    }
    let mut unique = BTreeSet::new();
    for name in m
        .records
        .iter()
        .map(|r| &r.name)
        .chain(m.sums.iter().map(|s| &s.name))
    {
        if !unique.insert(name.to_owned()) {
            return Err(format!("duplicate or shadowed bridge type {name}").into());
        }
    }
    let mut exports = vec![];
    for f in &m.functions {
        // Check every helper, including functions outside the current export set.
        if app && (f.facets.no_gc || !f.certify.is_empty()) {
            return Err(format!(
                "{}: K callers importing TypeScript cannot promise no_gc or certify native effects",
                f.name
            )
            .into());
        }
        if kernel && !f.facets.no_gc {
            return Err(format!("{}: all kernel functions require no_gc", f.name).into());
        }
        check_calls(m, f, &f.body, app)?;
        if !f.export_abi || kind == Kind::Provider {
            continue;
        }
        if kernel && f.name == "globalThis" {
            return Err("globalThis is reserved by the TypeScript facade".into());
        }
        exports.push(signature(m, f, kind)?);
    }
    if kind != Kind::Provider && (exports.is_empty() || exports.len() > 32768) {
        if kernel {
            return Err("expected 1 to 32768 public K functions in a script kernel".into());
        }
        return Err("expected 1 to 32768 @export_abi functions".into());
    }
    Ok(exports)
}

pub(super) fn project_entry(m: &IrModule, entry: &str) -> Result<Sig> {
    let f = m.functions.iter().find(|f| f.name == entry && f.export_abi)
        .ok_or_else(|| format!("missing public K entry {entry}"))?;
    let sig = signature(m, f, Kind::Standalone)?;
    sig.check_cli()?;
    Ok(sig)
}

fn signature(m: &IrModule, f: &IrFunction, kind: Kind) -> Result<Sig> {
    let ret = Wire::from_k(m, f.ret_ty).map_err(|e| format!("{} result: {e}", f.name))?;
    let mut params = vec![];
    for p in &f.params {
        let l = &f.locals[p.0 as usize];
        if l.mode != ParamMode::In || l.is_project || l.is_mut {
            return Err(format!("{} requires read-only parameters", f.name).into());
        }
        if kind != Kind::ScriptCaller && l.name == "out_ret" {
            return Err("out_ret is reserved for the native result".into());
        }
        params.push((
            l.name.clone(),
            Wire::from_k(m, l.ty)
                .map_err(|e| format!("{} parameter {}: {e}", f.name, l.name))?,
        ));
    }
    let inputs = match kind {
        Kind::Kernel | Kind::Root => Inputs::KernelViews,
        _ => Inputs::SingleBuffer,
    };
    Sig::checked(&f.name, params, ret, inputs)
}

fn original_loan(f: &IrFunction, arg: &PureExpr) -> bool {
    let PureExpr::Local(id, BYTES, _) = arg else {
        return false;
    };
    let local = &f.locals[id.0 as usize];
    f.params.contains(id) && !local.is_mut && !local.is_project && local.mode == ParamMode::In
}

fn check_calls(m: &IrModule, f: &IrFunction, body: &[IrStmt], app: bool) -> Result<()> {
    use IrStmt::*;
    let nested = |b: &[IrStmt]| check_calls(m, f, b, app);
    for s in body {
        match s {
            If {
                then_body,
                else_body,
                ..
            } => {
                nested(then_body)?;
                nested(else_body)?
            }
            While { body, .. } | ForCounted { body, .. } => nested(body)?,
            Match { arms, .. } => {
                for a in arms {
                    nested(&a.body)?
                }
            }
            SwitchInt { arms, default, .. } => {
                for a in arms {
                    nested(&a.body)?
                }
                nested(default)?
            }
            BuiltinCall { name, .. } if lookup_pure_builtin(name).is_some() => (),
            BuiltinCall { name, .. }
                if !m
                        .imported_fns
                        .iter()
                        .any(|i| name.strip_prefix("__modcall_") == Some(&i.name)) =>
            {
                return Err(format!("unsupported call {name}").into());
            }
            // A native module call is distinct from a VM callback. The graph
            // has already bound it to a read-only no_gc signature above.
            BuiltinCall { args, .. } if !app => {
                for (_, arg) in args {
                    if arg.ty() == BYTES && !original_loan(f, arg) {
                        return Err("forward the original immutable byte parameter".into());
                    }
                }
            }
            Call { args, .. } | BuiltinCall { args, .. } if app => {
                // One loan per entry. Helpers can forward an immutable parameter
                // directly, never a computed window, local array, or ROM slice.
                for (_, arg) in args {
                    if matches!(arg.ty(), Ty::Slice { .. }) && !original_loan(f, arg) {
                        return Err("forward the original immutable byte parameter".into());
                    }
                }
            }
            Tailcall { .. } | WithLock { .. } | CageStoreBarrier { .. } => {
                return Err("unsupported bridge effect".into());
            }
            _ => (),
        }
    }
    Ok(())
}
