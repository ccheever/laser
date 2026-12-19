//! @ref LLP 0034.004#native-k-modules — K-only discovery, then the common
//! graph and typed elaborator. Source maps never enter the object identity.
use crate::{
    Diagnostic, ExportedRecord, IrModule, ModuleInterface, ProgramIr, Severity, Ty,
};
use laser_syntax::{Item, Span, compact};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

mod bundled;
mod contract_calls;
pub(crate) mod signatures;

fn stem(path: &Path) -> Result<String, String> {
    path.file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| compact::module_name(s) && path.extension().is_some_and(|e| e == "lsrk"))
        .map(str::to_owned)
        .ok_or_else(|| format!("invalid native K module name: {}", path.display()))
}

// @ref LLP 0034.004#parallel-source-processing — these jobs only read
// shared inputs. Keep results in input order even when a worker cannot
// start. Avoid spawning threads for short chains and small projects.
pub(crate) fn map_ready<T: Sync, R: Send>(
    items: &[T],
    workers: usize,
    process: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let n = workers.min(items.len() / 4);
    if n <= 1 {
        return items.iter().map(process).collect();
    }
    std::thread::scope(|scope| {
        let mut chunks = items.chunks(items.len().div_ceil(n));
        let first = chunks.next().unwrap();
        let run = |chunk: &[T]| chunk.iter().map(&process).collect::<Vec<_>>();
        let mut handles = Vec::new();
        for chunk in chunks {
            // Recursive parsers need the same stack headroom as a CLI main.
            let worker = std::thread::Builder::new()
                .stack_size(8 << 20)
                .spawn_scoped(scope, move || run(chunk));
            handles.push((chunk, worker));
        }
        let mut result = run(first);
        for (chunk, handle) in handles {
            result.extend(match handle {
                Ok(h) => h.join().expect("K frontend worker panicked"),
                Err(_) => run(chunk),
            });
        }
        result
    })
}

struct Source {
    variants: Vec<compact::AsmVariant>,
    beam: String,
    map: compact::SourceMap,
    imports: Vec<(String, Vec<String>, Span)>,
    types: Vec<(String, bool, Span)>,
}

fn sibling(base: &Path, name: &str) -> Result<std::path::PathBuf, String> {
    let file = base.join(format!("{name}.lsrk"));
    let io = |e| format!("{}: {e}", file.display());
    if !fs::symlink_metadata(&file).map_err(io)?.is_file()
        || file.canonicalize().map_err(io)? != file
    {
        return Err(format!("expected a unique sibling file for {name}.lsrk"));
    }
    Ok(file)
}

fn read_source(
    base: &Path,
    name: &str,
    roots: &BTreeMap<String, String>,
    declarations: Option<&str>,
    selection: bool,
) -> Result<Source, String> {
    if name == compact::BUNDLED_FMT {
        if selection {
            return Err("machine selection requires sibling K files".into());
        }
        if let Some(kind) = declarations {
            return Err(format!("{kind} dependencies must contain only public records and imports"));
        }
        return bundled::source(bundled::TEXT);
    }
    let file = sibling(base, name)?;
    let io = |e| format!("{}: {e}", file.display());
    let source;
    let src = match roots.get(name) {
        Some(root) => root,
        None => {
            source = fs::read_to_string(&file).map_err(io)?;
            &source
        }
    };
    if selection {
        let (input, variants) = compact::lower_native_selection(src)
            .map_err(|e| format!("{}: {e}", file.display()))?;
        let mut file = source_from_module(name, input)?;
        file.variants = variants;
        return Ok(file);
    }
    let input = compact::lower_native_module(src).map_err(|e| format!("{}: {e}", file.display()))?;
    if let Some(kind) = declarations
        && let Some(item) = input.ast.items.iter().find(|item| match item {
            Item::Use(_) => false,
            Item::Record(r) => !r.is_pub,
            _ => true,
        })
    {
        let at = input.map.origin(item.span()).filter(|_| kind == "host")
            .map(|o| format!("{}:", o.line)).unwrap_or_default();
        return Err(format!("{name}.lsrk:{at} {kind} dependencies must contain only public records and imports"));
    }
    source_from_module(name, input)
}

