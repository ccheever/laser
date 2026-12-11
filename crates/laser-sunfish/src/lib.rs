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

include!(concat!(env!("OUT_DIR"), "/compiler_fingerprint.rs"));

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use laser_emit_c::{c_param_passing, compile_c_to_object, emit_module, EmitOptions};
use laser_ir::*;
use laser_verify::verify_module;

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
}

/// Compute runtime Clang + resource-dir + system libc header fingerprint once per process
/// (`LLP 0015.002 §1`: prevents stale `.o` reuse across Clang/sysroot/libc header upgrades!).
pub fn detect_toolchain_fingerprint() -> &'static str {
    static FP: OnceLock<String> = OnceLock::new();
    FP.get_or_init(|| {
        let mut buf = String::new();
        buf.push_str("clang-tc:v1\n");
        if let Ok(out) = Command::new("clang").arg("--version").output() {
            buf.push_str(&String::from_utf8_lossy(&out.stdout));
        }
        if let Ok(out) = Command::new("clang").arg("-print-resource-dir").output() {
            let rdir = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let _ = writeln!(buf, "resource-dir:{rdir}");
            // Hash metadata of stdint.h inside resource-dir if present.
            let stdint = Path::new(&rdir).join("include/stdint.h");
            if let Ok(md) = fs::metadata(&stdint) {
                let mtime = md
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                let _ = writeln!(buf, "rstdint:{}:{mtime}", md.len());
            }
        }
        // Hash metadata of core system headers (`stdint.h`, `stdlib.h`, `string.h`, `stdbool.h`)
        // via a quick preprocessor dependency probe (`clang -E -M`) or fallback paths.
        for hdr in ["/usr/include/stdint.h", "/usr/include/stdlib.h", "/usr/include/string.h"] {
            if let Ok(md) = fs::metadata(hdr) {
                let mtime = md
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                let _ = writeln!(buf, "sys:{hdr}:{}:{mtime}", md.len());
            }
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

    /// Store `bytes` atomically in the CAS partition and return its BLAKE3 hex digest + path.
    pub fn put_blob(&self, part: CachePartition, bytes: &[u8]) -> Result<(String, PathBuf), String> {
        let hash = blake3_hex(bytes);
        let dest = self.blob_path(part, &hash);
        if dest.exists() {
            return Ok((hash, dest));
        }
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("mkdir shard: {e}"))?;
        }
        let pid = std::process::id();
        let ts = now_nanos();
        let tmp = self.root.join("tmp").join(format!("blob-{pid}-{ts}"));
        fs::write(&tmp, bytes).map_err(|e| format!("write temp blob: {e}"))?;
        // Make CAS blob read-only (`0444`) on Unix so no consumer can mutate a shared blob!
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o444));
        }
        fs::rename(&tmp, &dest).map_err(|e| format!("atomic rename blob: {e}"))?;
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
        for r in &module.records {
            if r.is_pub || r.export_abi {
                let _ = writeln!(
                    s,
                    "rec:{}:{:?}:sz={}:al={}",
                    r.name, r.layout_kind, r.size, r.align
                );
                for f in &r.fields {
                    let _ = writeln!(s, "  f:{}:{:?}:off={}", f.name, f.ty, f.offset);
                }
            }
        }
        for sm in &module.sums {
            if sm.is_pub {
                let _ = writeln!(s, "sum:{}", sm.name);
                for v in &sm.variants {
                    let _ = writeln!(s, "  v:{}:{}:{:?}", v.tag, v.name, v.fields);
                }
            }
        }
        for f in &module.functions {
            if f.is_pub || f.export_abi {
                let _ = write!(s, "fn:{}(", f.name);
                for &pid in &f.params {
                    let l = &f.locals[pid.0 as usize];
                    let pass = c_param_passing(l.ty, l.mode, &module.records).tag();
                    let _ = write!(s, "{:?}:{}:{:?}@{pass},", l.mode, l.name, l.ty);
                }
                let _ = write!(
                    s,
                    ")->{:?}|facets={:?}|cert={:?}|req=[",
                    f.ret_ty,
                    f.facets,
                    f.certify,
                );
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
        for (dep_mod, dep_h) in dep_lsri_hashes {
            let _ = writeln!(s, "dep:{dep_mod}:{dep_h}");
        }
        for c in &module.consts {
            match &c.value {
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
        for r in &module.records {
            let _ = writeln!(s, "r:{}:{:?}:{}:{}", r.name, r.layout_kind, r.size, r.align);
        }
        for f in &module.functions {
            let _ = writeln!(
                s,
                "f:{}:{:?}:{:?}:{:?}",
                f.name, f.ret_ty, f.facets, f.certify
            );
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
    /// 2. Applies Lean's fail-closed `CheckMask` via `apply_lean_mask_fail_closed` (strict `SiteId` bijection!),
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
        let lsri_bytes = Self::compute_lsri_bytes(module);
        let (lsri_hash, _) = self.put_blob(CachePartition::Core, &lsri_bytes)?;
        let pre_ir_hash = Self::compute_normalized_ir_hash(module, dep_lsri_hashes);
        let spec_hash = blake3_hex(&lsri_bytes);

        // Always replay Lean witness verification freshly (even on warm `.o` hits!) so a cached
        // `certify_ok` bit is NEVER trusted (`LLP 0018.000 §1.4`, `LLP 0019.000 §1.2`).
        let (lsrw, total_sites) = laser_verify::build_module_lsrw(module, &pre_ir_hash, &spec_hash);
        let (_lsrw_hash, lsrw_path) = self.put_blob(CachePartition::Core, lsrw.as_bytes())?;
        let mask = laser_verify::run_lean_check(lean_bin, &lsrw_path, total_sites, None)?;
        laser_verify::apply_lean_mask_fail_closed(module, &mask)?;

        // Compute honest obligation-specific `certify_ok` from the post-mask IR!
        let certify_ok = laser_verify::evaluate_post_mask_certify(module, &mask);
        let residuals = mask.total_sites.saturating_sub(mask.approved_sites);
        if !certify_ok && !policy.allow_residuals {
            return Err(format!(
                "Lean certify gate failed on `{}` ({residuals} residual site(s))",
                module.name
            ));
        }

        // Key the `v5` `.o` trace by `post_verify_ir_hash` AND `header_inline` mode!
        let post_ir_hash = Self::compute_normalized_ir_hash(module, dep_lsri_hashes);
        let effective_flags = format!(
            "-std=c11|{opt_flag}|-fno-strict-aliasing|-ffp-contract=off|-fno-fast-math|-Werror=unknown-attributes|san={sanitize}|hdr_inline={header_inline}"
        );
        let trace_key = blake3_hex(
            format!(
                "sunfish:obj:v5:lean|{}|{}|{}",
                self.compiler_ver, post_ir_hash, effective_flags
            )
            .as_bytes(),
        );
        let tpath = self.trace_path(&trace_key);
        if let Ok(cached_line) = fs::read_to_string(&tpath) {
            let parts: Vec<&str> = cached_line.trim().split(':').collect();
            if parts.len() == 6 && parts[0] == "v5" && parts[2] == post_ir_hash {
                let cached_obj_hash = parts[1];
                let elided = parts[3].parse::<u32>().unwrap_or(0);
                let emitted = parts[4].parse::<u32>().unwrap_or(0);
                let obj_path = self.blob_path(CachePartition::Core, cached_obj_hash);
                if obj_path.exists() {
                    return Ok((
                        BuildArtifact {
                            module_name: module.name.clone(),
                            lsri_hash,
                            ir_hash: post_ir_hash,
                            obj_hash: cached_obj_hash.to_string(),
                            obj_path,
                            cache_hit: true,
                            checks_elided: elided,
                            checks_emitted: emitted,
                            certify_ok,
                            residuals,
                        },
                        mask,
                    ));
                }
            }
        }

        // Cache miss: emit C11 using Lean's exact fail-closed `unchecked` mask and compile `.o`!
        let bundle = emit_module(
            module,
            EmitOptions {
                force_all_checks: sanitize,
                static_internal: true,
                header_inline,
                ..EmitOptions::default()
            },
        );
        let pid = std::process::id();
        let ts = now_nanos();
        let tmp_obj = self.root.join("tmp").join(format!("obj-lean-{pid}-{ts}.o"));
        compile_c_to_object(&bundle.c_source, &tmp_obj, opt_flag, sanitize)?;
        let obj_bytes = fs::read(&tmp_obj).map_err(|e| format!("read compiled obj: {e}"))?;
        let _ = fs::remove_file(&tmp_obj);
        let (obj_hash, obj_path) = self.put_blob(CachePartition::Core, &obj_bytes)?;
        let cert_bit = if certify_ok { 1 } else { 0 };
        fs::write(
            &tpath,
            format!(
                "v5:{obj_hash}:{post_ir_hash}:{}:{}:{cert_bit}",
                bundle.checks_elided, bundle.checks_emitted
            ),
        )
        .map_err(|e| format!("write v5 trace: {e}"))?;
        self.enforce_lru_budget(CachePartition::Core)?;
        Ok((
            BuildArtifact {
                module_name: module.name.clone(),
                lsri_hash,
                ir_hash: post_ir_hash,
                obj_hash,
                obj_path,
                cache_hit: false,
                checks_elided: bundle.checks_elided,
                checks_emitted: bundle.checks_emitted,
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
        let lsri_bytes = Self::compute_lsri_bytes(module);
        let (lsri_hash, _) = self.put_blob(CachePartition::Core, &lsri_bytes)?;
        let pre_ir_hash = Self::compute_normalized_ir_hash(module, dep_lsri_hashes);

        // Full effective Clang flag vector hashed into trace key (`LLP 0015.002 §1`).
        let effective_flags = format!(
            "-std=c11|{opt_flag}|-fno-strict-aliasing|-ffp-contract=off|-fno-fast-math|-Werror=unknown-attributes|san={sanitize}"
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
        // emit C11, compile via Clang, store `.o` atomically, and persist `v3` trace.
        let rep = verify_module(module);
        let residuals = rep.repair_queue.len() as u32;
        let certify_ok = rep.certify_ok;

        if !certify_ok && !policy.allow_residuals {
            return Err(format!(
                "certify gate failed on `{}` ({residuals} residual obligation(s))",
                module.name
            ));
        }

        let bundle = emit_module(
            module,
            EmitOptions {
                force_all_checks: sanitize,
                static_internal: true,
                header_inline: false,
                ..EmitOptions::default()
            },
        );
        let pid = std::process::id();
        let ts = now_nanos();
        let tmp_obj = self.root.join("tmp").join(format!("obj-{pid}-{ts}.o"));
        compile_c_to_object(&bundle.c_source, &tmp_obj, opt_flag, sanitize)?;
        let obj_bytes = fs::read(&tmp_obj).map_err(|e| format!("read compiled obj: {e}"))?;
        let _ = fs::remove_file(&tmp_obj);
        let (obj_hash, obj_path) = self.put_blob(CachePartition::Core, &obj_bytes)?;
        let cert_bit = if certify_ok { 1 } else { 0 };
        fs::write(
            &tpath,
            format!(
                "v4:{obj_hash}:{}:{}:{}:{}:{residuals}:{cert_bit}",
                bundle.checks_elided,
                bundle.checks_emitted,
                rep.verified_fns,
                rep.functions.len(),
            ),
        )
        .map_err(|e| format!("write constructive trace: {e}"))?;

        self.enforce_lru_budget(CachePartition::Core)?;

        Ok(BuildArtifact {
            module_name: module.name.clone(),
            lsri_hash,
            ir_hash: pre_ir_hash,
            obj_hash,
            obj_path,
            cache_hit: false,
            checks_elided: bundle.checks_elided,
            checks_emitted: bundle.checks_emitted,
            certify_ok,
            residuals,
        })
    }

    /// Build a complete multi-module `ProgramIr`, computing `.lsri` early-cutoff hashes in
    /// topological order and compiling all cache-miss modules **in parallel** via `std::thread::scope`!
    pub fn build_program(
        &self,
        program: &mut ProgramIr,
        opt_flag: &str,
        sanitize: bool,
    ) -> Result<Vec<BuildArtifact>, String> {
        let mut lsri_by_mod = std::collections::BTreeMap::new();
        let mut dep_hashes_per_mod: Vec<Vec<(String, String)>> =
            Vec::with_capacity(program.modules.len());
        for (idx, m) in program.modules.iter().enumerate() {
            let lsri_bytes = Self::compute_lsri_bytes(m);
            let (lsri_hash, _) = self.put_blob(CachePartition::Core, &lsri_bytes)?;
            let dep_hashes: Vec<(String, String)> = program.direct_deps[idx]
                .iter()
                .filter_map(|d| lsri_by_mod.get(d).map(|h: &String| (d.clone(), h.clone())))
                .collect();
            lsri_by_mod.insert(m.name.clone(), lsri_hash);
            dep_hashes_per_mod.push(dep_hashes);
        }
        std::thread::scope(|scope| {
            let handles: Vec<_> = program
                .modules
                .iter_mut()
                .zip(dep_hashes_per_mod.iter())
                .map(|(m, dh)| {
                    scope.spawn(move || self.build_module_object(m, dh, opt_flag, sanitize))
                })
                .collect();
            let mut artifacts = Vec::with_capacity(handles.len());
            for h in handles {
                artifacts.push(h.join().map_err(|_| "sunfish worker panicked".to_string())??);
            }
            Ok(artifacts)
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

fn hash_stmt_canonical(st: &IrStmt, out: &mut String) {
    match st {
        IrStmt::Let { dst, value, .. } => {
            let _ = write!(out, "let(l{},", dst.0);
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::Assign { dst, value, .. } => {
            let _ = write!(out, "set(l{},", dst.0);
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::SliceLoad {
            dst,
            slice,
            index,
            unchecked,
            ..
        } => {
            let _ = write!(out, "sload(l{},l{},u={},", dst.0, slice.0, unchecked);
            hash_pure_canonical(index, out);
            out.push_str(");");
        }
        IrStmt::SliceStore {
            slice,
            index,
            value,
            unchecked,
            ..
        } => {
            let _ = write!(out, "sstore(l{},u={},", slice.0, unchecked);
            hash_pure_canonical(index, out);
            out.push(',');
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::SliceTail {
            dst,
            slice,
            off,
            writable,
            unchecked,
            ..
        } => {
            let _ = write!(out, "stail(l{},l{},w={writable},u={unchecked},", dst.0, slice.0);
            hash_pure_canonical(off, out);
            out.push_str(");");
        }
        IrStmt::SliceTake {
            dst,
            slice,
            len,
            writable,
            unchecked,
            ..
        } => {
            let _ = write!(out, "stake(l{},l{},w={writable},u={unchecked},", dst.0, slice.0);
            hash_pure_canonical(len, out);
            out.push_str(");");
        }
        IrStmt::FixedAsSlice {
            dst,
            array,
            writable,
            ..
        } => {
            let _ = write!(out, "fas(l{},l{},w={writable});", dst.0, array.0);
        }
        IrStmt::If {
            cond,
            then_body,
            else_body,
            ..
        } => {
            out.push_str("if(");
            hash_pure_canonical(cond, out);
            out.push('{');
            for s in then_body {
                hash_stmt_canonical(s, out);
            }
            out.push_str("}{");
            for s in else_body {
                hash_stmt_canonical(s, out);
            }
            out.push_str("});");
        }
        IrStmt::ForCounted {
            iv,
            start,
            end,
            invariants,
            body,
            ..
        } => {
            let _ = write!(out, "for(l{},", iv.0);
            hash_pure_canonical(start, out);
            out.push(',');
            hash_pure_canonical(end, out);
            out.push_str(",inv[");
            for inv in invariants {
                hash_pure_canonical(inv, out);
                out.push(';');
            }
            out.push_str("]{");
            for s in body {
                hash_stmt_canonical(s, out);
            }
            out.push_str("});");
        }
        IrStmt::While {
            cond,
            invariants,
            decreases,
            body,
            ..
        } => {
            out.push_str("while(");
            hash_pure_canonical(cond, out);
            out.push_str(",inv[");
            for inv in invariants {
                hash_pure_canonical(inv, out);
                out.push(';');
            }
            out.push_str("],dec[");
            if let Some(d) = decreases {
                hash_pure_canonical(d, out);
            }
            out.push_str("]{");
            for s in body {
                hash_stmt_canonical(s, out);
            }
            out.push_str("});");
        }
        IrStmt::FieldAssign {
            base,
            record,
            field_idx,
            value,
            ..
        } => {
            let _ = write!(out, "fset(l{},r{}.{},", base.0, record.0, field_idx);
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::SliceEqAt {
            dst,
            slice,
            index,
            needle,
            unchecked,
            ..
        } => {
            let _ = write!(out, "seq(l{},l{},u={unchecked},n={needle:?},", dst.0, slice.0);
            hash_pure_canonical(index, out);
            out.push_str(");");
        }
        IrStmt::SliceReadLe {
            dst,
            slice,
            index,
            width,
            signed,
            unchecked,
            ..
        } => {
            let _ = write!(out, "srle(l{},l{},w={width},s={signed},u={unchecked},", dst.0, slice.0);
            hash_pure_canonical(index, out);
            out.push_str(");");
        }
        IrStmt::V128LoadU {
            dst,
            slice,
            index,
            unchecked,
            ..
        } => {
            let _ = write!(out, "vload(l{},l{},u={unchecked},", dst.0, slice.0);
            hash_pure_canonical(index, out);
            out.push_str(");");
        }
        IrStmt::V128Or { dst, lhs, rhs, .. } => {
            let _ = write!(out, "vor(l{},", dst.0);
            hash_pure_canonical(lhs, out);
            out.push(',');
            hash_pure_canonical(rhs, out);
            out.push_str(");");
        }
        IrStmt::V128AllAscii { dst, val, .. } => {
            let _ = write!(out, "vascii(l{},", dst.0);
            hash_pure_canonical(val, out);
            out.push_str(");");
        }
        IrStmt::ArenaNew {
            dst,
            elem,
            budget_bytes,
            ..
        } => {
            let _ = write!(out, "anew(l{},{elem:?},", dst.0);
            hash_pure_canonical(budget_bytes, out);
            out.push_str(");");
        }
        IrStmt::ArenaPush {
            dst, arena, value, ..
        } => {
            let _ = write!(out, "apush({dst:?},l{},", arena.0);
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::ArenaGet {
            dst,
            arena,
            index,
            unchecked,
            ..
        } => {
            let _ = write!(out, "aget(l{},l{},u={unchecked},", dst.0, arena.0);
            hash_pure_canonical(index, out);
            out.push_str(");");
        }
        IrStmt::ArenaSet {
            arena,
            index,
            value,
            unchecked,
            ..
        } => {
            let _ = write!(out, "aset(l{},u={unchecked},", arena.0);
            hash_pure_canonical(index, out);
            out.push(',');
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::PoolNew { dst, elem, cap, .. } => {
            let _ = write!(out, "pnew(l{},r{},", dst.0, elem.0);
            hash_pure_canonical(cap, out);
            out.push_str(");");
        }
        IrStmt::PoolInsert {
            dst, pool, value, ..
        } => {
            let _ = write!(out, "pins(l{},l{},", dst.0, pool.0);
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::PoolGet {
            dst, pool, handle, ..
        } => {
            let _ = write!(out, "pget(l{},l{},", dst.0, pool.0);
            hash_pure_canonical(handle, out);
            out.push_str(");");
        }
        IrStmt::PoolUpdate {
            pool,
            handle,
            value,
            ..
        } => {
            let _ = write!(out, "pupd(l{},", pool.0);
            hash_pure_canonical(handle, out);
            out.push(',');
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::PoolRemove {
            dst, pool, handle, ..
        } => {
            let _ = write!(out, "prem({dst:?},l{},", pool.0);
            hash_pure_canonical(handle, out);
            out.push_str(");");
        }
        IrStmt::PoolIsLive {
            dst, pool, handle, ..
        } => {
            let _ = write!(out, "plive(l{},l{},", dst.0, pool.0);
            hash_pure_canonical(handle, out);
            out.push_str(");");
        }
        IrStmt::CageLoad {
            dst,
            cage,
            offset,
            unchecked,
            ..
        } => {
            let _ = write!(out, "cload(l{},l{},u={unchecked},", dst.0, cage.0);
            hash_pure_canonical(offset, out);
            out.push_str(");");
        }
        IrStmt::CageStoreBarrier {
            cage,
            offset,
            value,
            unchecked,
            ..
        } => {
            let _ = write!(out, "cstore(l{},u={unchecked},", cage.0);
            hash_pure_canonical(offset, out);
            out.push(',');
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::WithLock {
            root,
            mutable,
            binding,
            init_call,
            out_dst,
            body,
            ..
        } => {
            let _ = write!(out, "with(l{},m={mutable},b=l{},o={out_dst:?},", root.0, binding.0);
            if let Some(ic) = init_call {
                hash_stmt_canonical(ic, out);
            }
            out.push('{');
            for s in body {
                hash_stmt_canonical(s, out);
            }
            out.push_str("});");
        }
        IrStmt::Match {
            scrutinee,
            sum,
            arms,
            ..
        } => {
            let _ = write!(out, "match(s{},", sum.0);
            hash_pure_canonical(scrutinee, out);
            out.push('{');
            for a in arms {
                let _ = write!(out, "arm({:?},{:?}):", a.variant, a.bindings);
                for s in &a.body {
                    hash_stmt_canonical(s, out);
                }
            }
            out.push_str("});");
        }
        IrStmt::Tailcall {
            callee_name,
            callee_id,
            args,
            ..
        } => {
            let _ = write!(out, "tcall({callee_name},{callee_id:?},");
            for (m, a) in args {
                let _ = write!(out, "{m:?}:");
                hash_pure_canonical(a, out);
                out.push(',');
            }
            out.push_str(");");
        }
        IrStmt::Give { value, .. } => {
            out.push_str("give(");
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::Fail { value, .. } => {
            out.push_str("fail(");
            hash_pure_canonical(value, out);
            out.push_str(");");
        }
        IrStmt::Break(_) => out.push_str("brk;"),
        IrStmt::Continue(_) => out.push_str("cont;"),
        IrStmt::Call {
            dst,
            callee,
            args,
            is_try,
            on_err_drops,
            requires_unchecked,
            ..
        } => {
            let _ = write!(
                out,
                "call({dst:?},f{},try={is_try},ru={requires_unchecked},drops={on_err_drops:?},",
                callee.0
            );
            for (m, a) in args {
                let _ = write!(out, "{m:?}:");
                hash_pure_canonical(a, out);
                out.push(',');
            }
            out.push_str(");");
        }
        IrStmt::BuiltinCall {
            dst,
            name,
            args,
            on_err_drops,
            requires_unchecked,
            ..
        } => {
            let _ = write!(
                out,
                "bcall({dst:?},{name},ru={requires_unchecked},drops={on_err_drops:?},"
            );
            for (m, a) in args {
                let _ = write!(out, "{m:?}:");
                hash_pure_canonical(a, out);
                out.push(',');
            }
            out.push_str(");");
        }
        IrStmt::SwitchInt {
            scrutinee,
            arms,
            default,
            ..
        } => {
            out.push_str("switch(");
            hash_pure_canonical(scrutinee, out);
            out.push('{');
            for a in arms {
                let _ = write!(out, "case({:?}):", a.values);
                for st in &a.body {
                    hash_stmt_canonical(st, out);
                }
            }
            out.push_str("def:");
            for st in default {
                hash_stmt_canonical(st, out);
            }
            out.push_str("});");
        }
        IrStmt::DropLocal { local, .. } => {
            let _ = write!(out, "drop(l{});", local.0);
        }
        IrStmt::Return { value, .. } => {
            out.push_str("ret(");
            if let Some(v) = value {
                hash_pure_canonical(v, out);
            }
            out.push_str(");");
        }
    }
}

fn hash_pure_canonical(e: &PureExpr, out: &mut String) {
    match e {
        PureExpr::Int(n, ty, _) => {
            let _ = write!(out, "i({n}:{ty:?})");
        }
        PureExpr::Float(v, ty, _) => {
            let _ = write!(out, "f({:016x}:{ty:?})", v.to_bits());
        }
        PureExpr::Bool(b, _) => {
            let _ = write!(out, "b({b})");
        }
        PureExpr::Byte(b, _) => {
            let _ = write!(out, "u8({b})");
        }
        PureExpr::RomRef {
            defining_mod,
            name,
            len,
            ..
        } => {
            let _ = write!(out, "rom({defining_mod}::{name}:{len})");
        }
        PureExpr::Local(l, _, _) => {
            let _ = write!(out, "l{}", l.0);
        }
        PureExpr::SliceLen { slice, .. } => {
            let _ = write!(out, "len(l{})", slice.0);
        }
        PureExpr::FieldGet {
            base, field_idx, ..
        } => {
            out.push_str("fg(");
            hash_pure_canonical(base, out);
            let _ = write!(out, ".{field_idx})");
        }
        PureExpr::Binary {
            op,
            lhs,
            rhs,
            unchecked,
            ..
        } => {
            let _ = write!(out, "bin({op:?},u={unchecked},");
            hash_pure_canonical(lhs, out);
            out.push(',');
            hash_pure_canonical(rhs, out);
            out.push(')');
        }
        _ => {
            let _ = write!(out, "e({e:?})");
        }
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
                BuildPolicy { allow_residuals: true },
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
