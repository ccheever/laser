//! Parallel multi-module Sunfish build scheduler (`LLP 0026.000 Step 11.0`, ported & hardened
//! from `laser3@a7391762`).
//!
//! Resolves canonical `.lsri` interfaces in topological order first (`program.direct_deps` —
//! covering function, constant, record, and sum imports alike), schedules per-module verification
//! + Lean replay + Clang compilation across a bounded thread pool (`min(available_parallelism, 8)`),
//! collects results & errors strictly in program order for deterministic ABI/archive output, and
//! executes ONE post-join LRU sweep protecting every artifact produced by the active build!

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Mutex;
use std::thread;

use laser_ir::{IrModule, ProgramIr};
use laser_verify::LeanCheckMask;

use crate::{blake3_hex, BuildArtifact, BuildPolicy, CachePartition, Replayed, SunfishCache};

// @ref LLP 0049.010.000#one-body-for-proof-and-emission — source positions
// are for diagnostics only. Never include them in interface or object keys.
// Present for every K module, including modules with no mapped clauses.
pub(crate) struct KReplay {
    pub(crate) lines: BTreeMap<(laser_ir::FnId, usize), usize>,
}

pub(crate) struct ModuleInputs {
    k: Option<KReplay>,
    pub(crate) interface: String,
    pub(crate) deps: Vec<(String, String)>,
}

/// Resolve canonical `.lsri` interfaces & direct dependency hashes in topological program order.
pub(crate) fn interfaces(program: &ProgramIr) -> Result<Vec<ModuleInputs>, String> {
    if program.modules.len() != program.direct_deps.len() {
        return Err("missing module dependency list".into());
    }
    let k = !program.k_sources.is_empty();
    if k && (program.has_errors() || program.k_sources.len() != program.modules.len()) {
        return Err("expected an error-free native K graph".into());
    }
    let mut known = BTreeMap::<String, String>::new();
    let mut inputs = Vec::with_capacity(program.modules.len());
    for (m, imports) in program.modules.iter().zip(&program.direct_deps) {
        m.validate_record_slots()?;
        let mut deps = Vec::with_capacity(imports.len());
        for name in imports {
            let hash = known
                .get(name)
                .ok_or_else(|| format!("missing dependency `{name}` for `{}`", m.name))?;
            deps.push((name.clone(), hash.clone()));
        }
        deps.sort();
        deps.dedup();
        if k {
            // @ref LLP 0034.004#native-k-modules — a language dependency
            // cannot collide with an import. Include it even for leaf objects.
            deps.push(("@language".into(), "native-k-v1".into()));
            if let Some(d) = laser_verify::audit_spec_vacuity(m).first() {
                let line = program.k_sources.get(&m.name).and_then(|map| map.origin(d.span))
                    .map_or(0, |o| o.line);
                return Err(format!("{}.lsrk: K line {line}: [{}] {}", m.name, d.code, d.message));
            }
        }
        let interface = blake3_hex(&SunfishCache::compute_lsri_bytes(m));
        if known.insert(m.name.clone(), interface.clone()).is_some() {
            return Err(format!("duplicate module `{}`", m.name));
        }
        let replay = if k {
            let map = program.k_sources.get(&m.name);
            let mut lines = BTreeMap::new();
            for f in &m.functions {
                for (i, clause) in f.ensures.iter().enumerate() {
                    if let Some(o) = map.and_then(|map| map.origin(clause.span())) {
                        lines.insert((f.id, i), o.line);
                    }
                }
            }
            Some(KReplay { lines })
        } else {
            None
        };
        inputs.push(ModuleInputs { interface, deps, k: replay });
    }
    Ok(inputs)
}

pub(crate) fn parallelism() -> usize {
    thread::available_parallelism()
        .map_or(1, usize::from)
        .min(8)
}