fn source_from_module(name: &str, input: compact::NativeModule) -> Result<Source, String> {
    let compact::NativeModule { beam, ast, map } = input;
    // Release each tree inside its worker. Retaining every AST until
    // elaboration would nearly double memory on the 1,024-module trial.
    let mut imports = Vec::new();
    let mut types = Vec::new();
    for item in ast.items {
        match item {
            Item::Use(u) => {
                if u.path.len() == 2 && u.path.join(".") == compact::BUNDLED_FMT {
                    imports.push((compact::BUNDLED_FMT.into(), u.symbols, u.span));
                    continue;
                }
                let [dep] = u.path.as_slice() else {
                    return Err(format!("{name}.lsrk: expected sibling K imports"));
                };
                if !compact::module_name(dep) {
                    return Err(format!("{name}.lsrk: invalid dependency {dep}"));
                }
                imports.push((dep.clone(), u.symbols, u.span));
            }
            Item::Record(r) => types.push((r.name, r.is_pub, r.span)),
            Item::Sum(s) => types.push((s.name, false, s.span)),
            _ => {}
        }
    }
    Ok(Source { variants: vec![], beam, map, imports, types })
}

/// An entry selects only its dependency closure. An explicit directory
/// selects all K roots. Symlinks and differently cased aliases cannot cause
/// the same implementation to appear twice under distinct module names.
pub fn load_k_program(path: &Path) -> Result<ProgramIr, String> {
    load(path, parallelism())
}

fn parallelism() -> usize {
    std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(8)
}

// @ref LLP 0034.002#native-dependencies-of-script-kernels — only these roots
// have script facades. Each module must get a separate C symbol prefix.
pub fn load_k_kernel_graph(
    base: &Path,
    roots: &BTreeMap<String, String>,
) -> Result<ProgramIr, String> {
    if roots.is_empty() || roots.keys().any(|name| !compact::module_name(name)) {
        return Err("expected native K module names for script kernel roots".into());
    }
    let queue = roots
        .keys()
        .map(|name| (name.clone(), String::new()))
        .collect();
    discover(base, queue, parallelism(), Linkage::PerModule, roots, None, None)
}

#[derive(PartialEq)]
enum Linkage {
    Flat,
    PerModule,
}

fn load(path: &Path, workers: usize) -> Result<ProgramIr, String> {
    let mut queue = Vec::new();
    let base = if path.is_dir() {
        for entry in fs::read_dir(path).map_err(|e| format!("{}: {e}", path.display()))? {
            let file = entry
                .map_err(|e| format!("{}: {e}", path.display()))?
                .path();
            if file.extension().is_some_and(|e| e == "lsrk") {
                queue.push((stem(&file)?, String::new()));
            }
        }
        if queue.is_empty() {
            return Err(format!("{}: no .lsrk modules", path.display()));
        }
        queue.sort();
        path
    } else {
        queue.push((stem(path)?, String::new()));
        path.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
    };
    discover(base, queue, workers, Linkage::Flat, &BTreeMap::new(), None, None)
}

// @ref LLP 0043.016#one-checked-entry — the owner emitter consumes one
// body. Its dependencies can contribute declarations but no other code.
pub fn load_k_owner(
    path: &Path, src: &str, owner: &str,
) -> Result<(IrModule, String, compact::HostOwner, compact::SourceMap), String> {
    let name = stem(path)?;
    let (input, schema) = compact::native_owner(src, owner)?;
    let beam = input.beam.clone();
    let (module, map) = selected_module(path, name, input, None)?;
    Ok((module, beam, schema, map))
}

// @ref LLP 0043.041.001#scope — supply the host interface only at
// elaboration of the selected entry. It is never a discoverable file.
pub(crate) struct HostScope {
    pub entry: String,
    pub provider: ModuleInterface,
    pub operations: Vec<(String, usize)>,
    pub width: Option<crate::PointerWidth>,
}

pub fn load_k_host(
    path: &Path, entry: &str, input: compact::NativeModule, provider: ModuleInterface,
    operations: Vec<(String, usize)>, width: Option<crate::PointerWidth>,
) -> Result<IrModule, String> {
    // A host root is an entry, never an import. Preserve standalone
    // entry names such as 17-ops while requiring true sibling names below.
    if path.file_stem().and_then(|s| s.to_str()) != Some(entry) {
        return Err("host entry does not match its source file".into());
    }
    let scope = HostScope { entry: entry.to_owned(), provider, operations, width };
    selected_module(path, entry.to_owned(), input, Some(&scope)).map(|(module, _)| module)
}

