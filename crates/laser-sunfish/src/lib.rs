//! Sunfish Phase-1 machine-wide content-addressed build cache (`LLP 0011.000 §7`, `LLP 0013.005`).
//!
//! Architecture (*Build Systems à la Carte*, CloudBuild cell + local VT fast-path):
//! - Decouples `ModuleInterface(M)` (`.lsri`, `< 10 ms`, no Clang) from `ModuleObj(M)` (`.o`)
//!   for true **early cutoff** across private body / comment / formatting edits.
//! - Alpha-normalizes `TypedIR` with spans stripped and callees keyed strictly by
//!   `(canonical_mod_path, sym, callee_lsri_hash)` — immune to Blood's `GAP-11` DefId bug!
//! - Stores read-only (`0444`) atomic-renamed blobs under `$LASER_CACHE_DIR` (default
//!   `~/.cache/laser/sunfish`) partitioned into `blobs/core` and `blobs/lto` with hard
//!   bounded-LRU disk eviction (`2 GiB` default).
//! - Shallow materialization: hardlinks/copies only final target outputs into `<worktree>/out/`.
//!
//! @ref LLP 0011.000#7-sunfish-build-cache-contract-phase-1-ready — Sunfish Phase 1
//! @ref LLP 0013.005#3-production-pitfalls--sunfish-defenses-7475-8389--blood-gap-11 — GAP-11 defense

pub mod blake3;
pub mod bridge;
mod ir_hash;
mod object_work;
mod program;

use crate::ir_hash::{hash_aggregates, hash_pure_canonical, hash_stmt_canonical};

include!(concat!(env!("OUT_DIR"), "/compiler_fingerprint.rs"));

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use laser_emit_c::{
    c_param_passing, compile_c_to_object, emit_c_source_only, EmitOptions,
};
use laser_ir::*;
use laser_verify::{lean_mask::LeanInput, verify_module, LeanCheckMask, WitnessDiagTable};

pub use blake3::{blake3_hash, blake3_hex};

pub const DEFAULT_CACHE_CAP_BYTES: u64 = 2 * 1024 * 1024 * 1024; // 2 GiB machine-wide

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum CachePartition {
    Core,
    Lto,
}

#[derive(Clone, Debug)]
pub struct BuildArtifact {
    pub module_name: String,
    pub lsri_hash: String,
    pub ir_hash: String,
    pub obj_hash: String,
    pub obj_path: PathBuf,
    pub cache_hit: bool,
    pub checks_elided: u32,
    pub checks_emitted: u32,
    pub certify_ok: bool,
    pub residuals: u32,
}

#[derive(Copy, Clone, Debug, Default)]
pub struct BuildPolicy {
    /// When `false` (default), functions declaring `certify: bounds_eliminated`, `certify: no_trap`,
    /// or `certify: no_alloc` MUST pass their obligation-specific checks on BOTH cold and warm runs!
    pub allow_residuals: bool,
    /// Retain every runtime check, independently of sanitizer instrumentation.
    pub force_all_checks: bool,
}

// Keep the fresh verdict with the exact module it authorized until the object lookup.
struct Replayed<'a> {
    module: &'a IrModule,
    deps: &'a [(String, String)],
    lsri_hash: String,
    mask: LeanCheckMask,
    certify_ok: bool,
}

/// Single Clang identity probe (`clang -v -print-resource-dir`) avoiding duplicate forks
/// (`LLP 0025.000 Step 10.0`, ported from `laser3@8d9a9a86`).
fn clang_identity() -> (String, String) {
    if let Ok(out) = Command::new("clang")
        .args(["-v", "-print-resource-dir"])
        .output()
    {
        let version = String::from_utf8_lossy(&out.stderr);
        let root = String::from_utf8_lossy(&out.stdout);
        if out.status.success() && version.contains("clang version") && !root.trim().is_empty() {
            return (version.into_owned(), root.trim().to_owned());
        }
    }
    let probe = |flag: &str| {
        Command::new("clang")
            .arg(flag)
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
            .unwrap_or_default()
    };
    (probe("--version"), probe("-print-resource-dir"))
}

/// Compute runtime Clang + resource-dir + system libc header fingerprint once per process
/// (`LLP 0015.002 §1`: prevents stale `.o` reuse across Clang/sysroot/libc header upgrades!).
pub fn detect_toolchain_fingerprint() -> &'static str {
    static FP: OnceLock<String> = OnceLock::new();
    FP.get_or_init(|| {
        let (version, rdir) = clang_identity();
        let mut buf = format!("clang-tc:v2\n{version}\nresource-dir:{rdir}\n");
        let mut add_hdr = |path: &Path| {
            if let Ok(md) = fs::metadata(path) {
                let mtime = md
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                let _ = writeln!(buf, "{}:{}:{mtime}", path.display(), md.len());
            }
        };
        if !rdir.is_empty() {
            add_hdr(&Path::new(&rdir).join("include/stdint.h"));
        }
        for hdr in ["/usr/include/stdint.h", "/usr/include/stdlib.h", "/usr/include/string.h"] {
            add_hdr(Path::new(hdr));
        }
        blake3_hex(buf.as_bytes())
    })
}

/// Hash every file under `dir` recursively (sorted relative paths + exact contents), matching
/// `build.rs` — exported for unit tests verifying non-`.rs` file changes invalidate fingerprints!
pub fn hash_source_tree(dir: &Path) -> String {
    fn walk(root: &Path, d: &Path, out: &mut Vec<(String, PathBuf)>) {
        let Ok(rd) = fs::read_dir(d) else { return };
        let mut ents: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        ents.sort();
        for p in ents {
            if p.is_dir() {
                walk(root, &p, out);
            } else if p.is_file() {
                let rel = p
                    .strip_prefix(root)
                    .unwrap_or(&p)
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, p));
            }
        }
    }
    let mut files = Vec::new();
    walk(dir, dir, &mut files);
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let mut payload = Vec::new();
    payload.extend_from_slice(b"sunfish:tree:v1\n");
    for (rel, path) in files {
        let bytes = fs::read(&path).unwrap_or_default();
        payload.extend_from_slice(rel.as_bytes());
        payload.push(0);
        payload.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
        payload.extend_from_slice(&bytes);
        payload.push(b'\n');
    }
    blake3_hex(&payload)
}

// @ref LLP 0041#counted-loop-expressions — the driver owns source
// coordinates. A formatter sees only validated failures, after replay.
pub type FailureReport<'a> =
    dyn Fn(&IrModule, &[laser_verify::contracts::CertificationFailure]) -> String + 'a;

pub struct SunfishCache {
    pub root: PathBuf,
    pub max_core_bytes: u64,
    pub max_lto_bytes: u64,
    pub compiler_ver: String,
}