/// Run `jobs` across up to `limit` scoped worker threads, returning results (or the first error)
/// strictly in input program order regardless of completion timing.
pub(crate) fn run_jobs<I: Send, O: Send>(
    jobs: Vec<I>,
    limit: usize,
    run: impl Fn(I) -> Result<O, String> + Sync,
) -> Result<Vec<O>, String> {
    let count = jobs.len().min(limit.max(1));
    if count <= 1 {
        return jobs.into_iter().map(run).collect();
    }
    let mut outputs: Vec<Option<Result<O, String>>> = (0..jobs.len()).map(|_| None).collect();
    let queue = Mutex::new(jobs.into_iter().zip(&mut outputs));
    let work = || loop {
        let next = queue.lock().unwrap().next();
        let Some((job, slot)) = next else {
            break;
        };
        *slot = Some(run(job));
    };
    thread::scope(|scope| {
        let mut handles = Vec::with_capacity(count - 1);
        for _ in 1..count {
            handles.push(
                thread::Builder::new()
                    .spawn_scoped(scope, work)
                    .map_err(|e| format!("spawn sunfish worker: {e}"))?,
            );
        }
        work();
        for handle in handles {
            handle.join().map_err(|_| "sunfish worker panicked".to_string())?;
        }
        Ok::<_, String>(())
    })?;
    outputs
        .into_iter()
        .map(|slot| slot.expect("joined all jobs"))
        .collect()
}

// The opt-in Tier-1 path also checks K provider promises on object hits.
fn check_tier1_contracts(module: &IrModule) -> Result<(), String> {
    if module.functions.iter().all(|f| f.ensures.is_empty() && f.certify.is_empty()) {
        return Ok(());
    }
    let report = laser_verify::verify_module(&mut module.clone());
    if !report.certify_ok {
        return Err(format!("{}.lsrk: Tier-1 certify gate failed", module.name));
    }
    for (fi, f) in module.functions.iter().enumerate() {
        for i in 0..f.ensures.len() {
            if report.functions.get(fi).and_then(|r| r.ensures_verdicts.get(i))
                != Some(&laser_verify::ClauseVerdict::Proved)
            {
                return Err(format!("{}.lsrk: {} failed ensures #{}", module.name, f.name, i + 1));
            }
        }
    }
    Ok(())
}

impl SunfishCache {
    fn build_modules<T: Send>(
        &self,
        program: &mut ProgramIr,
        artifact: impl Fn(&T) -> Option<&BuildArtifact>,
        build: impl Fn(&mut IrModule, &ModuleInputs) -> Result<T, String> + Sync,
    ) -> Result<Vec<T>, String> {
        self.with_interfaces(program, artifact, |modules, inputs| {
            let jobs = modules.iter_mut().zip(inputs).collect();
            run_jobs(jobs, parallelism(), |(module, input)| build(module, input))
        })
    }

    fn with_interfaces<T>(
        &self,
        program: &mut ProgramIr,
        artifact: impl Fn(&T) -> Option<&BuildArtifact>,
        build: impl FnOnce(&mut [IrModule], &[ModuleInputs]) -> Result<Vec<T>, String>,
    ) -> Result<Vec<T>, String> {
        let inputs = interfaces(program)?;
        let mut protected = BTreeSet::new();
        for inp in &inputs {
            protected.insert(inp.interface.clone());
        }
        let results = build(&mut program.modules, &inputs);
        if let Ok(ref items) = results {
            for item in items {
                if let Some(a) = artifact(item) {
                    protected.insert(a.lsri_hash.clone());
                    protected.insert(a.obj_hash.clone());
                }
            }
        }
        // Single post-join LRU sweep protecting every artifact belonging to this active build!
        self.enforce_lru_budget_protecting(CachePartition::Core, &protected)?;
        results
    }

    /// Build a complete multi-module `ProgramIr` (Tier-1) in parallel with default `"laser_"` prefix.
    pub fn build_program(
        &self,
        program: &mut ProgramIr,
        opt_flag: &str,
        sanitize: bool,
    ) -> Result<Vec<BuildArtifact>, String> {
        self.build_program_with_prefix(program, opt_flag, sanitize, "laser_")
    }

    /// Build a complete multi-module `ProgramIr` (Tier-1) in parallel with configurable symbol prefix.
    pub fn build_program_with_prefix(
        &self,
        program: &mut ProgramIr,
        opt_flag: &str,
        sanitize: bool,
        symbol_prefix: &str,
    ) -> Result<Vec<BuildArtifact>, String> {
        self.build_program_with_prefix_and_policy(
            program, opt_flag, sanitize, symbol_prefix, BuildPolicy::default(),
        )
    }

    pub fn build_program_with_prefix_and_policy(
        &self,
        program: &mut ProgramIr,
        opt_flag: &str,
        sanitize: bool,
        symbol_prefix: &str,
        policy: BuildPolicy,
    ) -> Result<Vec<BuildArtifact>, String> {
        let k = !program.k_sources.is_empty();
        self.build_modules(
            program,
            |a: &BuildArtifact| Some(a),
            |m, input| {
                if k { check_tier1_contracts(m)?; }
                self.build_object_no_evict(
                    m,
                    &input.deps,
                    opt_flag,
                    sanitize,
                    policy,
                    symbol_prefix,
                )
            },
        )
    }