struct Selected<'a> {
    root: Source,
    host: Option<&'a HostScope>,
}

fn selected_module(
    path: &Path, name: String, input: compact::NativeModule, host: Option<&HostScope>,
) -> Result<(IrModule, compact::SourceMap), String> {
    let base = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let root = source_from_module(&name, input)?;
    if let Some(scope) = host {
        for (_, names, span) in &root.imports {
            if let Some(n) = names.iter().find(|n| scope.provider.functions.contains_key(*n)) {
                let line = root.map.origin(*span).map_or(0, |o| o.line);
                return Err(format!("{name}.lsrk:{line}: imported name shadows host operation {n}"));
            }
        }
    }
    let queue = vec![(name.clone(), String::new())];
    let selected = Selected { root, host };
    let mut program = discover(base, queue, 1, Linkage::Flat, &BTreeMap::new(), Some(selected), None)?;
    if program.has_errors() {
        let mut errors = Vec::new();
        for d in &program.diagnostics {
            errors.push(format!("{} {}", d.code, d.message));
        }
        for m in &program.modules {
            for d in &m.diagnostics {
                let line = program.k_sources.get(&m.name).and_then(|map| map.origin(d.span))
                    .map_or(0, |o| o.line);
                errors.push(format!("{}.lsrk:{line}: {} {}", m.name, d.code, d.message));
            }
        }
        return Err(errors.join("\n"));
    }
    let module = program.modules.pop().filter(|m| m.name == name)
        .ok_or("missing selected K module")?;
    let map = program.k_sources.remove(&name).ok_or("missing K source map")?;
    Ok((module, map))
}

type Alternatives = BTreeMap<String, Vec<compact::AsmVariant>>;

/// @ref LLP 0049.009.001#binding — same reachable graph and flat symbol checks.
pub fn load_k_selection(path: &Path) -> Result<(ProgramIr, Alternatives), String> {
    let base = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let queue = vec![(stem(path)?, String::new())];
    let mut alternatives = BTreeMap::new();
    let program = discover(base, queue, parallelism(), Linkage::Flat, &BTreeMap::new(), None, Some(&mut alternatives))?;
    Ok((program, alternatives))
}