impl SunfishCache {
    pub fn open_default() -> Result<Self, String> {
        let root = std::env::var("LASER_CACHE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
                PathBuf::from(home).join(".cache/laser/sunfish")
            });
        Self::open_at(root, DEFAULT_CACHE_CAP_BYTES)
    }

    pub fn open_at(root: PathBuf, max_core_bytes: u64) -> Result<Self, String> {
        for sub in ["blobs/core", "blobs/lto", "traces", "tmp"] {
            fs::create_dir_all(root.join(sub))
                .map_err(|e| format!("failed to initialize Sunfish dir {sub}: {e}"))?;
        }
        let tc = detect_toolchain_fingerprint();
        let compiler_ver = blake3_hex(
            format!("laserc-v2|src={COMPILER_SRC_FINGERPRINT}|tc={tc}").as_bytes(),
        );
        Ok(Self {
            root,
            max_core_bytes,
            max_lto_bytes: max_core_bytes / 2,
            compiler_ver,
        })
    }

    fn blob_path(&self, part: CachePartition, hash: &str) -> PathBuf {
        let dir = match part {
            CachePartition::Core => "blobs/core",
            CachePartition::Lto => "blobs/lto",
        };
        let shard = &hash[..2.min(hash.len())];
        self.root.join(dir).join(shard).join(hash)
    }

    fn trace_path(&self, key_hash: &str) -> PathBuf {
        self.root.join("traces").join(format!("{key_hash}.trace"))
    }

    /// Generate a collision-free staging path under `tmp/` using a monotonic atomic counter
    /// (`LLP 0026.000 Step 11.0`: eliminates same-tick multi-threaded temp filename collisions!).
    fn staging_path(&self, kind: &str, ext: &str) -> PathBuf {
        static NEXT_SEQ: AtomicU64 = AtomicU64::new(0);
        let pid = std::process::id();
        let ts = now_nanos();
        let seq = NEXT_SEQ.fetch_add(1, Ordering::Relaxed);
        self.root.join("tmp").join(format!("{kind}-{pid}-{ts}-{seq}{ext}"))
    }

    /// Exclusively create (`create_new`) and write `bytes` into a fresh staging file, retrying on
    /// `AlreadyExists` so concurrent threads/processes can NEVER overwrite each other's temp file!
    fn write_staging_exclusive(&self, kind: &str, ext: &str, bytes: &[u8]) -> Result<PathBuf, String> {
        for _ in 0..16 {
            let tmp = self.staging_path(kind, ext);
            match OpenOptions::new().write(true).create_new(true).open(&tmp) {
                Ok(mut f) => {
                    f.write_all(bytes)
                        .map_err(|e| format!("write staging {kind}: {e}"))?;
                    return Ok(tmp);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(format!("create staging {kind}: {e}")),
            }
        }
        Err(format!("exhausted retries creating exclusive staging file for {kind}"))
    }

    /// Atomically publish a constructive `.trace` file via exclusive staging + `fs::rename`.
    fn publish_trace(&self, tpath: &Path, line: &str) -> Result<(), String> {
        let tmp = self.write_staging_exclusive("trace", ".tmp", line.as_bytes())?;
        if let Err(e) = fs::rename(&tmp, tpath) {
            let _ = fs::remove_file(&tmp);
            return Err(format!("atomic rename trace: {e}"));
        }
        Ok(())
    }

    /// Store `bytes` atomically in the CAS partition and return its BLAKE3 hex digest + path.
    pub fn put_blob(&self, part: CachePartition, bytes: &[u8]) -> Result<(String, PathBuf), String> {
        self.store_blob(part, bytes, false)
    }

    fn store_blob(&self, part: CachePartition, bytes: &[u8], verify_existing: bool) -> Result<(String, PathBuf), String> {
        let hash = blake3_hex(bytes);
        let dest = self.blob_path(part, &hash);
        let reusable = || dest.exists() && (!verify_existing || fs::read(&dest).is_ok_and(|b| b == bytes));
        if reusable() {
            return Ok((hash, dest));
        }
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("mkdir shard: {e}"))?;
        }
        let tmp = self.write_staging_exclusive("blob", "", bytes)?;
        // Make CAS blob read-only (`0444`) on Unix so no consumer can mutate a shared blob!
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o444));
        }
        if let Err(e) = fs::rename(&tmp, &dest) {
            let _ = fs::remove_file(&tmp);
            if reusable() {
                return Ok((hash, dest));
            }
            return Err(format!("atomic rename blob: {e}"));
        }
        Ok((hash, dest))
    }

    /// Compute canonical span-free public interface `.lsri` bytes (`GAP-11` immune!).
    /// Private bodies, comments, whitespace, and file paths are strictly excluded so
    /// private edits produce the EXACT same `.lsri` BLAKE3 hash (early cutoff!).
    pub fn compute_lsri_bytes(module: &IrModule) -> Vec<u8> {
        let mut s = String::new();
        let _ = writeln!(s, "sunfish:lsri:v2:mod={}", module.name);
        for c in &module.consts {
            if c.is_pub {
                match &c.value {
                    // @ref LLP 0041.001#trial-rules — preserve both zero signs.
                    ConstVal::F32(bits) => {
                        let _ = writeln!(s, "const:{}:f32={bits:08x}", c.name);
                    }
                    ConstVal::F64(bits) => {
                        let _ = writeln!(s, "const:{}:f64={bits:016x}", c.name);
                    }
                    ConstVal::Int(n) => {
                        let _ = writeln!(s, "const:{}:{:?}:i={n}", c.name, c.ty);
                    }
                    ConstVal::Bool(b) => {
                        let _ = writeln!(s, "const:{}:{:?}:b={b}", c.name, c.ty);
                    }
                    ConstVal::Byte(b) => {
                        let _ = writeln!(s, "const:{}:{:?}:u8={b}", c.name, c.ty);
                    }
                    ConstVal::RomBytes(bs) => {
                        let h = blake3_hex(bs);
                        let _ = writeln!(s, "const:{}:rom:len={}:h={h}", c.name, bs.len());
                    }
                }
            }
        }
        hash_aggregates(module, true, &mut s);
        for f in &module.functions {
            if f.is_pub || f.export_abi {
                let _ = write!(s, "fn:{}(", f.name);
                for &pid in &f.params {
                    let l = &f.locals[pid.0 as usize];
                    let pass = c_param_passing(l.ty, l.mode, &module.records).tag();
                    let _ = write!(s, "{:?}:{}:", l.mode, l.name);
                    ir_hash::public_type(module, l.ty, &mut s);
                    let _ = write!(s, "@{pass},");
                }
                s.push_str(")->");
                ir_hash::public_type(module, f.ret_ty, &mut s);
                let _ = write!(s, "|facets={:?}|cert={:?}|req=[", f.facets, f.certify);
                for req in &f.requires {
                    hash_pure_canonical(req, &mut s);
                    s.push(';');
                }
                s.push_str("]|ens=[");
                for ens in &f.ensures {
                    hash_pure_canonical(ens, &mut s);
                    s.push(';');
                }
                s.push_str("]\n");
            }
        }
        s.into_bytes()
    }

    /// Compute canonical alpha-normalized `TypedIR` digest (`GAP-11` immune!):
    /// strips spans, comments, and filesystem paths; keys callees by `(mod, sym, lsri_hash)`.
    pub fn compute_normalized_ir_hash(
        module: &IrModule,
        dep_lsri_hashes: &[(String, String)],
    ) -> String {
        let mut s = String::new();
        let _ = writeln!(s, "sunfish:ir:v1:mod={}", module.name);
        // @ref LLP 0041.004#artifact-identity — private sizes may fold
        // away. Public signatures already carry the concrete nominal type.
        if let Some(width) = module.pointer_width {
            let _ = writeln!(s, "pointer-width:{}", width.bits());
        }
        for (dep_mod, dep_h) in dep_lsri_hashes {
            let _ = writeln!(s, "dep:{dep_mod}:{dep_h}");
        }
        for c in &module.consts {
            match &c.value {
                ConstVal::F32(bits) => {
                    let _ = writeln!(s, "c:{}:pub={}:f32={bits:08x}", c.name, c.is_pub);
                }
                ConstVal::F64(bits) => {
                    let _ = writeln!(s, "c:{}:pub={}:f64={bits:016x}", c.name, c.is_pub);
                }
                ConstVal::RomBytes(bs) => {
                    let h = blake3_hex(bs);
                    let _ = writeln!(s, "rom:{}:pub={}:len={}:h={h}", c.name, c.is_pub, bs.len());
                }
                ConstVal::Int(n) => {
                    let _ = writeln!(s, "c:{}:pub={}:{:?}:i={n}", c.name, c.is_pub, c.ty);
                }
                ConstVal::Bool(b) => {
                    let _ = writeln!(s, "c:{}:pub={}:{:?}:b={b}", c.name, c.is_pub, c.ty);
                }
                ConstVal::Byte(b) => {
                    let _ = writeln!(s, "c:{}:pub={}:{:?}:u8={b}", c.name, c.is_pub, c.ty);
                }
            }
        }
        hash_aggregates(module, false, &mut s);
        for f in &module.functions {
            // @ref LLP 0041#exact3-correctness-reports — export status
            // changes native linkage and entry checks even for identical bodies.
            let _ = writeln!(
                s,
                "f:{}:pub={}:abi={}:{:?}:{:?}:{:?}",
                f.name, f.is_pub, f.export_abi, f.ret_ty, f.facets, f.certify
            );
            // @ref LLP 0046.040.002.000#review-revision — also affects
            // linkage and exported disjointness checks. Omit source spans.
            if f.view_method {
                s.push_str("  view_method\n");
            }
            for fact in &f.validated {
                let _ = writeln!(s, "  validated:{}:{:?}", fact.validator.0, fact.inputs);
            }
            for req in &f.requires {
                s.push_str("  req:");
                hash_pure_canonical(req, &mut s);
                s.push('\n');
            }
            for ens in &f.ensures {
                s.push_str("  ens:");
                hash_pure_canonical(ens, &mut s);
                s.push('\n');
            }
            for l in &f.locals {
                // Field snapshots differ from source locals in proof slot priority.
                if l.field_snapshot {
                    s.push_str("  field-snapshot-v1");
                }
                let _ = writeln!(s, "  l{}:{:?}:{:?}:{}", l.id.0, l.mode, l.ty, l.is_mut);
            }
            for st in &f.body {
                hash_stmt_canonical(st, &mut s);
            }
        }
        for imp in &module.imported_fns {
            let _ = writeln!(
                s,
                "imp:{}::{}:{:?}:{:?}:{:?}",
                imp.module, imp.name, imp.ret_ty, imp.facets, imp.certify
            );
        }
        blake3_hex(s.as_bytes())
    }

    /// Build or fetch cached `.o` for `module` using constructive traces (`CloudBuild` model)
    /// under strict default `BuildPolicy` (`allow_residuals = false`).
    pub fn build_module_object(
        &self,
        module: &mut IrModule,
        dep_lsri_hashes: &[(String, String)],
        opt_flag: &str,
        sanitize: bool,
    ) -> Result<BuildArtifact, String> {
        self.build_module_object_with_policy(
            module,
            dep_lsri_hashes,
            opt_flag,
            sanitize,
            BuildPolicy::default(),
        )
    }

    /// Build or fetch cached `.o` for `module` with optional Lean 4 Edge-2 post-verify witness
    /// replay (`v5` trace format, `LLP 0018.000 §1.4`).
    ///
    /// On a warm `.o` cache hit with `use_lean = true`:
    /// 1. Serializes fresh `CheckIr` + witness from current `pre_ir`,
    /// 2. Replays `laser-lean-check` to compute `fresh_mask` and applies it fail-closed,
    /// Build or fetch cached `.o` for `module` using **Lean 4 Edge-2 verification** (`--lean`, `LLP 0019.000 §1.2`).
    /// 1. Runs `build_module_lsrw` + `laser-lean-check` freshly (NEVER trusting cached `certify_ok`),
    /// 2. Applies Lean's fail-closed `CheckMask` via `apply_lean_mask_counted` (strict `SiteId` bijection!),
    /// 3. Computes honest `certify_ok` post-mask via `evaluate_post_mask_certify` (NEVER hardcoding `true`!),
    /// 4. Keys `v5` `.o` traces by `(compiler_ver, post_verify_ir_hash, effective_flags, header_inline=false)`.
    pub fn build_module_object_lean(
        &self,
        module: &mut IrModule,
        dep_lsri_hashes: &[(String, String)],
        opt_flag: &str,
        sanitize: bool,
        lean_bin: &Path,
    ) -> Result<(BuildArtifact, laser_verify::LeanCheckMask), String> {
        self.build_module_object_lean_with_policy(
            module,
            dep_lsri_hashes,
            opt_flag,
            sanitize,
            lean_bin,
            BuildPolicy::default(),
            false,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_module_object_lean_with_policy(
        &self,
        module: &mut IrModule,
        dep_lsri_hashes: &[(String, String)],
        opt_flag: &str,
        sanitize: bool,
        lean_bin: &Path,
        policy: BuildPolicy,
        header_inline: bool,
    ) -> Result<(BuildArtifact, laser_verify::LeanCheckMask), String> {
        self.build_module_object_lean_with_prefix(
            module,
            dep_lsri_hashes,
            opt_flag,
            sanitize,
            lean_bin,
            policy,
            header_inline,
            "laser_",
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_module_object_lean_with_prefix(
        &self,
        module: &mut IrModule,
        dep_lsri_hashes: &[(String, String)],
        opt_flag: &str,
        sanitize: bool,
        lean_bin: &Path,
        policy: BuildPolicy,
        header_inline: bool,
        symbol_prefix: &str,
    ) -> Result<(BuildArtifact, laser_verify::LeanCheckMask), String> {
        self.build_module_object_lean_with_report(
            module, dep_lsri_hashes, opt_flag, sanitize, lean_bin, policy, header_inline,
            symbol_prefix, None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_module_object_lean_with_report(
        &self,
        module: &mut IrModule,
        dep_lsri_hashes: &[(String, String)],
        opt_flag: &str,
        sanitize: bool,
        lean_bin: &Path,
        policy: BuildPolicy,
        header_inline: bool,
        symbol_prefix: &str,
        report: Option<&FailureReport<'_>>,
    ) -> Result<(BuildArtifact, laser_verify::LeanCheckMask), String> {
        let (art, mask) = self.build_checked_object_no_evict(
            module,
            dep_lsri_hashes,
            opt_flag,
            sanitize,
            lean_bin,
            policy,
            header_inline,
            symbol_prefix,
            None,
            report,
        )?;
        let mut protected = BTreeSet::new();
        protected.insert(art.lsri_hash.clone());
        protected.insert(art.obj_hash.clone());
        self.enforce_lru_budget_protecting(CachePartition::Core, &protected)?;
        Ok((art, mask))
    }

    // @ref LLP 0034.002#certified-k-in-programs — program entries can change
    // exports and linkage. Reuse the verifier without borrowing an ABI object
    // or populating the regular cache with a launcher-specific compilation.
    pub fn check_closed_module(
        module: &mut IrModule,
        lean_bin: &Path,
        scratch: &Path,
    ) -> Result<laser_verify::LeanCheckMask, String> {
        if !module.externs.is_empty()
            || !module.imported_fns.is_empty()
            || !module.imported_roms.is_empty()
        {
            return Err("expected a closed K module".into());
        }
        if let Some(d) = laser_verify::audit_spec_vacuity(module).first() {
            return Err(format!("{} {}", d.code, d.message));
        }
        module.validate_record_slots()?;
        let spec_hash = blake3_hex(&Self::compute_lsri_bytes(module));
        let hash = Self::compute_normalized_ir_hash(module, &[]);
        let (witness, sites) = laser_verify::build_module_lsrw(module, &hash, &spec_hash);
        let file = scratch.join("kernel.lsrw");
        fs::write(&file, witness).map_err(|e| format!("write Lean witness: {e}"))?;
        let mask = laser_verify::run_lean_check(lean_bin, &file, sites, None)?;
        Self::apply_replay(module, &mask, BuildPolicy::default(), None, None)?;
        Ok(mask)
    }

    // Reconstruct the witness even on warm object hits. A former success says
    // nothing about a changed private body with the same public signature.
    fn prepare_replay(
        &self,
        module: &IrModule,
        deps: &[(String, String)],
        k: bool,
    ) -> Result<(String, LeanInput, Option<WitnessDiagTable>), String> {
        module.validate_record_slots()?;
        let (lsri_hash, _) =
            self.put_blob(CachePartition::Core, &Self::compute_lsri_bytes(module))?;
        let hash = Self::compute_normalized_ir_hash(module, deps);
        let (witness, total_sites, table) =
            laser_verify::build_module_lsrw_with_diags(module, &hash, &lsri_hash);
        let (_, path) = self.store_blob(CachePartition::Core, witness.as_bytes(), true)?;
        Ok((
            lsri_hash,
            LeanInput {
                path,
                witness,
                total_sites,
            },
            (k && module.functions.iter().any(|f| !f.ensures.is_empty())).then_some(table),
        ))
    }

    fn apply_replay(
        module: &mut IrModule,
        mask: &LeanCheckMask,
        policy: BuildPolicy,
        clauses: Option<WitnessDiagTable>,
        k: Option<&program::KReplay>,
    ) -> Result<bool, String> {
        laser_verify::lean_mask::apply_lean_mask_counted(module, mask)?;
        Self::check_replay(module, mask, policy, clauses, k, None)
    }

    fn check_replay(
        module: &IrModule,
        mask: &LeanCheckMask,
        policy: BuildPolicy,
        clauses: Option<WitnessDiagTable>,
        k: Option<&program::KReplay>,
        report: Option<&FailureReport<'_>>,
    ) -> Result<bool, String> {
        // @ref LLP 0034.004#native-k-modules — every provider promise must
        // hold in this replay, including private helpers on warm builds.
        if let Some(table) = clauses {
            for f in &module.functions {
                for i in 0..f.ensures.len() {
                    if table.clause_verdict(mask, f.id.0, i) != laser_verify::ClauseVerdict::Proved {
                        let position = k.and_then(|k| k.lines.get(&(f.id, i)))
                            .map(|line| format!(" (K line {line})")).unwrap_or_default();
                        return Err(format!("{}.lsrk: {} failed ensures #{}{position}", module.name, f.name, i + 1));
                    }
                }
            }
        }
        use laser_verify::contracts::{CertificationFailure, strict_failures};
        let errors = strict_failures(module, mask);
        if !errors.is_empty() && !policy.allow_residuals {
            let residuals = mask.total_sites.saturating_sub(mask.approved_sites);
            let details = match report {
                Some(format) => format(module, &errors),
                None => errors.iter().map(|failure| {
                    if let CertificationFailure::Cutpoint(id) = failure {
                        if let Some(f) = module.functions.iter().find(|f| f.id.0 == *id) {
                            return format!("{} (function {id}) failed Lean cutpoint check", f.name);
                        }
                    }
                    failure.message()
                }).collect::<Vec<_>>().join(", "),
            };
            return Err(format!(
                "Lean certify gate failed on `{}` ({residuals} residual site(s)): {details}",
                module.name,
            ));
        }
        Ok(errors.is_empty())
    }

    // @ref LLP 0035.002#checked-strides — replay first, then match the
    // post-mask IR and verify the bytes we would actually link.
    fn checked_object_hit(
        &self, trace: &Path, ir: &str, certified: bool,
    ) -> Option<(String, PathBuf, u32, u32)> {
        let line = fs::read_to_string(trace).ok()?;
        let fields: Vec<_> = line.trim().split(':').collect();
        let ["v5", hash, recorded_ir, elided, emitted, bit] = fields.as_slice() else { return None };
        if *recorded_ir != ir || *bit != (if certified { "1" } else { "0" })
            || hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return None;
        }
        let path = self.blob_path(CachePartition::Core, hash);
        if blake3_hex(&fs::read(&path).ok()?) != *hash {
            return None;
        }
        Some((hash.to_string(), path, elided.parse().ok()?, emitted.parse().ok()?))
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn build_checked_object_no_evict(
        &self,
        module: &mut IrModule,
        dep_lsri_hashes: &[(String, String)],
        opt_flag: &str,
        sanitize: bool,
        lean_bin: &Path,
        policy: BuildPolicy,
        header_inline: bool,
        symbol_prefix: &str,
        k: Option<&program::KReplay>,
        report: Option<&FailureReport<'_>>,
    ) -> Result<(BuildArtifact, laser_verify::LeanCheckMask), String> {
        let replay = self.replay_module(module, dep_lsri_hashes, lean_bin, policy, k, report)?;
        self.replayed_object(replay, opt_flag, sanitize, policy, header_inline, symbol_prefix)
    }

    // @ref LLP 0046.022#revised-mechanism — defer only code generation. Both
    // paths replay the same provider contracts, masks and certificates.
    fn replay_module<'a>(
        &self,
        module: &'a mut IrModule,
        dep_lsri_hashes: &'a [(String, String)],
        lean_bin: &Path,
        policy: BuildPolicy,
        k: Option<&program::KReplay>,
        report: Option<&FailureReport<'_>>,
    ) -> Result<Replayed<'a>, String> {
        let (lsri_hash, input, clauses) = self.prepare_replay(module, dep_lsri_hashes, k.is_some())?;
        let mask = if module.pointer_width.is_some() {
            let hash = Self::compute_normalized_ir_hash(module, dep_lsri_hashes);
            laser_verify::lean_mask::replay_sized(module, lean_bin, &input.path, &hash, &lsri_hash)?
        } else {
            let mask = laser_verify::run_lean_check(lean_bin, &input.path, input.total_sites, None)?;
            laser_verify::lean_mask::apply_lean_mask_counted(module, &mask)?;
            mask
        };
        drop(input);
        let certify_ok = Self::check_replay(module, &mask, policy, clauses, k, report)?;
        Ok(Replayed { module, deps: dep_lsri_hashes, lsri_hash, mask, certify_ok })
    }

    fn replayed_object(
        &self,
        replay: Replayed<'_>,
        opt_flag: &str,
        sanitize: bool,
        policy: BuildPolicy,
        header_inline: bool,
        symbol_prefix: &str,
    ) -> Result<(BuildArtifact, LeanCheckMask), String> {
        let Replayed {
            module,
            deps: dep_lsri_hashes,
            lsri_hash,
            mask,
            certify_ok,
        } = replay;
        let residuals = mask.total_sites.saturating_sub(mask.approved_sites);

        // Key the `v5` `.o` trace by `post_verify_ir_hash`, `header_inline`, and `symbol_prefix` (`LLP 0025.000 Step 10.1`)!
        let post_ir_hash = Self::compute_normalized_ir_hash(module, dep_lsri_hashes);
        // @ref LLP 0038.000#object-identity — separate check policy from sanitizers.
        let force_all_checks = sanitize || policy.force_all_checks;
        let effective_flags = format!(
            "-std=c11|{opt_flag}|-fno-strict-aliasing|-ffp-contract=off|-fno-fast-math|-Werror=unknown-attributes|san={sanitize}|checks={force_all_checks}|hdr_inline={header_inline}|sym_pfx={symbol_prefix}"
        );
        let trace_key = blake3_hex(
            format!(
                "sunfish:obj:v5:lean|cert={certify_ok}|{}|{}|{}",
                self.compiler_ver, post_ir_hash, effective_flags
            )
            .as_bytes(),
        );
        let tpath = self.trace_path(&trace_key);
        // @ref LLP 0043.044.002#native-miss — only a checked hit
        // can avoid compilation. Retain the slot through publication.
        let hit = || self.checked_object_hit(&tpath, &post_ir_hash, certify_ok);
        let mut _slot = None;
        if let Some((obj_hash, obj_path, checks_elided, checks_emitted)) = hit().or_else(|| {
            if std::env::var_os("LASER_SHARE_NATIVE_BUILD").as_deref()
                != Some(std::ffi::OsStr::new("1"))
            {
                return None;
            }
            _slot = self.object_slot(&trace_key);
            hit()
        }) {
            return Ok((
                BuildArtifact {
                    module_name: module.name.clone(),
                    lsri_hash,
                    ir_hash: post_ir_hash,
                    obj_hash,
                    obj_path,
                    cache_hit: true,
                    checks_elided,
                    checks_emitted,
                    certify_ok,
                    residuals,
                },
                mask,
            ));
        }

        // Cache miss: emit ONLY C11 source (skipping unused `.h`/`.rs` formatting, Step 10.0)
        // using Lean's exact fail-closed `unchecked` mask and compile `.o`!
        let (c_source, checks_elided, checks_emitted) = emit_c_source_only(
            module,
            EmitOptions {
                force_all_checks,
                static_internal: true,
                header_inline,
                symbol_prefix: symbol_prefix.to_string(),
                ..EmitOptions::default()
            },
        )?;
        let tmp_obj = self.staging_path("obj-lean", ".o");
        compile_c_to_object(&c_source, &tmp_obj, opt_flag, sanitize)?;
        let obj_bytes = fs::read(&tmp_obj).map_err(|e| format!("read compiled obj: {e}"))?;
        let _ = fs::remove_file(&tmp_obj);
        let (obj_hash, obj_path) = self.store_blob(CachePartition::Core, &obj_bytes, true)?;
        let cert_bit = if certify_ok { 1 } else { 0 };
        self.publish_trace(
            &tpath,
            &format!("v5:{obj_hash}:{post_ir_hash}:{checks_elided}:{checks_emitted}:{cert_bit}"),
        )?;
        Ok((
            BuildArtifact {
                module_name: module.name.clone(),
                lsri_hash,
                ir_hash: post_ir_hash,
                obj_hash,
                obj_path,
                cache_hit: false,
                checks_elided,
                checks_emitted,
                certify_ok,
                residuals,
            },
            mask,
        ))
    }

    /// Build or fetch cached `.o` for `module`, enforcing identical obligation-specific
    /// `certify:` gates on BOTH cold and warm runs (`LLP 0015.002 §2`)!
    pub fn build_module_object_with_policy(
        &self,
        module: &mut IrModule,
        dep_lsri_hashes: &[(String, String)],
        opt_flag: &str,
        sanitize: bool,
        policy: BuildPolicy,
    ) -> Result<BuildArtifact, String> {
        self.build_module_object_with_prefix(
            module,
            dep_lsri_hashes,
            opt_flag,
            sanitize,
            policy,
            "laser_",
        )
    }

    /// Build or fetch cached `.o` for `module` with configurable symbol prefix (`LLP 0025.000 Step 10.1`).
    pub fn build_module_object_with_prefix(
        &self,
        module: &mut IrModule,
        dep_lsri_hashes: &[(String, String)],
        opt_flag: &str,
        sanitize: bool,
        policy: BuildPolicy,
        symbol_prefix: &str,
    ) -> Result<BuildArtifact, String> {
        let art = self.build_object_no_evict(
            module,
            dep_lsri_hashes,
            opt_flag,
            sanitize,
            policy,
            symbol_prefix,
        )?;
        let mut protected = BTreeSet::new();
        protected.insert(art.lsri_hash.clone());
        protected.insert(art.obj_hash.clone());
        self.enforce_lru_budget_protecting(CachePartition::Core, &protected)?;
        Ok(art)
    }

    pub(crate) fn build_object_no_evict(
        &self,
        module: &mut IrModule,
        dep_lsri_hashes: &[(String, String)],
        opt_flag: &str,
        sanitize: bool,
        policy: BuildPolicy,
        symbol_prefix: &str,
    ) -> Result<BuildArtifact, String> {
        module.validate_record_slots()?;
        let lsri_bytes = Self::compute_lsri_bytes(module);
        let (lsri_hash, _) = self.put_blob(CachePartition::Core, &lsri_bytes)?;
        let pre_ir_hash = Self::compute_normalized_ir_hash(module, dep_lsri_hashes);

        // Full effective Clang flag vector + symbol prefix hashed into trace key (`LLP 0015.002 §1`, `LLP 0025.000 Step 10.1`).
        // @ref LLP 0038.000#object-identity — separate check policy from sanitizers.
        let force_all_checks = sanitize || policy.force_all_checks;
        let effective_flags = format!(
            "-std=c11|{opt_flag}|-fno-strict-aliasing|-ffp-contract=off|-fno-fast-math|-Werror=unknown-attributes|san={sanitize}|checks={force_all_checks}|sym_pfx={symbol_prefix}"
        );
        let trace_key = blake3_hex(
            format!(
                "sunfish:obj:v4|{}|{}|{}",
                self.compiler_ver, pre_ir_hash, effective_flags
            )
            .as_bytes(),
        );
        let tpath = self.trace_path(&trace_key);
        if let Ok(cached_line) = fs::read_to_string(&tpath) {
            let parts: Vec<&str> = cached_line.trim().split(':').collect();
            if parts.len() == 8 && parts[0] == "v4" {
                let cached_obj_hash = parts[1];
                let elided = parts[2].parse::<u32>().unwrap_or(0);
                let emitted = parts[3].parse::<u32>().unwrap_or(0);
                let residuals = parts[6].parse::<u32>().unwrap_or(0);
                let certify_ok = parts[7] == "1";
                let obj_path = self.blob_path(CachePartition::Core, cached_obj_hash);
                if obj_path.exists() {
                    if !certify_ok && !policy.allow_residuals {
                        return Err(format!(
                            "certify gate failed on `{}` ({residuals} residual obligation(s); cached trace)",
                            module.name
                        ));
                    }
                    return Ok(BuildArtifact {
                        module_name: module.name.clone(),
                        lsri_hash,
                        ir_hash: pre_ir_hash,
                        obj_hash: cached_obj_hash.to_string(),
                        obj_path,
                        cache_hit: true,
                        checks_elided: elided,
                        checks_emitted: emitted,
                        certify_ok,
                        residuals,
                    });
                }
            }
        }

        // Cache miss: run Tier-1 verification, check obligation-specific `certify:` gates,
        // emit C11 source only (Step 10.0), compile via Clang, store `.o` atomically, and persist `v4` trace.
        let rep = verify_module(module);
        let residuals = rep.repair_queue.len() as u32;
        let certify_ok = rep.certify_ok;

        if !certify_ok && !policy.allow_residuals {
            return Err(format!(
                "certify gate failed on `{}` ({residuals} residual obligation(s))",
                module.name
            ));
        }

        let (c_source, checks_elided, checks_emitted) = emit_c_source_only(
            module,
            EmitOptions {
                force_all_checks,
                static_internal: true,
                header_inline: false,
                symbol_prefix: symbol_prefix.to_string(),
                ..EmitOptions::default()
            },
        )?;
        let tmp_obj = self.staging_path("obj", ".o");
        compile_c_to_object(&c_source, &tmp_obj, opt_flag, sanitize)?;
        let obj_bytes = fs::read(&tmp_obj).map_err(|e| format!("read compiled obj: {e}"))?;
        let _ = fs::remove_file(&tmp_obj);
        let (obj_hash, obj_path) = self.put_blob(CachePartition::Core, &obj_bytes)?;
        let cert_bit = if certify_ok { 1 } else { 0 };
        self.publish_trace(
            &tpath,
            &format!(
                "v4:{obj_hash}:{checks_elided}:{checks_emitted}:{}:{}:{residuals}:{cert_bit}",
                rep.verified_fns,
                rep.functions.len(),
            ),
        )?;

        Ok(BuildArtifact {
            module_name: module.name.clone(),
            lsri_hash,
            ir_hash: pre_ir_hash,
            obj_hash,
            obj_path,
            cache_hit: false,
            checks_elided,
            checks_emitted,
            certify_ok,
            residuals,
        })
    }

    /// Link multiple CAS `.o` object files (plus optional C main driver) directly from read-only
    /// Sunfish CAS paths via `clang -fuse-ld=lld` (shallow build — zero `.o` copies!).
    pub fn link_objects_with_driver(
        &self,
        objects: &[PathBuf],
        driver_c: &str,
        out_bin: &Path,
    ) -> Result<(), String> {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let mut cmd = Command::new("clang");
        cmd.args([
            "-x",
            "c",
            "-std=c11",
            "-O2",
            "-fno-strict-aliasing",
            "-ffp-contract=off",
            "-fuse-ld=lld",
            "-",
            "-x",
            "none",
        ]);
        for obj in objects {
            cmd.arg(obj);
        }
        cmd.arg("-o").arg(out_bin);
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("spawn clang linker: {e}"))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(driver_c.as_bytes())
                .map_err(|e| format!("pipe driver: {e}"))?;
        }
        let out = child
            .wait_with_output()
            .map_err(|e| format!("wait linker: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "multi-object link failed:\n{}",
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        Ok(())
    }

    /// Shallow materialization (`LLP 0013.005 §2`): hardlink (fallback copy) ONLY the final
    /// target file from CAS into `<worktree>/out/<name>`.
    pub fn materialize_shallow(&self, blob: &Path, dst: &Path) -> Result<(), String> {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("mkdir out: {e}"))?;
        }
        let _ = fs::remove_file(dst);
        if fs::hard_link(blob, dst).is_err() {
            fs::copy(blob, dst).map_err(|e| format!("copy materialized artifact: {e}"))?;
        }
        Ok(())
    }

    /// Enforce hard bounded-LRU disk cap on `part` (oldest mtime evicted first).
    pub fn enforce_lru_budget(&self, part: CachePartition) -> Result<u64, String> {
        self.enforce_lru_budget_protecting(part, &BTreeSet::new())
    }

    /// Enforce hard bounded-LRU disk cap on `part` while NEVER evicting blob hashes listed in
    /// `protected` (`LLP 0026.000 Step 11.0`: prevents evicting active build outputs before link/ar!).
    pub fn enforce_lru_budget_protecting(
        &self,
        part: CachePartition,
        protected: &BTreeSet<String>,
    ) -> Result<u64, String> {
        let (dir_rel, cap) = match part {
            CachePartition::Core => ("blobs/core", self.max_core_bytes),
            CachePartition::Lto => ("blobs/lto", self.max_lto_bytes),
        };
        let base = self.root.join(dir_rel);
        let mut entries: Vec<(u128, u64, PathBuf)> = Vec::new();
        let mut total = 0u64;
        if let Ok(shards) = fs::read_dir(&base) {
            for sh in shards.flatten() {
                if let Ok(files) = fs::read_dir(sh.path()) {
                    for f in files.flatten() {
                        if let Ok(md) = f.metadata() {
                            if md.is_file() {
                                let sz = md.len();
                                let mt = md
                                    .modified()
                                    .ok()
                                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                                    .map(|d| d.as_nanos())
                                    .unwrap_or(0);
                                total += sz;
                                entries.push((mt, sz, f.path()));
                            }
                        }
                    }
                }
            }
        }
        if total <= cap {
            return Ok(total);
        }
        entries.sort_by_key(|(mt, _, _)| *mt);
        for (_, sz, p) in entries {
            if total <= cap {
                break;
            }
            if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
                if protected.contains(name) {
                    continue;
                }
            }
            if fs::remove_file(&p).is_ok() {
                total = total.saturating_sub(sz);
            }
        }
        Ok(total)
    }

    /// Measure total bytes currently stored in `blobs/core` + `blobs/lto`.
    pub fn total_cache_bytes(&self) -> u64 {
        let mut sum = 0u64;
        for sub in ["blobs/core", "blobs/lto"] {
            if let Ok(shards) = fs::read_dir(self.root.join(sub)) {
                for sh in shards.flatten() {
                    if let Ok(files) = fs::read_dir(sh.path()) {
                        for f in files.flatten() {
                            if let Ok(md) = f.metadata() {
                                sum += md.len();
                            }
                        }
                    }
                }
            }
        }
        sum
    }
}