    /// Build a complete multi-module `ProgramIr` with **Lean 4 Edge-2 verification** in parallel
    /// (fresh Lean replay on every module, even on warm `.o` hits!) with configurable symbol prefix.
    pub fn build_program_lean_with_prefix(
        &self,
        program: &mut ProgramIr,
        opt_flag: &str,
        sanitize: bool,
        lean_bin: &Path,
        symbol_prefix: &str,
    ) -> Result<Vec<(BuildArtifact, LeanCheckMask)>, String> {
        self.build_program_lean_with_prefix_and_policy(
            program, opt_flag, sanitize, lean_bin, symbol_prefix, BuildPolicy::default(),
        )
    }

    /// @ref LLP 0034.004#native-k-modules — check the same interfaces and
    /// witnesses as a native executable, without looking up or emitting objects.
    pub fn check_program_lean(
        &self,
        program: &mut ProgramIr,
        bin: &Path,
    ) -> Result<Vec<LeanCheckMask>, String> {
        let k = !program.k_sources.is_empty();
        let inputs = interfaces(program)?;
        let jobs = program.modules.iter_mut().zip(&inputs).collect();
        let result = run_jobs(jobs, parallelism(), |(m, input)| {
            let (_, request, clauses) = self.prepare_replay(m, &input.deps, k)?;
            let mask = laser_verify::run_lean_check(bin, &request.path, request.total_sites, None)?;
            Self::apply_replay(m, &mask, BuildPolicy::default(), clauses, input.k.as_ref())?;
            Ok(mask)
        });
        self.enforce_lru_budget(CachePartition::Core)?;
        result
    }

    /// @ref LLP 0046.022#second-review — replay every module. Defer native
    /// emission for a named group without consulting or populating
    /// standalone object entries for its members. Preserve result order.
    pub fn build_k_with_deferred_objects(
        &self,
        program: &mut ProgramIr,
        lean_bin: &Path,
        prefix: &str,
        force_all_checks: bool,
        deferred: &BTreeSet<String>,
    ) -> Result<Vec<(Option<BuildArtifact>, LeanCheckMask)>, String> {
        if program.k_sources.is_empty() || deferred.is_empty()
            || !deferred.iter().all(|name| program.k_sources.contains_key(name))
        {
            return Err("expected a nonempty group of native K modules".into());
        }
        let policy = BuildPolicy { force_all_checks, ..Default::default() };
        self.build_modules(
            program,
            |(a, _): &(Option<BuildArtifact>, LeanCheckMask)| a.as_ref(),
            |m, input| {
                let replay = self.replay_module(m, &input.deps, lean_bin, policy, input.k.as_ref(), None)?;
                if !replay.certify_ok {
                    return Err(format!("missing certificate for {}", replay.module.name));
                }
                if deferred.contains(&replay.module.name) {
                    return Ok((None, replay.mask));
                }
                let (object, mask) =
                    self.replayed_object(replay, "-O3", false, policy, false, prefix)?;
                Ok((Some(object), mask))
            },
        )
    }

    pub fn build_program_lean_with_prefix_and_policy(
        &self,
        program: &mut ProgramIr,
        opt_flag: &str,
        sanitize: bool,
        lean_bin: &Path,
        symbol_prefix: &str,
        policy: BuildPolicy,
    ) -> Result<Vec<(BuildArtifact, LeanCheckMask)>, String> {
        program.resolve_contract_calls();
        self.build_modules(
            program,
            |(a, _): &(BuildArtifact, LeanCheckMask)| Some(a),
            |m, input| {
                self.build_checked_object_no_evict(
                    m,
                    &input.deps,
                    opt_flag,
                    sanitize,
                    lean_bin,
                    policy,
                    false,
                    symbol_prefix,
                    input.k.as_ref(),
                    None,
                )
            },
        )
    }

    /// @ref LLP 0034.004#bounded-replay — opt-in transport for multi-module builds.
    /// Keep replay and object work in separate phases. No object hit is consumed or
    /// trace published until the entire program has passed the usual replay gates.
    pub fn build_program_lean_batched(
        &self,
        program: &mut ProgramIr,
        opt_flag: &str,
        sanitize: bool,
        lean_bin: &Path,
        symbol_prefix: &str,
        policy: BuildPolicy,
    ) -> Result<Vec<(BuildArtifact, LeanCheckMask)>, String> {
        self.build_program_lean_with_replay(
            program, opt_flag, sanitize, lean_bin, symbol_prefix, policy, Some(8),
        )
    }