fn discover(
    base: &Path,
    mut queue: Vec<(String, String)>,
    workers: usize,
    linkage: Linkage,
    roots: &BTreeMap<String, String>,
    selected: Option<Selected<'_>>,
    mut alternatives: Option<&mut Alternatives>,
) -> Result<ProgramIr, String> {
    let selection = alternatives.is_some();
    let base = base
        .canonicalize()
        .map_err(|e| format!("{}: {e}", base.display()))?;
    let mut sources = BTreeMap::new();
    let mut maps = BTreeMap::new();
    let mut imports = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut types = BTreeMap::<String, (String, bool)>::new();
    // A wide entry may import many siblings that in turn share providers.
    // Read each reachable source once. Defer reporting errors until the
    // DFS below picks the original importing file, line and error order.
    let mut ready = BTreeMap::new();
    let host = selected.as_ref().and_then(|s| s.host);
    let declarations = selected.as_ref().map(|_| if host.is_some() { "host" } else { "owner" });
    if let Some(Selected { root, .. }) = selected {
        let name = &queue[0].0;
        sibling(&base, name)?;
        ready.insert(name.clone(), Ok(root));
    } else if workers > 1 {
        let mut next: BTreeSet<_> = queue.iter().map(|(name, _)| name.clone()).collect();
        while !next.is_empty() {
            let wave: Vec<_> = std::mem::take(&mut next).into_iter().collect();
            let files = map_ready(&wave, workers, |name| read_source(&base, name, roots, None, selection));
            let failed = files.iter().any(Result::is_err);
            for (name, file) in wave.into_iter().zip(files) {
                if let Ok(f) = &file {
                    next.extend(f.imports.iter().map(|(dep, ..)| dep.clone()));
                }
                ready.insert(name, file);
            }
            if failed {
                break;
            }
            next.retain(|dep| !ready.contains_key(dep));
        }
    }
    while let Some((name, via)) = queue.pop() {
        if sources.contains_key(&name) {
            continue;
        }
        if !seen.insert(name.to_ascii_lowercase()) {
            return Err(format!(
                "{via}expected a unique sibling file for {name}.lsrk"
            ));
        }
        // Serial builds and paths preceding a queued error read on demand.
        let file = ready
            .remove(&name)
            .unwrap_or_else(|| read_source(&base, &name, roots, declarations, selection))
            .map_err(|e| format!("{via}{e}"))?;
        for (dep, _, span) in &file.imports {
            let line = file.map.origin(*span).map_or(0, |o| o.line);
            queue.push((dep.clone(), format!("{name}.lsrk: K line {line}: ")));
        }
        // @ref LLP 0040.001.000#schema-only-revision — C type guards use
        // bare names. Check actual declarations before allocating imported
        // slots. Two private declarations can still coexist as before.
        if linkage == Linkage::Flat {
            for (ty, shared, span) in file.types {
                if let Some((other, public)) = types.get(&ty) {
                    if shared || *public {
                        let line = file.map.origin(span).map_or(0, |o| o.line);
                        return Err(format!(
                            "{name}.lsrk: K line {line}: shared type `{ty}` conflicts with a declaration in {other}.lsrk"
                        ));
                    }
                } else {
                    types.insert(ty, (name.clone(), shared));
                }
            }
        }
        if let Some(all) = alternatives.as_mut() {
            all.insert(name.clone(), file.variants);
        }
        imports.insert(name.clone(), file.imports);
        maps.insert(name.clone(), file.map);
        sources.insert(name, file.beam);
    }
    if sources.contains_key(compact::BUNDLED_FMT) {
        if linkage != Linkage::Flat {
            return Err("bundled imports require a native K project".into());
        }
        if seen.contains("std_fmt_bytes") {
            return Err("std_fmt_bytes.lsrk conflicts with bundled std:fmt_bytes".into());
        }
    }
    let mut program = crate::module_graph::elaborate_sources(
        &sources, maps, imports, workers, linkage == Linkage::Flat, host,
    );
    check_names(&mut program, linkage);
    bundled::check(&mut program);
    Ok(program)
}

/// The script bridge admits scalar and slice functions only, even for
/// native dependencies. Visibility in the host ABI never implies K visibility.
pub fn k_interface(module: &IrModule) -> ModuleInterface {
    interface(module, false)
}

/// @ref LLP 0043.021#selecting-part-of-a-provider — the same eligibility
/// rule applies to a sibling even when the root only imports its peers.
pub fn native_k_interface(module: &IrModule) -> ModuleInterface {
    interface(module, true)
}

// @ref LLP 0043.017#nominal-closure — validate the whole graph first.
// @ref LLP 0040.001.000#calls-with-an-explicit-shared-declaration — the
// slots identify types in signatures, independently of which names this
// sibling itself defines. Do not duplicate the exporting module's scope.
pub(crate) fn interface(module: &IrModule, native_records: bool) -> ModuleInterface {
    let mut iface = crate::extract_interface(module);
    if native_records {
        let ready = crate::shared_records::admitted(module);
        let mut public = BTreeSet::new();
        let mut slots = BTreeMap::new();
        for id in ready {
            let r = module.record(id);
            if r.is_pub {
                public.insert(&r.name);
            }
            slots.insert(id, ExportedRecord::from_def(&module.name, r));
        }
        iface.native_slots = Some(slots);
        iface.records.retain(|name, _| public.contains(name));
    } else {
        iface.records.clear();
    }
    iface.sums.clear();
    iface.consts.clear();
    let public: BTreeMap<_, _> = module.functions.iter()
        .filter(|def| def.is_pub)
        .map(|def| (def.name.as_str(), def))
        .collect();
    let numeric = crate::row_loans::eligible(module);
    iface.functions.retain(|name, f| {
        let Some(def) = public.get(name.as_str()) else {
            return false;
        };
        excluded(f.ret_ty, f.params.iter().map(|p| (p.2, p.3))).is_none()
            || iface.native_slots.as_ref().is_some_and(|slots| signatures::admit(f, def, slots, &numeric))
    });
    iface
}