fn now_nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use laser_ir::elaborate_source;

    // @ref LLP 0046.040.002.000#review-revision — attaching a
    // requirement changes the object even with identical bodies.
    #[test]
    fn validated_inputs_affect_cache_and_private_linkage() {
        use laser_emit_c::{EmitOptions, try_emit_module};
        let source = "fn has(xs:Slice[u32])->bool:
  facets no_gc, fuel
  return xs.len!=0
fn head(xs:Slice[u32])->u32:
  validated has(xs:)
  facets no_gc, fuel
  return xs[0]
@export_abi
pub fn fetch(xs:Slice[u32], edit dest:Slice[u32])->u32:
  facets no_gc, fuel
  if not has(xs:): return 0
  if dest.len==0: return 0
  dest[0]=head(xs:)
  return 1
";
        let compile = |source| {
            let beam = laser_syntax::compact::lower(source).unwrap();
            let m = laser_ir::elaborate_k("checked", &beam, &[], None).0;
            assert!(!m.has_errors(), "{:?}", m.diagnostics);
            m
        };
        let m = compile(source);
        let plain = compile(&source.replace("  validated has(xs:)\n", ""));
        assert_ne!(
            SunfishCache::compute_normalized_ir_hash(&m, &[]),
            SunfishCache::compute_normalized_ir_hash(&plain, &[])
        );
        let b = try_emit_module(&m, EmitOptions::default()).unwrap();
        assert!(b.c_source.contains("static uint32_t laser_head("));
        assert!(b.c_source.contains("if (!laser_ranges_disjoint("));
        assert!(!b.c_header.contains("laser_head("));
        assert!(try_emit_module(&m, EmitOptions {
            header_inline: true,
            ..Default::default()
        }).is_err());
    }

    #[test]
    fn dual_directory_byte_identity_and_early_cutoff() {
        let cache_dir = std::env::temp_dir().join(format!("sunfish_test_{}", now_nanos()));
        let cache = SunfishCache::open_at(cache_dir.clone(), 64 * 1024 * 1024).unwrap();

        let src_a = r#"// Comment in worktree A
pub fn sum_to(in n: u32) -> u32
  requires: n <= 1000
{
  var acc: u32 = 0
  for i in 0 .. n {
    acc = acc +% i
  }
  return acc
}
"#;
        // Worktree B has different comments, extra whitespace, and blank lines — MUST HIT CAS!
        let src_b = r#"// Completely different comment in worktree B

pub fn sum_to(in n: u32) -> u32
  requires: n <= 1000
{
  var acc: u32 = 0

  for i in 0 .. n {
    acc = acc +% i
  }

  return acc
}
"#;
        // Private body edit — MUST keep identical `.lsri` hash (early cutoff!) while recompiling `.o`!
        let src_c = r#"pub fn sum_to(in n: u32) -> u32
  requires: n <= 1000
{
  var acc: u32 = 1
  for i in 0 .. n {
    acc = acc +% i
  }
  return acc
}
"#;
        let mut ma = elaborate_source("sum_mod", src_a);
        let mut mb = elaborate_source("sum_mod", src_b);
        let mut mc = elaborate_source("sum_mod", src_c);

        let a1 = cache.build_module_object(&mut ma, &[], "-O2", false).unwrap();
        assert!(!a1.cache_hit, "first build should miss CAS");

        let a2 = cache.build_module_object(&mut mb, &[], "-O2", false).unwrap();
        assert!(a2.cache_hit, "comment/whitespace-only sibling worktree MUST hit CAS!");
        assert_eq!(a1.lsri_hash, a2.lsri_hash);
        assert_eq!(a1.ir_hash, a2.ir_hash);
        assert_eq!(a1.obj_hash, a2.obj_hash);

        let a3 = cache.build_module_object(&mut mc, &[], "-O2", false).unwrap();
        assert!(!a3.cache_hit, "body edit must recompile `.o`");
        assert_eq!(
            a1.lsri_hash, a3.lsri_hash,
            "EARLY CUTOFF: private body edit must NOT change public .lsri hash!"
        );
        assert_ne!(a1.obj_hash, a3.obj_hash);
        let _ = fs::remove_dir_all(&cache_dir);
    }

    #[test]
    fn multi_module_cross_file_early_cutoff_and_link() {
        use std::collections::BTreeMap;
        let cache_dir = std::env::temp_dir().join(format!("sunfish_multimod_{}", now_nanos()));
        let cache = SunfishCache::open_at(cache_dir.clone(), 64 * 1024 * 1024).unwrap();

        let math_v1 = r#"pub fn add_bonus(in x: u32) -> u32
  requires: x <= 1000
{
  return x + 10
}
"#;
        // Private body change in `math` (+10 -> +20) with IDENTICAL public interface!
        let math_v2 = r#"pub fn add_bonus(in x: u32) -> u32
  requires: x <= 1000
{
  return x + 20
}
"#;
        let app_src = r#"use math.{add_bonus}

pub fn run_app(in v: u32) -> u32
  requires: v <= 500
{
  let b = add_bonus(v)
  return b +% 1
}
"#;
        let mut s1 = BTreeMap::new();
        s1.insert("math".into(), math_v1.into());
        s1.insert("app".into(), app_src.into());
        let mut p1 = elaborate_program(&s1);
        assert!(!p1.has_errors(), "{:?}", p1.diagnostics);
        let arts1 = cache.build_program(&mut p1, "-O2", false).unwrap();
        assert_eq!(arts1.len(), 2);
        assert!(!arts1[0].cache_hit && !arts1[1].cache_hit);

        // Rebuild with `math_v2`: `math.o` recompiles, `app.o` MUST BE A 100% CAS HIT (early cutoff)!
        let mut s2 = BTreeMap::new();
        s2.insert("math".into(), math_v2.into());
        s2.insert("app".into(), app_src.into());
        let mut p2 = elaborate_program(&s2);
        assert!(!p2.has_errors());
        let arts2 = cache.build_program(&mut p2, "-O2", false).unwrap();
        assert!(!arts2[0].cache_hit, "edited leaf `math` must recompile");
        assert!(arts2[1].cache_hit, "EARLY CUTOFF: unchanged `app` MUST hit CAS when `math.lsri` is unchanged!");

        // Link `math_v2.o` + cached `app.o` straight from CAS and verify updated output (5 + 20 + 1 = 26)!
        let bin = cache_dir.join("linked_app");
        let driver = r#"
#include <stdint.h>
#include <stdio.h>
extern uint32_t laser_run_app(uint32_t v, uint32_t *out_ret);
int main(void) {
    uint32_t r = 0;
    uint32_t st = laser_run_app(5u, &r);
    printf("%u %u\n", st, r);
    return 0;
}
"#;
        let objs = vec![arts2[0].obj_path.clone(), arts2[1].obj_path.clone()];
        cache.link_objects_with_driver(&objs, driver, &bin).unwrap();
        let out = std::process::Command::new(&bin).output().unwrap();
        assert!(out.status.success());
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "0 26");
        let _ = fs::remove_dir_all(&cache_dir);
    }

    // @ref LLP 0043.029.001#ambiguous-replies — a development
    // artifact with a rejected caller remains uncertified on a warm hit.
    #[test]
    fn failed_forward_dependency_is_never_cached_as_certified() {
        let dir = std::env::temp_dir().join(format!("sunfish_cuts_{}", now_nanos()));
        let cache = SunfishCache::open_at(dir.clone(), 64 * 1024 * 1024).unwrap();
        let bin = laser_verify::find_lean_check_bin().unwrap();
        let code = laser_syntax::compact::lower(
            "pub fn entry(x:u32)->u32:\n  if x==0: return 0\n  return leaf(x-1)\n\
             fn leaf(x:u32)->u32:\n  if x==0: return 0\n  return leaf(x-1)\n",
        ).unwrap();
        let build = |allow_residuals| {
            let mut m = laser_ir::elaborate_k("cuts", &code, &[], None).0;
            assert!(!m.has_errors(), "{:?}", m.diagnostics);
            let policy = BuildPolicy { allow_residuals, ..Default::default() };
            cache.build_module_object_lean_with_policy(&mut m, &[], "-O0", false, &bin, policy, false)
        };
        assert!(build(false).is_err());
        for warm in [false, true] {
            let (art, mask) = build(true).unwrap();
            assert_eq!(art.cache_hit, warm);
            assert!(!art.certify_ok);
            assert_eq!(mask.approved_sites, 0);
            assert_eq!(mask.fn_masks.len(), 2);
            assert!(mask.fn_masks.iter().all(|row| !row.cutpoints_ok));
        }
        assert!(build(false).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn compiler_fingerprint_and_certify_trace_soundness() {
        // 1. Automatic build-script fingerprint must be non-empty 64-hex BLAKE3 over all compiler files.
        assert_eq!(COMPILER_SRC_FINGERPRINT.len(), 64);
        assert!(COMPILER_SRC_FILE_COUNT >= 20);

        // 2. Non-.rs file change inside a watched source tree MUST change `hash_source_tree` (`Fable Pass 2 #2`)!
        let tree_dir = std::env::temp_dir().join(format!("sunfish_tree_fp_{}", now_nanos()));
        fs::create_dir_all(&tree_dir).unwrap();
        fs::write(tree_dir.join("mod.rs"), "pub fn x() {}\n").unwrap();
        fs::write(tree_dir.join("table.inc"), "1,2,3\n").unwrap();
        let h1 = hash_source_tree(&tree_dir);
        fs::write(tree_dir.join("table.inc"), "1,2,4\n").unwrap();
        let h2 = hash_source_tree(&tree_dir);
        assert_ne!(h1, h2, "byte edit to non-.rs file under src/ MUST change fingerprint!");
        let _ = fs::remove_dir_all(&tree_dir);

        // 3. Identical body with differing `certify:` line MUST NOT share a trace (`Fable Pass 2 #1`)!
        let body_no_cert = "pub fn f(in s: Slice[u8], in i: u32) -> u8 {\n  return s.at(i)\n}\n";
        let body_cert = "pub fn f(in s: Slice[u8], in i: u32) -> u8\n  certify: no_trap\n{\n  return s.at(i)\n}\n";
        let mut m_plain = elaborate_source("cert_mod", body_no_cert);
        let m_cert = elaborate_source("cert_mod", body_cert);
        let h_plain = SunfishCache::compute_normalized_ir_hash(&m_plain, &[]);
        let h_cert = SunfishCache::compute_normalized_ir_hash(&m_cert, &[]);
        assert_ne!(h_plain, h_cert, "differing certify: annotation MUST produce distinct IR/trace hash!");

        // 4. Cold & warm certify policy parity (`LLP 0015.002 §2`, `Astra Pass 2 #1`):
        //    - Strict cold build fails on unproved `certify: no_trap`.
        //    - `allow_residuals = true` builds and caches with `certify_ok = false`.
        //    - Subsequent strict warm build STILL fails (never poisoned by `allow_residuals = true`!).
        let cache_dir = std::env::temp_dir().join(format!("sunfish_cert_{}", now_nanos()));
        let cache = SunfishCache::open_at(cache_dir.clone(), 64 * 1024 * 1024).unwrap();

        let ok_plain = cache.build_module_object(&mut m_plain, &[], "-O0", false);
        assert!(ok_plain.is_ok(), "uncertified module should build cleanly");

        let mut m_cert1 = elaborate_source("cert_mod", body_cert);
        assert!(
            cache.build_module_object(&mut m_cert1, &[], "-O0", false).is_err(),
            "strict cold build must reject failing certify: no_trap"
        );
        let mut m_cert2 = elaborate_source("cert_mod", body_cert);
        let allowed = cache
            .build_module_object_with_policy(
                &mut m_cert2,
                &[],
                "-O0",
                false,
                BuildPolicy { allow_residuals: true, ..Default::default() },
            )
            .expect("allow_residuals should permit exploratory dev build");
        assert!(!allowed.certify_ok && allowed.residuals > 0);

        let mut m_cert3 = elaborate_source("cert_mod", body_cert);
        assert!(
            cache.build_module_object(&mut m_cert3, &[], "-O0", false).is_err(),
            "strict warm build MUST STILL reject cached trace written under allow_residuals!"
        );
        let _ = fs::remove_dir_all(&cache_dir);
    }
}

#[cfg(test)]
#[test]
fn floating_constant_hashes_preserve_sign_width_and_visibility() {
    // @ref LLP 0041.001#trial-rules — identical private interfaces
    // must remain reusable across a private constant edit.
    let digest = |decl: &str| {
        let m = laser_ir::elaborate_source("measure", decl);
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        (
            SunfishCache::compute_lsri_bytes(&m),
            SunfishCache::compute_normalized_ir_hash(&m, &[]),
        )
    };
    let zero = digest("pub const A: f32 = 0.0");
    let neg = digest("pub const A: f32 = -0.0");
    let wide = digest("pub const A: f64 = 0.0");
    assert_ne!(zero.0, neg.0);
    assert_ne!(zero.1, neg.1);
    assert_ne!(zero.0, wide.0);
    assert_ne!(zero.1, wide.1);
    assert_eq!(zero, digest("pub const A: f32 = 0.00"));
    let p = digest("const A: f64 = 0.0");
    let n = digest("const A: f64 = -0.0");
    assert_eq!(p.0, n.0);
    assert_ne!(p.1, n.1);
}
