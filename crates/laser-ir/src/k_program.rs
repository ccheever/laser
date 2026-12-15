//! @ref LLP 0034.004#native-k-modules — K-only discovery, then the common
//! graph and typed elaborator. Source maps never enter the object identity.
use crate::{Diagnostic, IrModule, ModuleInterface, ProgramIr, Severity, Ty};
use laser_syntax::{Item, Span, compact};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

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
    beam: String,
    map: compact::SourceMap,
    imports: Vec<(String, Vec<String>, Span)>,
}

fn read_source(
    base: &Path,
    name: &str,
    roots: &BTreeMap<String, String>,
) -> Result<Source, String> {
    let file = base.join(format!("{name}.lsrk"));
    let io = |e| format!("{}: {e}", file.display());
    if !fs::symlink_metadata(&file).map_err(io)?.is_file()
        || file.canonicalize().map_err(io)? != file
    {
        return Err(format!("expected a unique sibling file for {name}.lsrk"));
    }
    let source;
    let src = match roots.get(name) {
        Some(root) => root,
        None => {
            source = fs::read_to_string(&file).map_err(io)?;
            &source
        }
    };
    let compact::NativeModule { beam, ast, map } =
        compact::lower_native_module(src).map_err(|e| format!("{}: {e}", file.display()))?;
    // Release each tree inside its worker. Retaining every AST until
    // elaboration would nearly double memory on the 1,024-module trial.
    let mut imports = Vec::new();
    for item in ast.items {
        if let Item::Use(u) = item {
            let [dep] = u.path.as_slice() else {
                return Err(format!("{name}.lsrk: expected sibling K imports"));
            };
            if !compact::module_name(dep) {
                return Err(format!("{name}.lsrk: invalid dependency {dep}"));
            }
            imports.push((dep.clone(), u.symbols, u.span));
        }
    }
    Ok(Source { beam, map, imports })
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
    discover(base, queue, parallelism(), Linkage::PerModule, roots)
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
    discover(base, queue, workers, Linkage::Flat, &BTreeMap::new())
}

fn discover(
    base: &Path,
    mut queue: Vec<(String, String)>,
    workers: usize,
    linkage: Linkage,
    roots: &BTreeMap<String, String>,
) -> Result<ProgramIr, String> {
    let base = base
        .canonicalize()
        .map_err(|e| format!("{}: {e}", base.display()))?;
    let mut sources = BTreeMap::new();
    let mut maps = BTreeMap::new();
    let mut imports = BTreeMap::new();
    let mut seen = BTreeSet::new();
    // A wide entry may import many siblings that in turn share providers.
    // Read each reachable source once. Defer reporting errors until the
    // DFS below picks the original importing file, line and error order.
    let mut ready = BTreeMap::new();
    if workers > 1 {
        let mut next: BTreeSet<_> = queue.iter().map(|(name, _)| name.clone()).collect();
        while !next.is_empty() {
            let wave: Vec<_> = std::mem::take(&mut next).into_iter().collect();
            let files = map_ready(&wave, workers, |name| read_source(&base, name, roots));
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
            .unwrap_or_else(|| read_source(&base, &name, roots))
            .map_err(|e| format!("{via}{e}"))?;
        for (dep, _, span) in &file.imports {
            let line = file.map.origin(*span).map_or(0, |o| o.line);
            queue.push((dep.clone(), format!("{name}.lsrk: K line {line}: ")));
        }
        imports.insert(name.clone(), file.imports);
        maps.insert(name.clone(), file.map);
        sources.insert(name, file.beam);
    }
    let mut program = crate::module_graph::elaborate_sources(&sources, maps, imports, workers);
    check_names(&mut program, linkage);
    Ok(program)
}

// No nominal type IDs can leak across modules or be accidentally rebound
// by spelling. An @export_abi function need not be public to K.
/// Provide the same public surface to an entry with script imports as to
/// a native K caller. Never turn private ABI exports into imported names.
pub fn k_interface(module: &IrModule) -> ModuleInterface {
    let mut iface = crate::extract_interface(module);
    restrict_interface(&mut iface, module);
    iface
}

fn restrict_interface(iface: &mut ModuleInterface, module: &IrModule) {
    iface.records.clear();
    iface.sums.clear();
    iface.consts.clear();
    iface.functions.retain(|name, f| {
        module
            .functions
            .iter()
            .any(|def| def.is_pub && &def.name == name)
            && matches!(f.ret_ty, Ty::Scalar(_))
            && f.params.iter().all(|(_, _, ty, project)| {
                !project && matches!(ty, Ty::Scalar(_) | Ty::Slice { .. })
            })
    });
}

fn check_names(program: &mut ProgramIr, linkage: Linkage) {
    let mut exports = BTreeMap::new();
    for m in &mut program.modules {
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