// @ref LLP 0041.002#import-failures — never put a nominal name or
// signature into the error. The export filter uses this same predicate.
fn excluded(ret: Ty, params: impl Iterator<Item = (Ty, bool)>) -> Option<String> {
    if !matches!(ret, Ty::Scalar(_)) {
        return Some("its result is not scalar".into());
    }
    for (index, (ty, project)) in params.enumerate() {
        if project {
            return Some(format!("argument {} is projected", index + 1));
        }
        if !matches!(ty, Ty::Scalar(_) | Ty::Slice { .. }) {
            return Some(format!("argument {} is neither a scalar nor a slice", index + 1));
        }
    }
    None
}

// Consult source declarations only on the error path. ABI visibility
// is independent of K visibility, even if the object is already cached.
pub(crate) fn exclusion(module: &IrModule, name: &str, native_records: bool) -> Option<(String, &'static str)> {
    let default = |reason| (reason, "Keep the call in its defining module or expose a scalar result with scalar or slice arguments.");
    if let Some(f) = module.functions.iter().find(|f| f.is_pub && f.name == name) {
        if native_records {
            let params = || f.params.iter().map(|id| &f.locals[id.0 as usize]);
            let ready = crate::shared_records::admitted(module);
            let shared = |ty: Ty| ty.k_record_dependency().is_some_and(|id| ready.contains(&id));
            // @ref LLP 0045.001#first-authoring-pass — explain the
            // visibility boundary without exposing a private type name.
            let private = |ty| matches!(ty, Ty::Record(id)
                if module.records.get(id.0 as usize).is_some_and(|r| !r.is_pub));
            let hint = "For a shareable Copy record, declare it with pub record and import both the record and the function.";
            if private(f.ret_ty) {
                return Some(("its record result is private".into(), hint));
            }
            if let Some(i) = params().position(|p| private(p.ty)) {
                return Some((format!("argument {} is a private record", i + 1), hint));
            }
            if shared(f.ret_ty) || params().any(|p| shared(p.ty) || matches!(p.ty, Ty::Arena(_) | Ty::ArenaScalar(_))) {
                return Some(default("shared records and arenas support in or edit arguments, a scalar or shared Copy result and simple u32 or bool preconditions only".into()));
            }
        }
        return excluded(f.ret_ty, f.params.iter().map(|id| {
            let p = &f.locals[id.0 as usize];
            (p.ty, p.is_project)
        })).map(default);
    }
    if module.sums.iter().any(|s| s.is_pub && s.name == name)
        || module.records.iter().any(|r| r.is_pub && r.name == name)
        || module.consts.iter().any(|c| c.is_pub && c.name == name)
    {
        return Some(default("this declaration is outside the supported import surface".into()));
    }
    None
}