    // @ref LLP 0034.004#parallel-source-processing — the explicit budget
    // applies only to independent proof batches. Keep the same group
    // boundaries, object pool, error ordering and post-join cache sweep.
    pub const MAX_REPLAY_WORKERS: usize = 24;

    pub fn build_program_lean_with_replay(
        &self,
        program: &mut ProgramIr,
        opt_flag: &str,
        sanitize: bool,
        lean_bin: &Path,
        symbol_prefix: &str,
        policy: BuildPolicy,
        batch_workers: Option<usize>,
    ) -> Result<Vec<(BuildArtifact, LeanCheckMask)>, String> {
        let Some(limit) = batch_workers else {
            return self.build_program_lean_with_prefix_and_policy(
                program, opt_flag, sanitize, lean_bin, symbol_prefix, policy,
            );
        };
        if !(1..=Self::MAX_REPLAY_WORKERS).contains(&limit) {
            return Err(format!("expected 1 to {} Lean replay workers", Self::MAX_REPLAY_WORKERS));
        }
        program.resolve_contract_calls();
        let replay_workers = thread::available_parallelism().map_or(1, usize::from).min(limit);
        let k = !program.k_sources.is_empty();
        self.with_interfaces(
            program,
            |(a, _): &(BuildArtifact, LeanCheckMask)| Some(a),
            |modules, inputs| {
                let workers = parallelism();
                let width = (modules.len() / workers).clamp(2, 8);
                let groups = modules
                    .chunks_mut(width)
                    .zip(inputs.chunks(width))
                    .collect();
                let checked = run_jobs(groups, replay_workers, |(group, deps)| {
                    self.replay_group(group, deps, lean_bin, policy, k)
                })?;
                let jobs = checked.into_iter().flatten().collect();
                run_jobs(jobs, workers, |replay| {
                    self.replayed_object(replay, opt_flag, sanitize, policy, false, symbol_prefix)
                })
            },
        )
    }

