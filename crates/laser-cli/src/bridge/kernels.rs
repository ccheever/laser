//! @ref LLP 0034.002#native-dependencies-of-script-kernels — a module can
//! have native callers, a script facade, or both. Emit it exactly once.
use super::{
    NativeChecks, Result, Sig, check, kernel_options,
    program::{self, Scratch},
    signatures,
};
use laser_emit_c::{emit::emit_linked_kernel, try_emit_module};
use laser_ir::IrModule;
use laser_sunfish::bridge::{self, Counts, Unit};
use laser_sunfish::SunfishCache;
use std::{collections::BTreeMap, env, fs, path::Path};

pub(super) struct Root {
    pub stem: String,
    pub tag: String,
    pub api: Vec<Sig>,
    module: IrModule,
}

#[derive(Default)]
pub(super) struct Kernels {
    pub roots: Vec<Root>,
    providers: Vec<IrModule>,
}

pub(super) fn prepare(
    dir: &Path,
    stems: &[String],
    native: &[laser_syntax::compact::ImportRow<'_>],
    executable: bool,
    guard_sums: bool,
    checks: &mut NativeChecks,
) -> Result<Kernels> {
    let mut sources = BTreeMap::new();
    for stem in stems {
        let path = dir.join(format!("{stem}.lsrk"));
        let src = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        sources.insert(stem.clone(), src);
    }
    // Native imports in the entry seed the graph without adding JS authority.
    for row in native {
        let stem = row.file.strip_suffix(".lsrk").ok_or("expected K provider")?;
        if !sources.contains_key(stem) {
            let path = dir.join(row.file);
            let src = fs::read_to_string(&path)
                .map_err(|e| format!("K line {}: {}: {e}", row.line, path.display()))?;
            sources.insert(stem.to_owned(), src);
        }
    }
    if !native.is_empty() || sources
        .values()
        .any(|s| laser_syntax::compact::has_native_import(s))
    {
        if guard_sums {
            return Err("--guard-sums is outside multi-file script kernels".into());
        }
        let kernels = linked(dir, &sources, stems, executable, checks)?;
        if !native.is_empty() {
            checks.replayed_dependencies = kernels.providers.len();
        }
        return Ok(kernels);
    }

    // Preserve the single-file path, including independent roots with equal
    // public names and no Lean dependency unless they make a promise.
    let mut result = Kernels::default();
    for (i, (stem, src)) in sources.into_iter().enumerate() {
        let name = format!("{stem}.lsrk");
        let (module, api) =
            signatures::kernel_module(&src).map_err(|e| check::in_file(&name, e))?;
        checks
            .prepare(&name, &module, guard_sums)
            .map_err(|e| check::in_file(&name, e))?;
        result.roots.push(Root {
            stem,
            tag: tag(i, executable),
            module,
            api,
        });
    }
    Ok(result)
}

fn tag(i: usize, executable: bool) -> String {
    if executable {
        format!("m{i}_")
    } else {
        String::new()
    }
}

fn linked(
    dir: &Path,
    sources: &BTreeMap<String, String>,
    exposed: &[String],
    executable: bool,
    checks: &mut NativeChecks,
) -> Result<Kernels> {
    let mut program = laser_ir::load_k_kernel_graph(dir, sources)?;
    if let Some(d) = program.diagnostics.first() {
        return Err(format!("[{}] {}", d.code, d.message).into());
    }
    let mut visible = BTreeMap::new();
    for module in &mut program.modules {
        let file = format!("{}.lsrk", module.name);
        check::diagnose(module, &program.k_sources[&module.name])
            .map_err(|e| check::in_file(&file, e))?;
        let root = exposed.contains(&module.name);
        let api = signatures::graph_kernel(module, root).map_err(|e| check::in_file(&file, e))?;
        if root {
            visible.insert(module.name.clone(), api);
        }
    }
    if visible.len() != exposed.len() {
        return Err("missing or duplicate script kernel root".into());
    }

    // Replay mutates the checked copy. Emit the original with every guard
    // retained, even on unclaimed providers and their private functions.
    let bin = laser_verify::find_lean_check_bin()
        .ok_or("multi-file script kernels require laser-lean-check")?;
    let scratch = Scratch::new(&env::temp_dir())?;
    let cache = SunfishCache::open_at(
        scratch.path().to_owned(),
        laser_sunfish::DEFAULT_CACHE_CAP_BYTES,
    )?;
    let masks = cache.check_program_lean(&mut program.clone(), &bin)?;
    if masks.len() != program.modules.len() {
        return Err("incomplete proof results for script kernel graph".into());
    }
    let mut result = Kernels::default();
    for (module, mask) in program.modules.into_iter().zip(masks) {
        if let Some(api) = visible.remove(&module.name) {
            if module.functions.iter().any(|f| !f.certify.is_empty()) {
                checks.record(&format!("{}.lsrk", module.name), &module, &mask);
            }
            result.roots.push(Root {
                stem: module.name.clone(),
                tag: String::new(),
                module,
                api,
            });
        } else {
            result.providers.push(module);
        }
    }
    result.roots.sort_by(|a, b| a.stem.cmp(&b.stem));
    for (i, root) in result.roots.iter_mut().enumerate() {
        root.tag = tag(i, executable);
    }
    Ok(result)
}

impl Kernels {
    pub(super) fn provider(&self, name: &str) -> Option<&IrModule> {
        self.providers.iter().chain(self.roots.iter().map(|r| &r.module))
            .find(|m| m.name == name)
    }

    pub(super) fn prefixes(&self) -> BTreeMap<String, String> {
        let mut prefixes = BTreeMap::new();
        for root in &self.roots {
            prefixes.insert(
                root.module.name.clone(),
                format!("laser_kernel_{}", root.tag),
            );
        }
        for (i, m) in self.providers.iter().enumerate() {
            prefixes.insert(m.name.clone(), format!("laser_provider_{i}_"));
        }
        prefixes
    }

    // A provider prefix cannot be constructed by choosing a public name in
    // the untagged raw kernel. A directly imported provider gets its root tag.
    pub fn emit(
        self,
        out: &Path,
        guard_sums: bool,
        opt: &str,
        caller: Option<String>,
        cache_mixed: bool,
        prefixes: &BTreeMap<String, String>,
    ) -> Result<(Vec<Sig>, Counts)> {
        // @ref LLP 0034.002#mixed-executable-object-reuse — preserve both
        // error order (caller first) and archive order (caller last).
        let has_caller = caller.is_some();
        let mut units = Vec::new();
        let mut archive = laser_emit_c::cc_driver::native_archive(Path::new("liblaser_bridge.a"));
        archive.current_dir(out);
        let mut scratch = None;
        let mut exports = Vec::new();
        let prepared = (|| -> Result<()> {
            if let Some(c) = caller {
                units.push(Unit::new(out.join("app.o"), c.clone()));
                fs::write(out.join("app.c"), c)?;
            }
            // Only the archive survives publication. A failed C compile, archive
            // or later sealing step must not leak intermediate provider objects.
            if !self.providers.is_empty() {
                let helpers = scratch.insert(Scratch::new(&env::temp_dir())?);
                for (i, m) in self.providers.iter().enumerate() {
                    let source = emit_linked_kernel(m, prefixes)?.c_source;
                    let path = helpers.path().join(format!("provider{i}.o"));
                    units.push(Unit::new(path.clone(), source));
                    archive.arg(path);
                }
            }
            for Root {
                tag, module, api, ..
            } in self.roots
            {
                let mut bundle = if module.imported_fns.is_empty() {
                    let mut opts = kernel_options(guard_sums);
                    opts.symbol_prefix.push_str(&tag);
                    try_emit_module(&module, opts)?
                } else {
                    emit_linked_kernel(&module, prefixes)?
                };
                super::generate::check_layouts(&mut bundle.c_source, super::records::shapes(&api));
                exports.extend(api);
                if tag.is_empty() {
                    fs::write(out.join("laser_rt.h"), laser_emit_c::LASER_RT_H)?;
                    fs::write(out.join("kernel.h"), bundle.c_header)?;
                    fs::write(out.join("kernel.c"), &bundle.c_source)?;
                }
                let obj = format!("{tag}kernel.o");
                units.push(Unit::new(out.join(&obj), bundle.c_source));
                archive.arg(obj);
            }
            Ok(())
        })();
        // A later emission error cannot mask an earlier Clang failure.
        // Keep scratch live through both compilation and archiving.
        let counts = bridge::compile(units, opt, cache_mixed)?;
        prepared?;
        if has_caller {
            archive.arg("app.o");
        }
        if has_caller || !exports.is_empty() {
            program::tool(&mut archive, "ar")?;
        }
        Ok((exports, counts))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEAF: &str =
        "pub fn seed(x: u32) -> u32:\n\tfacets no_gc\n\tcertify no_alloc\n\treturn x^1\n";
    const MIDDLE: &str = "from \"leaf.lsrk\" import seed\npub fn offset(x: u32) -> u32:\n\tfacets no_gc\n\tcertify no_alloc\n\treturn seed(x:)\n";
    const ROOT: &str = "from \"middle.lsrk\" import offset\npub fn score(x: u32) -> u32:\n\tfacets no_gc\n\tcertify no_alloc\n\treturn offset(x:)\n";

    fn load(dir: &Path, roots: &[&str]) -> Result<(Kernels, String)> {
        let stems = roots.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let mut checks = NativeChecks::default();
        let kernels = prepare(dir, &stems, &[], true, false, &mut checks)?;
        Ok((kernels, checks.field()))
    }

    #[test]
    fn caller_error_precedes_a_later_missing_provider_prefix() {
        let tmp = Scratch::new(&env::temp_dir()).unwrap();
        let dir = tmp.path();
        fs::write(dir.join("leaf.lsrk"), LEAF).unwrap();
        fs::write(dir.join("middle.lsrk"), MIDDLE).unwrap();
        let (kernels, _) = load(dir, &["middle"]).unwrap();
        let err = kernels
            .emit(dir, false, "-O0", Some("#error CALLER\n".into()), false, &BTreeMap::new())
            .err()
            .unwrap();
        assert!(err.to_string().contains("CALLER"), "{err}");
        assert!(!dir.join("liblaser_bridge.a").exists());
    }

    #[test]
    fn one_closure_with_separate_facades_and_fresh_proof_of_every_provider() {
        let tmp = Scratch::new(&env::temp_dir()).unwrap();
        let dir = tmp.path();
        let put = |name: &str, src: &str| fs::write(dir.join(name), src).unwrap();
        put("unrelated.lsrk", "bad syntax");
        put("a.lsrk", ROOT);
        put("b.lsrk", &ROOT.replace("offset(x:)", "offset(x:)^7"));
        put("middle.lsrk", MIDDLE);
        put("leaf.lsrk", LEAF);
        put("middle.lsrk", &MIDDLE.replace("\tcertify no_alloc\n", ""));
        let error = load(dir, &["a", "b"]).err().unwrap().to_string();
        assert!(error.contains("score failed certify no_alloc"), "{error}");
        put("middle.lsrk", MIDDLE);
        let (kernels, claims) = load(dir, &["a", "b"]).unwrap();
        assert_eq!(kernels.providers.len(), 2);
        assert_eq!(kernels.roots.len(), 2);
        assert_eq!(kernels.roots[0].api[0].name, "score");
        assert_eq!(kernels.roots[1].api[0].name, "score");
        assert_eq!(claims.matches("\"symbol\":\"score\"").count(), 2);
        assert!(!claims.contains("seed") && !claims.contains("offset"));
        let (kernels, claims) = load(dir, &["a", "b", "leaf"]).unwrap();
        assert_eq!(kernels.providers.len(), 1);
        assert_eq!(kernels.roots.len(), 3);
        assert_eq!(claims.matches("\"symbol\":\"seed\"").count(), 1);
        // A public function with a native-only type needs a wire signature
        // only when its own module becomes a script root.
        put(
            "leaf.lsrk",
            &format!("{LEAF}\npub fn large(x: u64) -> u64:\n\tfacets no_gc\n\treturn x\n"),
        );
        load(dir, &["a"]).unwrap();
        assert!(load(dir, &["a", "leaf"]).is_err());

        for (source, reason) in [
            (
                format!("{LEAF}\nfn unused(x: u32) -> u32:\n\treturn x\n"),
                "no_gc",
            ),
            (
                format!(
                    "{LEAF}\nfn bad(x: u32) -> u32:\n\tfacets no_gc\n\tcertify no_alloc\n\tvar buf: Arena[u32]=arena_new(x)\n\treturn x\n"
                ),
                "no_alloc",
            ),
            (
                format!("from \"main.ts\" import score\n{LEAF}"),
                "cannot import scripts",
            ),
            (format!("from \"a.lsrk\" import score\n{LEAF}"), "LSR0201"),
        ] {
            put("leaf.lsrk", &source);
            let err = load(dir, &["a", "b"]).err().unwrap().to_string();
            assert!(err.contains(reason), "{reason}: {err}");
        }
        put("leaf.lsrk", LEAF);
        load(dir, &["a", "b"]).unwrap();
    }

    #[test]
    fn native_edges_reject_writable_arguments_and_reborrowed_byte_views() {
        let tmp = Scratch::new(&env::temp_dir()).unwrap();
        let dir = tmp.path();
        let source = "pub fn width(data: Slice[u8]) -> u32:\n\tfacets no_gc\n\treturn data.len\n";
        let root = "from \"leaf.lsrk\" import width\npub fn n(data: Slice[u8]) -> u32:\n\tfacets no_gc\n\treturn width(data:)\n";
        fs::write(dir.join("leaf.lsrk"), source).unwrap();
        fs::write(dir.join("root.lsrk"), root).unwrap();
        load(dir, &["root"]).unwrap();
        fs::write(
            dir.join("root.lsrk"),
            root.replace(
                "return width(data:)",
                "let view=data.tail(1)\n\treturn width(data: view)",
            ),
        )
        .unwrap();
        let msg = load(dir, &["root"]).err().unwrap().to_string();
        assert!(msg.contains("original immutable"), "{msg}");
        fs::write(dir.join("root.lsrk"), root).unwrap();
        fs::write(dir.join("leaf.lsrk"), source.replace("Slice", "MutSlice")).unwrap();
        assert!(load(dir, &["root"]).is_err());
    }
}