fn check_names(program: &mut ProgramIr, linkage: Linkage) {
    let mut exports = BTreeMap::new();
    let shared: BTreeSet<_> = program.modules.iter()
        .flat_map(|m| m.records.iter().filter(|r| r.is_pub).map(|r| r.name.clone()))
        .collect();
    for m in &mut program.modules {
        for r in &m.records {
            if shared.contains(&r.name)
                && (m.functions.iter().any(|f| f.name == r.name)
                    || m.consts.iter().any(|c| c.name == r.name)
                    || m.imported_fns.iter().any(|f| f.name == r.name))
            {
                m.diagnostics.push(Diagnostic {
                    code: "LSR0203",
                    severity: Severity::Error,
                    span: r.span,
                    message: format!("shared record `{}` conflicts with a value name", r.name),
                    hint: None,
                });
            }
        }
        for f in &m.functions {
            let msg = if m.imported_fns.iter().any(|import| import.name == f.name) {
                format!("local function `{}` shadows an imported function", f.name)
            } else if f.name.starts_with("outcome_") {
                format!("reserved outcome ABI name `{}`", f.name)
            } else if f.export_abi && linkage == Linkage::Flat {
                let Some(other) = exports.insert(&f.name, &m.name) else {
                    continue;
                };
                format!(
                    "duplicate native export `{}`, also defined by {other}.lsrk",
                    f.name
                )
            } else {
                continue;
            };
            m.diagnostics.push(Diagnostic {
                code: "LSR0203",
                severity: Severity::Error,
                span: f.header_span,
                message: msg,
                hint: None,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_preserves_edit_modes_and_private_validation() {
        let dir = std::env::temp_dir().join(format!("laser-k-edit-modes-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let source = include_str!("../../../examples/crossing/storage/modules/batch.lsrk");
        let counts = include_str!("../../../examples/crossing/storage/modules/counts.lsrk");
        let keys = include_str!("../../../examples/crossing/storage/modules/keys.lsrk");
        let path = dir.join("batch.lsrk");
        fs::write(&path,source).unwrap();
        fs::write(dir.join("keys.lsrk"),keys).unwrap();
        fs::write(dir.join("counts.lsrk"),counts).unwrap();
        let (program, variants) = load_k_selection(&path).unwrap();
        assert!(!program.has_errors());
        assert_eq!(variants["counts"][0].function(), "advance");
        assert!(load_k_program(&path).is_err());
        let stale=source.replace("    if not fits(keys:): return 0\n", "");
        fs::write(&path, stale).unwrap();
        let (program,_) = load_k_selection(&path).unwrap();
        let caller=program.modules.iter().find(|m|m.name=="batch").unwrap();
        assert!(caller.diagnostics.iter().any(|d|d.code=="LSR0121" && d.message.contains("possible edit")));
        fs::remove_dir_all(&dir).unwrap();
    }

    // Compare the entire IR, including local IDs, diagnostics, ownership
    // insertions, source coordinates and dependency order. A width of 33
    // exercises both uneven chunks and several waves on a single-core CI host.
    #[test]
    fn parallel_and_serial_discovery_agree_on_wide_shared_graphs() {
        let dir = std::env::temp_dir().join(format!("laser-k-waves-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let write = |name: &str, s: &str| fs::write(dir.join(format!("{name}.lsrk")), s).unwrap();
        let root = dir.join("entry.lsrk");
        let mut imports = String::new();
        let mut body = String::from("pub fn main(x: u32) -> u32:\n\tvar sum=x\n");
        write("shared", "pub fn seed(x: u32) -> u32:\n\treturn x^1\n");
        for i in 0..33 {
            write(
                &format!("provider{i}"),
                &format!(
                    "from \"shared.lsrk\" import seed\npub fn get{i}(x: u32) -> u32:\n\treturn seed(x)^{i}\n"
                ),
            );
            write(
                &format!("middle{i}"),
                &format!(
                    "from \"provider{i}.lsrk\" import get{i}\npub fn call{i}(x: u32) -> u32:\n\treturn get{i}(x)\n"
                ),
            );
            imports.push_str(&format!("from \"middle{i}.lsrk\" import call{i}\n"));
            body.push_str(&format!("\tsum+=call{i}(x)\n"));
        }
        write("entry", &format!("{imports}{body}\treturn sum\n"));
        let compare = |path: &Path| {
            let serial = load(path, 1);
            let parallel = load(path, 8);
            assert_eq!(format!("{serial:?}"), format!("{parallel:?}"));
            parallel
        };
        let graph = compare(&dir).unwrap();
        assert_eq!(graph.modules.len(), 68);
        assert!(!graph.has_errors(), "{:?}", graph.diagnostics);
        write(
            "provider17",
            "record Hidden:\n\tfield: u32\npub fn get17(x: Hidden) -> u32:\n\treturn x.field\n",
        );
        let restricted = compare(&root).unwrap();
        let middle = restricted.modules.iter().find(|m| m.name == "middle17").unwrap();
        assert!(middle.diagnostics.iter().any(|d| {
            d.code == "LSR0203" && d.message.contains("argument 1")
        }));
        assert!(!middle.diagnostics.iter().any(|d| d.code == "LSR0202"));
        write(
            "provider17",
            "from \"shared.lsrk\" import seed\npub fn get17(x: u32) -> u32:\n\treturn seed(x)^17\n",
        );
        write(
            "shared",
            "from \"std:fmt_bytes\" import to_lower_ascii\npub fn seed(x:u32) -> u32:\n\treturn as_u32(to_lower_ascii(as_u8(x)))\n",
        );
        let with_bundle = compare(&root).unwrap();
        assert_eq!(with_bundle.modules.len(), 69);
        assert!(!with_bundle.has_errors());
        write("shared", "pub fn seed(x: u32) -> u32:\n\treturn x^1\n");
        write("unused", "broken source\n");
        assert_eq!(compare(&root).unwrap().modules.len(), 68);
        assert!(compare(&dir).unwrap_err().contains("unused.lsrk"));

        write("provider17", "fn get17(x: u32) -> u32:\n\treturn x\n");
        let missing = compare(&root).unwrap();
        assert!(
            missing
                .modules
                .iter()
                .any(|m| m.name == "middle17" && m.diagnostics.iter().any(|d| d.code == "LSR0203"))
        );
        write(
            "shared",
            "from \"entry.lsrk\" import main\npub fn seed(x: u32) -> u32:\n\treturn main(x)\n",
        );
        assert!(
            compare(&root)
                .unwrap()
                .diagnostics
                .iter()
                .any(|d| d.code == "LSR0201")
        );

        // Earlier in the BFS, later in DFS. A failed read on one branch
        // must not mask a deeper error on the branch selected first.
        write("middle0", "invalid source");
        fs::remove_file(dir.join("provider32.lsrk")).unwrap();
        let err = compare(&root).unwrap_err();
        assert!(
            err.contains("middle32.lsrk: K line 1: ") && err.contains("provider32.lsrk"),
            "{err}"
        );
        fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(test)]
#[test]
fn restricted_diagnostics_only_describe_public_functions() {
    // @ref LLP 0041.002#import-failures — use the same graph for each
    // visibility edit. A private ABI entry is not a K-public declaration.
    let dir = std::env::temp_dir().join(format!("laser-k-restrict-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let entry = dir.join("entry.lsrk");
    fs::write(
        &entry,
        "from \"provider.lsrk\" import ok, see\npub fn main() -> u32:\n\treturn ok(1)\n",
    )
    .unwrap();
    let check = |decl: &str| {
        let text = format!("pub fn ok(x: u32) -> u32:\n\treturn x\n{decl}");
        fs::write(dir.join("provider.lsrk"), text).unwrap();
        let p = load(&entry, 1).unwrap();
        let m = p.modules.iter().find(|m| m.name == "entry").unwrap();
        assert_eq!(m.diagnostics.len(), 1, "{:?}", m.diagnostics);
        let d = m.diagnostics[0].clone();
        assert_eq!(d.code, "LSR0203");
        assert_eq!(p.k_sources["entry"].origin(d.span).unwrap().line, 1);
        assert!(!format!("{d:?}").contains("Private"));
        d
    };
    let absent = check("");
    let private = "fn see(x: u32) -> u32:\n\treturn x\n";
    assert_eq!(format!("{absent:?}"), format!("{:?}", check(private)));
    assert_eq!(
        format!("{absent:?}"),
        format!("{:?}", check(&format!("@export_abi\n{private}")))
    );
    let result = "record Private:\n\tx: u32\npub fn see(x: Private) -> Private:\n\treturn x\n";
    let d = check(result);
    assert!(d.message.contains("record result is private"));
    assert!(d.hint.unwrap().contains("import both the record and the function"));
    let param = "record Private:\n\tx: u32\npub fn see(x: u32, q: Private) -> u32:\n\treturn q.x\n";
    assert!(check(param).message.contains("argument 2 is a private record"));
    assert_eq!(
        format!("{absent:?}"),
        format!("{:?}", check(&param.replace("pub fn see", "fn see")))
    );
    assert!(check(param).hint.unwrap().contains("pub record"));
    assert_eq!(
        excluded(Ty::Scalar(crate::ScalarTy::Unit), std::iter::empty()),
        None
    );
    assert!(
        excluded(
            Ty::Scalar(crate::ScalarTy::U32),
            [(Ty::Scalar(crate::ScalarTy::U32), true)].into_iter()
        )
        .unwrap()
        .contains("projected")
    );
    assert!(
        excluded(
            Ty::Slice {
                elem: crate::ScalarTy::U8,
                writable: false
            },
            std::iter::empty()
        )
        .unwrap()
        .contains("result")
    );
    fs::remove_dir_all(dir).unwrap();
}