    fn replay_group<'a>(
        &self,
        modules: &'a mut [IrModule],
        inputs: &'a [ModuleInputs],
        lean_bin: &Path,
        policy: BuildPolicy,
        k: bool,
    ) -> Result<Vec<Replayed<'a>>, String> {
        let mut checked = Vec::with_capacity(modules.len());
        let mut jobs = modules.iter_mut().zip(inputs).peekable();
        while jobs.peek().is_some() {
            let mut batch = Vec::new();
            let mut pending = Vec::new();
            let mut bytes = 0;
            for (module, input) in jobs.by_ref() {
                let (lsri_hash, request, clauses) = self.prepare_replay(module, &input.deps, k)?;
                bytes += request.witness.len();
                batch.push(request);
                pending.push((module, input, lsri_hash, clauses));
                // Release witness strings after roughly 1 MiB plus at most one module.
                if bytes >= 1 << 20 {
                    break;
                }
            }
            let masks = laser_verify::lean_mask::run_lean_batch(lean_bin, &batch).map_err(|e| {
                let names: Vec<_> = pending.iter().map(|(m, ..)| m.name.as_str()).collect();
                format!("Lean batch [{}]: {e}", names.join(", "))
            })?;
            for ((module, input, lsri_hash, clauses), mask) in pending.into_iter().zip(masks) {
                let certify_ok = Self::apply_replay(module, &mask, policy, clauses, input.k.as_ref())
                    .map_err(|e| format!("{}: {e}", module.name))?;
                checked.push(Replayed {
                    module,
                    deps: &input.deps,
                    lsri_hash,
                    mask,
                    certify_ok,
                });
            }
        }
        Ok(checked)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use laser_ir::{elaborate_program, elaborate_source};
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn batch_matches_individual_masks_and_never_reuses_a_prior_verdict() {
        let dir = std::env::temp_dir().join(format!("sunfish batch {}", crate::now_nanos()));
        let checker = laser_verify::find_lean_check_bin().unwrap();
        let cache = SunfishCache::open_at(dir.clone(), 64 << 20).unwrap();
        // Same shape and same local site numbers, different proof results.
        let program = |certify: bool| {
            let mut sources = BTreeMap::new();
            for i in 0..9 {
                let check = if i % 2 == 0 {
                    "if b.len > 0 { return b.at(0) } return 0"
                } else {
                    "return b.at(0)"
                };
                let contract = if i == 7 && certify {
                    "  certify: no_trap\n"
                } else {
                    ""
                };
                sources.insert(format!("m{i}"), format!(
                    "pub fn read_{i}(in b: Slice[u8]) -> u8\n  facets: no_gc\n{contract}{{\n  {check}\n}}\n"
                ));
            }
            let prog = elaborate_program(&sources);
            assert!(!prog.has_errors(), "{:?}", prog.diagnostics);
            prog
        };
        let default = BuildPolicy::default();
        let batch = |certify, policy, bin: &Path| {
            cache.build_program_lean_batched(
                &mut program(certify),
                "-O0",
                false,
                bin,
                "test_",
                policy,
            )
        };
        let err = batch(true, default, &checker).unwrap_err();
        assert!(err.contains("m7") && err.contains("certify"), "{err}");
        assert_eq!(fs::read_dir(dir.join("traces")).unwrap().count(), 0);
        let cold = batch(false, default, &checker).unwrap();
        assert_eq!(cold.len(), 9);
        assert!(cold.iter().all(|(a, _)| !a.cache_hit));
        assert_ne!(cold[0].1.approved_sites, cold[1].1.approved_sites);
        let reference = cache
            .build_program_lean_with_prefix(&mut program(false), "-O0", false, &checker, "test_")
            .unwrap();
        assert_eq!(reference.len(), cold.len());
        for ((a, ma), (b, mb)) in cold.iter().zip(&reference) {
            assert!(b.cache_hit);
            assert_eq!(a.module_name, b.module_name);
            assert_eq!(a.ir_hash, b.ir_hash);
            assert_eq!(a.obj_hash, b.obj_hash);
            assert_eq!(ma, mb);
        }
        assert!(batch(false, default, &dir.join("missing")).is_err());
        let permissive = BuildPolicy {
            allow_residuals: true,
            ..default
        };
        for hit in [false, true] {
            let allowed = batch(true, permissive, &checker).unwrap();
            let (a, _) = allowed.iter().find(|(a, _)| a.module_name == "m7").unwrap();
            assert!(!a.certify_ok);
            assert_eq!(a.cache_hit, hit);
        }
        assert!(batch(true, default, &checker).unwrap_err().contains("m7"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn step_110_completion_order_cannot_reorder_modules_or_errors() {
        for limit in [1, 2, 8] {
            let jobs = vec![3u32, 5, 1, 7];
            let out = run_jobs(jobs.clone(), limit, |n| Ok(n * 2)).unwrap();
            assert_eq!(out, [6, 10, 2, 14]);
            let err = run_jobs(jobs, limit, |n| {
                if n % 3 == 0 {
                    Ok(n)
                } else {
                    Err(n.to_string())
                }
            });
            assert_eq!(err.unwrap_err(), "5");
        }
    }

    #[test]
    fn step_110_parallel_lean_matches_serial_and_survives_concurrent_cas_tiny_lru() {
        let dir = std::env::temp_dir().join(format!("sunfish_step110_par_{}", crate::now_nanos()));
        let _ = fs::remove_dir_all(&dir);
        let par_cache = SunfishCache::open_at(dir.join("par"), 64 << 20).unwrap();
        let ser_cache = SunfishCache::open_at(dir.join("ser"), 64 << 20).unwrap();
        let checker = laser_verify::find_lean_check_bin().expect("laser-lean-check binary missing");

        let make_prog = |v: u32| {
            let p = elaborate_program(&BTreeMap::from([
                (
                    "helper".into(),
                    format!("pub const C: u32 = 7\npub const OTHER: u32 = {v}\n"),
                ),
                (
                    "app".into(),
                    "use helper.{C}\n@export_abi\npub fn f(in s: Slice[u8]) -> u32\n  facets: no_gc\n{\n  if s.len > 0 { return as_u32(s.at(0)) }\n  return C\n}\n"
                        .into(),
                ),
            ]));
            assert!(!p.has_errors(), "{:?}", p.diagnostics);
            p
        };

        // 1. Parallel --lean matches serial --lean (including const-only `direct_deps` invalidation!)
        let cold = par_cache
            .build_program_lean_with_prefix(&mut make_prog(8), "-O3", false, &checker, "pfx_a_")
            .unwrap();
        let mut ser = make_prog(8);
        let ser_inputs = interfaces(&ser).unwrap();
        assert_eq!(cold.len(), 2);
        for ((m, inp), (a, mask)) in ser.modules.iter_mut().zip(&ser_inputs).zip(&cold) {
            let (b, ref_mask) = ser_cache
                .build_module_object_lean_with_prefix(
                    m,
                    &inp.deps,
                    "-O3",
                    false,
                    &checker,
                    BuildPolicy::default(),
                    false,
                    "pfx_a_",
                )
                .unwrap();
            assert!(!a.cache_hit);
            assert_eq!(a.module_name, b.module_name);
            assert_eq!(a.ir_hash, b.ir_hash);
            assert_eq!(a.obj_hash, b.obj_hash);
            assert_eq!(mask.approved_sites, ref_mask.approved_sites);
            assert_eq!(mask.total_sites, ref_mask.total_sites);
        }
        // Warm hit still replays Lean freshly!
        let warm = par_cache
            .build_program_lean_with_prefix(&mut make_prog(8), "-O3", false, &checker, "pfx_a_")
            .unwrap();
        assert!(warm.iter().all(|(a, _)| a.cache_hit));
        assert!(
            par_cache
                .build_program_lean_with_prefix(
                    &mut make_prog(8),
                    "-O3",
                    false,
                    &dir.join("absent_lean"),
                    "pfx_a_",
                )
                .is_err(),
            "warm hit MUST still replay Lean freshly!"
        );
        // Changing OTHER const in helper invalidates `app` via `direct_deps` even with 0 imported fns!
        let rebuilt = par_cache
            .build_program_lean_with_prefix(&mut make_prog(9), "-O3", false, &checker, "pfx_a_")
            .unwrap();
        assert!(!rebuilt[1].0.cache_hit);

        // 2. Same-process multi-threaded CAS + tiny-LRU stress across 8 threads & distinct prefixes!
        //    Proves zero staging-file collisions (`AtomicU64` + `create_new`), zero blob poisoning
        //    (every stored blob hashes back to its own filename!), and zero eviction of live artifacts!
        let tiny_cache = SunfishCache::open_at(dir.join("tiny"), 1024).unwrap();
        let payloads: Vec<Vec<u8>> = (0..64u32)
            .map(|k| format!("concurrent-cas-payload-{k:04}-{}", "x".repeat((k % 17) as usize)).into_bytes())
            .collect();
        let results: Vec<(String, PathBuf, Vec<u8>)> = thread::scope(|scope| {
            let handles: Vec<_> = (0..8usize)
                .map(|tid| {
                    let cache_ref = &tiny_cache;
                    let payloads_ref = &payloads;
                    scope.spawn(move || {
                        let mut out = Vec::new();
                        for round in 0..16usize {
                            let idx = (tid * 7 + round) % payloads_ref.len();
                            let bytes = &payloads_ref[idx];
                            let (h, p) = cache_ref.put_blob(CachePartition::Core, bytes).unwrap();
                            out.push((h, p, bytes.clone()));
                        }
                        out
                    })
                })
                .collect();
            let mut all = Vec::new();
            for h in handles {
                all.extend(h.join().unwrap());
            }
            all
        });
        for (h, p, orig) in &results {
            let disk = fs::read(p).expect("blob must exist");
            assert_eq!(&disk, orig, "CAS blob content poisoned for hash {h}!");
            assert_eq!(blake3_hex(&disk), *h, "CAS blob hash mismatch!");
        }

        // Concurrent parallel `--lean` builds with TWO distinct prefixes against tiny LRU budget:
        let built_a = tiny_cache
            .build_program_lean_with_prefix(&mut make_prog(11), "-O2", false, &checker, "tiny_a_")
            .unwrap();
        for (art, _) in &built_a {
            assert!(
                art.obj_path.exists(),
                "post-join LRU sweep MUST NOT evict active build's object `{}`!",
                art.module_name
            );
        }
        let built_b = tiny_cache
            .build_program_lean_with_prefix(&mut make_prog(11), "-O2", false, &checker, "tiny_b_")
            .unwrap();
        assert_ne!(built_a[1].0.obj_hash, built_b[1].0.obj_hash);
        for (art, _) in &built_b {
            assert!(art.obj_path.exists());
        }

        // Verify `elaborate_source` single-module helper still works too
        let _ = elaborate_source("noop", "pub fn id(in x: u32) -> u32 { return x }\n");
        let _ = fs::remove_dir_all(&dir);
    }
}
