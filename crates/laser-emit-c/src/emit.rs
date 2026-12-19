//! Alive2-clean GNU/ISO C11 emitter + `@export_abi` `.h` and safe Rust `.rs` FFI generator.
//!
//! Key safety invariants verified from `LLP 0013.001` (Low*/EverParse), `LLP 0013.003` (Alive2),
//! and `LLP 0013.004` (Deegen):
//! - Zero-initializes every stack record, sum, and local (`= {0}`) so Clang never sees `undef`
//!   or uninitialized padding bytes.
//! - Honors `force_all_checks: bool` so Arm 2 (ASan/UBSan all-checks-forced) and Arm 1
//!   (`-O3` with Tier-1 proven checks deleted) compile from the exact same `TypedIR`.
//! - Keeps 2-word slices intact by value across `@export_abi` boundaries.
//! - Emits static `_Static_assert` layout checks verifying C11 struct size/alignment matches
//!   `laser-ir`'s `solve_record_layout` (and `IBSL v1` 8-byte stride!).
//! - Compiles with `-std=c11 -fno-strict-aliasing -ffp-contract=off -fno-fast-math -Werror=unknown-attributes`.
//!
//! @ref LLP 0011.000#6-c11-codegen-portable-simd--runtime-contract — C11 codegen

mod inline_import;
mod value_result;
mod schedule;
pub use schedule::LoopSchedule;
pub use value_result::{ValuePlan, ValueSite, append_value_results, validate_value_graph};
mod region_trial;
pub use region_trial::{emit_region_caller,emit_field_caller};
pub use inline_import::ImportedRecord;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use laser_ir::*;

use crate::emit_expr::c_zero_init;
use crate::ffi::{
    c_param_ty, c_ty, collect_fixed_arrays, emit_c_header_with_prefix,
    rust_bindings, scalar_tag,
};
use crate::param_passing::ParamPassing;
use crate::rt_h::LASER_RT_H;

pub use crate::cc_driver::{
    compile_c_to_executable, compile_c_to_object, link_objects_with_c_driver,
};

/// Validate a C symbol prefix (`[A-Za-z_][A-Za-z0-9_]*`, non-empty ASCII).
pub fn is_valid_symbol_prefix(pfx: &str) -> bool {
    let mut chars = pfx.bytes();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return false;
    }
    chars.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

#[derive(Clone, Debug)]
pub struct EmitOptions {
    /// When `true` (Arm 2 ASan/UBSan oracle), ignore `unchecked = true` and emit EVERY check!
    pub force_all_checks: bool,
    /// Experimental loop guards and bounded remainders. Never active in force or audit builds.
    pub guard_loops: bool,
    /// Independent experiment for nonnegative checked reductions.
    pub guard_sums: bool,
    /// When `true` (Step 4.0 deletion-soundness oracle, `LLP 0018.000 §1.1`), every site that
    /// `verify_t1` marked `unchecked = true` emits an assertion returning
    /// `LASER_TRAP_UNSOUND_DELETION (99u)` if violated on valid inputs!
    pub audit_deleted_checks: bool,
    /// When `true`, emit `static` internal linkage for non-exported helpers (Low* TU bundling).
    pub static_internal: bool,
    /// When `true` (`LLP 0014 §2 A3`), emit every function as `static LASER_ALWAYS_INLINE` inside
    /// a single-include C11 header so `ibex-vm/src/dispatch.c` inlines Laser handlers with zero
    /// function-call overhead and zero escaping context pointers!
    pub header_inline: bool,
    /// When `true` (`LLP 0020.000 §1.1`), emit `#include "laser_rt.h"` instead of inlining the
    /// full 700-line `LASER_RT_H` into the generated `.c` file (used by multi-file `--emit-abi`).
    pub external_rt_h: bool,
    /// Symbol prefix applied to Laser-owned C function/ROM symbols and header guards (`LLP 0025.000 Step 10.1`).
    /// Defaults to `"laser_"`. Does NOT rename `static` runtime helpers in `laser_rt.h` or safe Rust wrappers.
    pub symbol_prefix: String,
    /// Qualified caller and callee in the primary grouped K implementation.
    pub inline_edges: BTreeSet<[String; 2]>,
    /// Qualified source names in the separately routed value implementation.
    pub value_inline_edges: BTreeSet<[String; 2]>,
}

impl Default for EmitOptions {
    fn default() -> Self {
        Self {
            force_all_checks: false,
            guard_loops: false,
            guard_sums: false,
            audit_deleted_checks: false,
            static_internal: true,
            header_inline: false,
            external_rt_h: false,
            symbol_prefix: "laser_".to_string(),
            inline_edges: BTreeSet::new(),
            value_inline_edges: BTreeSet::new(),
        }
    }
}

pub struct EmittedBundle {
    pub c_source: String,
    pub c_header: String,
    pub rust_ffi: String,
    pub checks_emitted: u32,
    pub checks_elided: u32,
    pub guarded_checks: u32,
    pub guarded_loops: u32,
    pub bounded_remainders: u32,
    pub guarded_sums: u32,
    /// Site IDs validated by the trusted pair checker, separate from Lean.
    pub validated_pairs: Vec<u32>,
    /// Output store sites with a speculative fast loop and scalar fallback.
    pub range_sites: Vec<u32>,
    /// Directed call assignments emitted before native optimization.
    pub inline_sites: BTreeMap<[String; 2], usize>,
}

/// Emit ONLY the C11 source unit + check counts (skipping unused `.h`/`.rs` generation inside `SunfishCache`, `LLP 0025.000 Step 10.0`).
pub fn emit_c_source_only(module: &IrModule, opts: EmitOptions) -> Result<(String, u32, u32), String> {
    let mut e = CEmitter::new(module, opts);
    e.emit_c_unit();
    e.check_bindings()?;
    Ok((e.c, e.checks_elided, e.checks_emitted))
}

/// @ref LLP 0043.034.001#binding — keep the checked K functions
/// private. The typed adapter alone supplies the context on entry.
pub fn emit_host_body(module: &IrModule) -> Result<String, String> {
    let mut emitter = CEmitter::new(module, EmitOptions {
        force_all_checks: true,
        symbol_prefix: "laserk_body_".into(),
        ..Default::default()
    });
    emitter.script_context = true;
    emitter.private_host = true;
    emitter.bindings = Some(module.imported_fns.iter()
        .map(|imp| (imp.name.as_str(), ImportAbi::Host)).collect());
    emitter.emit_c_unit();
    emitter.check_bindings()?;
    Ok(emitter.c)
}

/// Fail before publishing C, headers, or bindings for an incomplete lowering.
pub fn try_emit_module(module: &IrModule, opts: EmitOptions) -> Result<EmittedBundle, String> {
    CEmitter::new(module, opts).try_finish(&[])
}

pub fn emit_module(module: &IrModule, opts: EmitOptions) -> EmittedBundle {
    CEmitter::new(module, opts).finish()
}

/// @ref LLP 0034.002#native-dependencies-of-script-kernels — both imported
/// declarations and calls must use the provider's prefix. The bridge assigns
/// disjoint prefixes after selecting its roots and resolving dependencies.
pub fn emit_linked_kernel(
    module: &IrModule,
    prefixes: &BTreeMap<String, String>,
) -> Result<EmittedBundle, String> {
    let prefix = |name: &str| {
        prefixes.get(name)
            .filter(|s| is_valid_symbol_prefix(s))
            .ok_or_else(|| format!("missing native kernel prefix for {name}"))
    };
    let opts = EmitOptions {
        force_all_checks: true,
        static_internal: true,
        symbol_prefix: prefix(&module.name)?.clone(),
        ..Default::default()
    };
    let mut e = CEmitter::new(module, opts);
    e.emit_graph(prefixes, None)?;
    Ok(e.bundle(&[]))
}

/// Experimental synchronous script caller. This context-bearing ABI is private
/// to the bridge, so never pair it with an ordinary header or Rust wrapper.
/// @ref LLP 0034.002#mixed-imports-in-k-callers — local functions take the
/// session, but imported functions select their own ABI by module identity.
pub fn emit_script_caller(
    module: &IrModule,
    script: &str,
    prefixes: &BTreeMap<String, String>,
) -> Result<String, String> {
    let mut e = CEmitter::new(module, EmitOptions {
        force_all_checks: true,
        static_internal: true,
        symbol_prefix: "laser_app_".into(),
        ..Default::default()
    });
    e.script_context = true;
    e.emit_graph(prefixes, Some(script))?;
    Ok(e.c)
}

#[derive(Clone, Copy)]
pub(crate) enum ImportAbi<'a> {
    Native(&'a str),
    Callback,
    Host,
}

impl<'a> ImportAbi<'a> {
    pub(crate) fn context(self) -> bool {
        matches!(self, Self::Callback | Self::Host)
    }
    pub(crate) fn prefix(self) -> &'a str {
        match self {
            Self::Native(p) => p,
            Self::Callback => "laser_app_",
            Self::Host => "laserk_hook_",
        }
    }
}

pub(crate) struct CEmitter<'a> {
    pub(crate) uses_sqrt: bool,
    pub(crate) uses_numeric: bool,
    pub(crate) uses_portable_scalar: bool,
    pub(crate) uses_remainder: bool,
    pub(crate) paged: bool,
    pub(crate) page_constructor: Option<FnId>,
    pub(crate) script_context: bool,
    private_host: bool,
    pub(crate) fresh_result: bool,
    pub(crate) schedule: Option<LoopSchedule>,
    value_calls: Option<value_result::Calls>,
    validated_calls: bool,
    trial_entry: Option<FnId>,
    trial_walk: Option<columns::Plan>,
    // Present only while rendering a private copy in another C unit.
    pub(crate) copied_data: Option<inline_import::CopyData>,
    pub(crate) unbound: Option<String>,
    bindings: Option<BTreeMap<&'a str, ImportAbi<'a>>>,
    pub(crate) module: &'a IrModule,
    pub(crate) asm_bodies: BTreeMap<String, crate::assembly::NativeBody>,
    pub(crate) check_reverse_exports: bool,
    pub(crate) prefix_output: Option<(FnId, LocalId)>,
    pub(crate) guard_ranges: bool,
    pub(crate) range_sites: Vec<u32>,
    pub(crate) inline_sites: BTreeMap<[String; 2], usize>,
    pub(crate) inline_records: BTreeSet<FnId>,
    pub(crate) opts: EmitOptions,
    pub(crate) c: String,
    pub(crate) checks_emitted: u32,
    pub(crate) checks_elided: u32,
    pub(crate) guarded_loops: u32,
    pub(crate) bounded_remainders: u32,
    pub(crate) guarded_sums: u32,
    pub(crate) validated_pairs: Vec<u32>,
    pub(crate) guarded_add: Option<u32>,
    pub(crate) bounded_iv: Option<LocalId>,
    pub(crate) guarded_checks: u32,
    pub(crate) tmp_id: u32,
    pub(crate) inside_switch: bool,
    pub(crate) loop_exit: Option<u32>,
    pub(crate) loop_arenas: BTreeMap<LocalId, crate::arena_loop::LoopArena>,
    pub(crate) guarded_indices: BTreeMap<u32, String>,
    pub(crate) fn_has_affine_locals: bool,
    pub(crate) fn_used_trap_label: bool,
    pub(crate) error_cleanup_map: BTreeMap<Vec<LocalId>, usize>,
    pub(crate) error_cleanup_order: Vec<Vec<LocalId>>,
}

impl<'a> CEmitter<'a> {
    fn emit_graph(
        &mut self, prefixes: &'a BTreeMap<String, String>, script: Option<&str>,
    ) -> Result<(), String> {
        if script.is_some_and(|s| prefixes.contains_key(s)) {
            return Err("script and kernel identities overlap".into());
        }
        // The lowered call target carries only the local name. Resolve it
        // exactly once and reject ambiguous keys before emitting any code.
        let mut bindings = BTreeMap::new();
        for imp in &self.module.imported_fns {
            let abi = if Some(imp.module.as_str()) == script {
                ImportAbi::Callback
            } else {
                let p = prefixes.get(&imp.module)
                    .filter(|s| is_valid_symbol_prefix(s))
                    .ok_or_else(|| format!("missing native kernel prefix for {}", imp.module))?;
                ImportAbi::Native(p)
            };
            if bindings.insert(imp.name.as_str(), abi).is_some() {
                return Err(format!("ambiguous imported kernel function {}", imp.name));
            }
        }
        self.bindings = Some(bindings);
        self.emit_c_unit();
        self.check_bindings()
    }

    fn check_bindings(&self) -> Result<(), String> {
        match &self.unbound {
            Some(error) => Err(error.clone()),
            None => Ok(()),
        }
    }

    pub(crate) fn import_abi(&self, name: &str) -> Option<ImportAbi<'_>> {
        match &self.bindings {
            Some(bound) => bound.get(name).copied(),
            None => Some(ImportAbi::Native(&self.opts.symbol_prefix)),
        }
    }

    pub(crate) fn new(module: &'a IrModule, opts: EmitOptions) -> Self {
        Self {
            module,
            uses_sqrt: false,
            uses_numeric: false,
            uses_portable_scalar: false,
            uses_remainder: false,
            paged: false,
            page_constructor: None,
            script_context: false,
            private_host: false,
            fresh_result: false,
            schedule: None,
            value_calls: None,
            trial_entry: None,
            trial_walk: None,
            validated_calls: module.functions.iter().any(|f| !f.validated.is_empty()),
            copied_data: None,
            bindings: None,
            unbound: None,
            asm_bodies: BTreeMap::new(),
            check_reverse_exports: false,
            prefix_output: None,
            guard_ranges: false,
            range_sites: Vec::new(),
            inline_sites: BTreeMap::new(),
            inline_records: BTreeSet::new(),
            opts,
            c: String::with_capacity(8192),
            checks_emitted: 0,
            checks_elided: 0,
            guarded_loops: 0,
            bounded_remainders: 0,
            guarded_sums: 0,
            validated_pairs: Vec::new(),
            guarded_add: None,
            bounded_iv: None,
            guarded_checks: 0,
            tmp_id: 0,
            inside_switch: false,
            loop_exit: None,
            loop_arenas: BTreeMap::new(),
            guarded_indices: BTreeMap::new(),
            fn_has_affine_locals: false,
            fn_used_trap_label: false,
            error_cleanup_map: BTreeMap::new(),
            error_cleanup_order: Vec::new(),
        }
    }

    /// Emit a trap exit that cleans up live `AffineRaii` locals via `_laser_trap:` when present,
    /// or returns directly with zero overhead in functions without `Arena`/`Pool` locals.
    pub(crate) fn emit_trap_return(&mut self, code_expr: &str, _f: &IrFunction) -> String {
        if self.fn_has_affine_locals {
            self.fn_used_trap_label = true;
            format!("_trap_code = {code_expr}; goto _laser_trap;")
        } else {
            format!("return {code_expr};")
        }
    }

    pub(crate) fn check_trap_code(&self, unchecked: bool, normal_trap: &'static str) -> Option<&'static str> {
        if !unchecked || self.opts.force_all_checks {
            Some(normal_trap)
        } else if self.opts.audit_deleted_checks {
            Some("LASER_TRAP_UNSOUND_DELETION")
        } else {
            None
        }
    }

    /// Format a non-truncating bounds-check predicate `idx < 0 || (uint64_t)idx + width > len`
    /// (preventing `(uint32_t)(idx)` truncation on 64-bit or negative indices, `LLP 0018.000 §1.1`).
    pub(crate) fn bounds_fail_cond(
        &self,
        idx_expr: &PureExpr,
        idx_s: &str,
        width: u32,
        len_expr: &str,
        inclusive: bool,
    ) -> String {
        let is_signed = matches!(
            idx_expr.ty(),
            Ty::Scalar(ScalarTy::I32 | ScalarTy::I64)
        );
        let neg_guard = if is_signed {
            format!("(({idx_s}) < 0) || ")
        } else {
            String::new()
        };
        if width == 0 {
            if inclusive {
                format!("{neg_guard}((uint64_t)({idx_s}) > (uint64_t)({len_expr}))")
            } else {
                format!("{neg_guard}((uint64_t)({idx_s}) >= (uint64_t)({len_expr}))")
            }
        } else if width == 1 && !inclusive {
            format!("{neg_guard}((uint64_t)({idx_s}) >= (uint64_t)({len_expr}))")
        } else {
            // Overflow-safe `idx > len || (len - idx) < width` in uint64_t!
            format!(
                "{neg_guard}((uint64_t)({idx_s}) > (uint64_t)({len_expr}) || ((uint64_t)({len_expr}) - (uint64_t)({idx_s})) < {width}u)"
            )
        }
    }

    pub(crate) fn next_tmp(&mut self) -> u32 {
        let t = self.tmp_id;
        self.tmp_id += 1;
        t
    }

    pub(crate) fn finish(mut self) -> EmittedBundle {
        self.emit_c_unit();
        self.bundle(&[])
    }

    pub(crate) fn try_finish(mut self, results: &[RecordId]) -> Result<EmittedBundle, String> {
        self.emit_c_unit();
        self.check_bindings()?;
        Ok(self.bundle(results))
    }

    fn bundle(self, results: &[RecordId]) -> EmittedBundle {
        let pfx = self.opts.symbol_prefix.clone();
        let c_header = emit_c_header_with_prefix(self.module, &pfx);
        let rust_ffi = rust_bindings(self.module, &pfx, results);
        EmittedBundle {
            c_source: self.c,
            c_header,
            rust_ffi,
            checks_emitted: self.checks_emitted,
            checks_elided: self.checks_elided,
            guarded_checks: self.guarded_checks,
            guarded_loops: self.guarded_loops,
            bounded_remainders: self.bounded_remainders,
            guarded_sums: self.guarded_sums,
            validated_pairs: self.validated_pairs,
            range_sites: self.range_sites,
            inline_sites: self.inline_sites,
        }
    }

    pub(crate) fn emit_c_unit(&mut self) {
        self.emit_unit(None);
    }

    fn emit_unit(&mut self, copy: Option<(&str, &str)>) {
        if !self.opts.inline_edges.is_empty() || !self.opts.value_inline_edges.is_empty() {
            self.c.push_str("#ifndef __clang__\n#error Inline edges need Clang\n#endif\n#pragma clang diagnostic error \"-Wignored-attributes\"\n#pragma clang diagnostic error \"-Wunknown-attributes\"\n");
        }
        // @ref LLP 0046.040.002.000#review-revision — in a header
        // a C includer could directly invoke a static helper.
        if self.validated_calls && self.module.functions.iter().any(|f| {
            f.validated.iter().any(|v| {
                self.asm_bodies.contains_key(&self.module.func(v.validator).name)
            })
        }) {
            self.unbound = Some("validator must use its portable body".into());
            self.c.push_str("#error validator must use its portable body\n");
            return;
        }
        if self.validated_calls && self.opts.header_inline {
            self.unbound = Some("validated helpers require a private translation unit".into());
            self.c.push_str("#error validated helpers require a private translation unit\n");
            return;
        }
        // @ref LLP 0040.001.000#calls-with-an-explicit-shared-declaration
        // Validate both sides before any ABI query or type spelling.
        if let Err(e) = self.module.validate_record_slots() {
            self.unbound = Some(e);
            return;
        }
        let pfx = self.opts.symbol_prefix.clone();
        let pfx_upper = pfx.to_uppercase();
        let guard = format!(
            "{pfx_upper}{}_H",
            crate::ffi::module_tag("INLINE", &self.module.name).to_uppercase()
        );
        if self.opts.header_inline {
            let _ = writeln!(
                self.c,
                "/* @generated by laserc --emit-inline-header (LLP 0014 §2 A3) — static inline C11 handlers for `{}` */",
                self.module.name
            );
            let _ = writeln!(self.c, "#ifndef {guard}\n#define {guard}\n");
        }
        if self.opts.external_rt_h {
            self.c.push_str("#include \"laser_rt.h\"\n\n");
        } else {
            self.c.push_str(LASER_RT_H);
            self.c.push('\n');
        }

        crate::ffi::guard_width(&mut self.c, self.module);
        let prelude_end = self.c.len();
        if self.page_constructor.is_some() {
            self.c.push_str(include_str!("pages.c.in"));
        } else if self.paged {
            self.c.push_str(crate::paged::VIEW);
        }

        // 0. Emit inline `FixedArray[T, N]` wrapper structs (`LLP 0016 §1.5`, zero heap alloc).
        for (elem, len) in collect_fixed_arrays(self.module) {
            let name = format!("LaserFixed_{}_{}", scalar_tag(elem), len);
            let ety = c_ty(Ty::Scalar(elem), self.module);
            let _ = writeln!(
                self.c,
                "#ifndef LASER_FIXED_TY_{name}\n#define LASER_FIXED_TY_{name}\ntypedef struct {{ {ety} data[{len}]; }} {name};\n#endif"
            );
        }
        self.c.push('\n');

        // 1. Emit record, slab, and sum declarations in topological dependency order (`aggregate_order`)
        //    so mutually nested `record`-in-`sum` and `sum`-in-`record` compile in strict C11!
        crate::ffi::emit_aggregates(
            &mut self.c,
            self.module,
            &pfx_upper,
            self.opts.header_inline,
            false,
        );

        if !self.script_context && !self.opts.header_inline {
            crate::ffi::outcome_aliases(&mut self.c, self.module, &pfx);
            crate::ffi::imported_outcomes(&mut self.c, self.module, &pfx);
        }

        // 2a. Emit module-scope ROM byte arrays (`LLP 0015.000 §1`, Fable Pass 2 #4):
        //     private `const` -> `static const uint8_t`, `pub const` -> non-static `const uint8_t`
        //     + `extern const uint8_t` in importing modules!
        for c in &self.module.consts {
            if let ConstVal::RomBytes(ref bs) = c.value {
                let qual = if c.is_pub { "" } else { "static " };
                let sz = bs.len().max(1);
                let lits: Vec<String> = bs.iter().map(|b| format!("{b}u")).collect();
                let _ = writeln!(
                    self.c,
                    "{qual}const uint8_t {pfx}{}_{}[{sz}] = {{{}}};",
                    crate::ffi::module_tag("rom", &self.module.name),
                    c.name,
                    if lits.is_empty() { "0u".into() } else { lits.join(", ") }
                );
            }
        }
        for r in &self.module.imported_roms {
            let sz = (r.len as usize).max(1);
            let _ = writeln!(
                self.c,
                "extern const uint8_t {pfx}{}_{}[{sz}];",
                crate::ffi::module_tag("rom", &r.defining_mod),
                r.name
            );
        }
        if !self.module.consts.is_empty() || !self.module.imported_roms.is_empty() {
            self.c.push('\n');
        }

        // @ref LLP 0046.022#revised-mechanism — share the caller's
        // declared record type. Never mix static and extern declarations.
        if let Some((_, text)) = copy {
            self.c.push_str(text);
        }

        // 2b. Emit external prototypes for imported functions from sibling `.lsri` modules.
        for imp in &self.module.imported_fns {
            if copy.is_some_and(|(name, _)| imp.name == name) {
                continue;
            }
            let Some(abi) = self.import_abi(&imp.name) else {
                self.unbound = Some(format!("unbound imported call {}", imp.name));
                return;
            };
            let callback = abi.context();
            let linkage = if matches!(abi, ImportAbi::Host) { "static" } else { "extern" };
            let head = format!("{linkage} uint32_t {}{}(", abi.prefix(), imp.name);
            self.c.push_str(&head);
            if callback {
                self.c.push_str("void *");
            }
            let mut first = !callback;
            for (pname, pmode, pty, _) in &imp.params {
                if !first {
                    self.c.push_str(", ");
                }
                first = false;
                let ty = c_param_ty(*pty, *pmode, self.module);
                if self.script_context {
                    self.c.push_str(&ty);
                } else {
                    self.c
                        .push_str(&crate::names::prototype_arg(ty, pname, self.module));
                }
            }
            if imp.ret_ty != Ty::Scalar(ScalarTy::Unit) {
                if !first {
                    self.c.push_str(", ");
                }
                first = false;
                let _ = write!(self.c, "{} *out_ret", c_ty(imp.ret_ty, self.module));
            }
            if first {
                self.c.push_str("void");
            }
            self.c.push_str(");\n");
        }
        if !self.module.imported_fns.is_empty() {
            self.c.push('\n');
        }

        // 3. Emit forward prototypes for all functions (omitting private `test_*` in header-inline mode).
        for f in &self.module.functions {
            if self.page_constructor == Some(f.id) ||
                (self.opts.header_inline && !f.export_abi && f.name.starts_with("test_")) {
                continue;
            }
            self.emit_fn_sig(f);
            self.c.push_str(";\n");
        }
        self.c.push('\n');

        // 4. Emit function definitions (matching prototype filter).
        for f in &self.module.functions {
            if self.page_constructor == Some(f.id) ||
                (self.opts.header_inline && !f.export_abi && f.name.starts_with("test_")) {
                continue;
            }
            self.emit_fn_def(f);
        }
        // @ref LLP 0038.010#square-root — only require the builtin when
        // the emitted bodies use it, including filtered inline headers.
        // @ref LLP 0040.000#numeric-conversions — keep unrelated modules
        // and their shared freestanding runtime header byte-stable.
        if self.uses_numeric {
            self.c.insert_str(prelude_end, include_str!("numeric.c.in"));
        }
        if self.uses_portable_scalar {
            self.c
                .insert_str(prelude_end, include_str!("portable_scalar.c.in"));
        }
        if self.uses_remainder {
            self.c
                .insert_str(prelude_end, include_str!("remainder.c.in"));
        }
        if self.uses_sqrt {
            self.c.insert_str(prelude_end, r#"#if !defined(__has_builtin)
#error "floating-point square root requires Clang builtin detection"
#elif !__has_builtin(__builtin_elementwise_sqrt)
#error "floating-point square root requires Clang with __builtin_elementwise_sqrt"
#endif
"#);
        }
        if self.opts.header_inline {
            let _ = writeln!(self.c, "#endif /* {guard} */");
        }
    }

    pub(crate) fn output_slot(&self, f: &IrFunction) -> Option<LocalId> {
        self.prefix_output.filter(|(id, _)| *id == f.id).map(|(_, slot)| slot)
    }

    fn emit_fn_sig(&mut self, f: &IrFunction) {
        // @ref LLP 0036.002#revised-trial-without-syntax — use the same hint
        // on both declarations without touching the status or output arguments.
        let linkage = if self.copied_data.is_some() {
            if self.inline_records.contains(&f.id) { "static LASER_ALWAYS_INLINE " } else { "static " }
        } else if self.asm_bodies.get(&f.name).is_some_and(|body| body.keep_bridge) {
            // @ref LLP 0046.011#revision — keep one inspectable enclosing bridge.
            if f.export_abi { "__attribute__((noinline)) " } else { "static __attribute__((noinline)) " }
        // @ref LLP 0046.016#proposal — private inline blocks use the same
        // attribute on the declaration and definition at every native site.
        } else if self.opts.header_inline
            || (!f.export_abi && (self.asm_bodies.contains_key(&f.name)
                || self.inline_records.contains(&f.id)))
        {
            "static LASER_ALWAYS_INLINE "
        } else if f.export_abi && self.inline_records.contains(&f.id) {
            // @ref LLP 0046.010#revision — C inline linkage can drop the external definition.
            "__attribute__((always_inline)) "
        // @ref LLP 0041.004#conversions — a private cast relies on its
        // checked caller, including with the Wasm export-all default.
        // @ref LLP 0046.040.002.000#review-revision — callers
        // accepting storage must enter through the disjointness checks.
        // @ref LLP 0049.010.000#one-body-for-proof-and-emission — a checked
        // import stays local even when ordinary private symbols are exposed.
        } else if self.private_host
            || (self.module.closed_calls && f.is_contract_copy())
            || (self.validated_calls && !f.export_abi && !f.params.is_empty())
        {
            "static "
        } else if f.export_abi || (!self.opts.static_internal && self.module.pointer_width.is_none()) {
            ""
        } else {
            "static "
        };
        let pfx = &self.opts.symbol_prefix;
        let _ = write!(self.c, "{linkage}uint32_t {pfx}{}(", f.name);
        if self.script_context {
            self.c.push_str("void *laser_ctx");
        }
        let mut first = !self.script_context;
        for &pid in &f.params {
            if !first {
                self.c.push_str(", ");
            }
            first = false;
            let l = &f.locals[pid.0 as usize];
            if self.output_slot(f) == Some(pid) {
                let _ = write!(self.c, "{} laser_output", c_param_ty(l.ty, l.mode, self.module));
            } else if self.paged && matches!(l.ty, Ty::Arena(_)) {
                let qual = if l.mode == laser_syntax::ParamMode::In { "const " } else { "" };
                let _ = write!(self.c, "{qual}LaserPageView *l_{}", l.id.0);
            } else {
                let _ = write!(self.c, "{} l_{}", c_param_ty(l.ty, l.mode, self.module), l.id.0);
            }
        }
        if f.ret_ty != Ty::Scalar(ScalarTy::Unit) {
            if !first {
                self.c.push_str(", ");
            }
            first = false;
            let _ = write!(self.c, "{} *out_ret", c_ty(f.ret_ty, self.module));
        }
        if first {
            self.c.push_str("void");
        }
        self.c.push(')');
    }

    fn emit_fn_def(&mut self, f: &IrFunction) {
        if let Some(native) = self.asm_bodies.get(&f.name).cloned() {
            self.c.push_str(&native.prelude);
            if let Some(name) = native.reference {
                let mut reference = f.clone();
                reference.name = name;
                reference.export_abi = false;
                self.emit_fn_def(&reference);
            }
            self.emit_fn_sig(f);
            self.c.push_str(" {\n");
            self.c.push_str(&native.body);
            self.c.push_str("}\n\n");
            return;
        }
        self.emit_fn_sig(f);
        self.c.push_str(" {\n");

        // @ref LLP 0036.003#revised-boundary — ordinary code can only see
        // a length. A missed alias or load cannot compile as a slice access.
        if let Some(slot) = self.output_slot(f) {
            let _ = writeln!(self.c, "    struct {{ uint32_t len; }} l_{} = {{laser_output.len}};", slot.0);
            let _ = writeln!(self.c, "    (void)l_{};", slot.0);
            self.c.push_str("    uint32_t laser_written = 0, laser_result = 0;\n");
        }

        // Track live `AffineRaii` locals with droppable C storage (`Arena*`/`Pool`, directly or
        // nested inside `Record`/`Sum`) so trap exits clean them up cleanly!
        let defs = self.module.type_defs();
        let owned_affine: Vec<LocalId> = f
            .locals
            .iter()
            .filter(|l| {
                (!l.is_param || l.mode == laser_syntax::ParamMode::Move)
                    && defs.has_droppable_storage(l.ty)
            })
            .map(|l| l.id)
            .collect();
        self.fn_has_affine_locals = !owned_affine.is_empty();
        self.fn_used_trap_label = false;
        self.error_cleanup_map.clear();
        self.error_cleanup_order.clear();

        // Buffer the function body so `_trap_code` is emitted ONLY if `_laser_trap:` is actually
        // referenced (zero `-Wunused-variable` warnings when Lean deletes all traps!), and emit
        // `(void)l_N;` for non-param locals that are never read (zero `-Wunused-but-set-variable`)!
        let read_locals = f.runtime_reads();

        let outer_c = std::mem::take(&mut self.c);
        // @ref LLP 0040.002.000#trial-contract — a foreign row loan is
        // checked once on entry, before any output initialization.
        let ordinary_rows = self.module.closed_calls
            && f.params.iter().any(|p| match f.locals[p.0 as usize].ty {
                Ty::RowEdit(_) => true,
                Ty::SlabView(id) => self.module.record(id).layout_kind != LayoutKind::SlabIbslV1,
                _ => false,
            });
        // @ref LLP 0046.042#revision — selecting a loop can reorder
        // loads across stores. Check the disjoint-edit assumption at
        // the foreign boundary even with a verified caller mask.
        if (f.export_abi && (self.opts.force_all_checks || ordinary_rows
            || self.check_reverse_exports || self.validated_calls))
            || (self.validated_calls && self.trial_entry == Some(f.id))
        {
            self.emit_export_disjointness_checks(f);
        }

        // Zero-initialize `out` Copy pointer params at function entry so partial/trap paths
        // never expose uninitialized bits (`LLP 0017.000 §1.1`).
        for &pid in &f.params {
            let l = &f.locals[pid.0 as usize];
            if l.mode == laser_syntax::ParamMode::Out && self.param_passing(pid, f) == ParamPassing::MutPtr {
                let _ = writeln!(self.c, "    memset(l_{}, 0, sizeof(*l_{}));", pid.0, pid.0);
            }
        }

        // @ref LLP 0035.001#closed-outcomes — reject an unrecognized
        // foreign tag before executing user statements or contracts.
        if f.export_abi {
            for &pid in &f.params {
                let l = &f.locals[pid.0 as usize];
                if let Ty::Sum(id) = l.ty && self.module.sum(id).is_fieldless() {
                    let count = self.module.sum(id).variants.len();
                    let access = if self.param_passing(pid, f).is_ptr() { "->" } else { "." };
                    let tr = self.emit_trap_return("LASER_TRAP_CONTRACT", f);
                    let _ = writeln!(self.c, "    if (l_{}{access}tag >= {count}u) {{ {tr} }}", pid.0);
                }
            }
        }

        // Entry `requires:` boundary checks (fail-closed, ISO C11 UB-free short-circuit lowering,
        // ALWAYS emitted on exported entry points — `LLP 0019.000 §1.2`).
        if f.export_abi || self.opts.force_all_checks {
            for req in &f.requires {
                let ok_id = self.next_tmp();
                let ok_var = format!("_cok_{ok_id}");
                let _ = writeln!(self.c, "    bool {ok_var} = true;");
                let cond = self.emit_contract_expr_checked(req, f, None, &ok_var, 1);
                let tr = self.emit_trap_return("LASER_TRAP_CONTRACT", f);
                let _ = writeln!(self.c, "    if (!{ok_var} || !({cond})) {{ {tr} }}");
            }
        }

        // Emit body statements.
        if self.walk_for(f).is_some() {
            self.c.push_str("    uint64_t laser_covered = 0;\n");
        }
        self.emit_stmts(&f.body, f, 1);
        let body_c = std::mem::replace(&mut self.c, outer_c);

        if self.fn_used_trap_label {
            self.c.push_str("    uint32_t _trap_code = LASER_OK;\n");
        }
        if !self.error_cleanup_order.is_empty() {
            self.c.push_str("    uint32_t _error_code = LASER_OK;\n");
        }

        // @ref LLP 0040.002.001#revised-trial — keep backing types
        // local even when two generated inline headers share a caller.
        let mut row_arrays = std::collections::BTreeSet::new();
        // Zero-initialize non-param locals (Alive2 `undef`-free rule!).
        for l in &f.locals {
            if l.is_param {
                continue;
            }
            let ty_s = c_ty(l.ty, self.module);
            if let Ty::FixedRows { row, len } = l.ty
                && row_arrays.insert((row, len))
            {
                let elem = &self.module.record(row).name;
                let _ = writeln!(self.c, "    {ty_s} {{ {elem} data[{len}]; }};");
            }
            if ty_s == "void" {
                continue;
            }
            if matches!(l.ty, Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_)) {
                let _ = writeln!(
                    self.c,
                    "    {ty_s} l_{}; l_{}.data = NULL; l_{}.len = 0u; l_{}.cap = 0u; l_{}.desc.drop_fn = NULL;",
                    l.id.0, l.id.0, l.id.0, l.id.0, l.id.0
                );
            } else if matches!(l.ty, Ty::Pool(_)) {
                let _ = writeln!(
                    self.c,
                    "    {ty_s} l_{}; l_{}.heap_block = NULL; l_{}.len = 0u; l_{}.cap = 0u; l_{}.bump_next = 0u; l_{}.free_top = 0u; l_{}.desc.drop_fn = NULL;",
                    l.id.0, l.id.0, l.id.0, l.id.0, l.id.0, l.id.0, l.id.0
                );
            } else {
                let _ = writeln!(self.c, "    {ty_s} l_{} = {};", l.id.0, c_zero_init(l.ty));
            }
            if !read_locals.contains(&l.id) {
                let _ = writeln!(self.c, "    (void)l_{};", l.id.0);
            }
        }

        self.c.push_str(&body_c);
        if self.output_slot(f).is_some() {
            self.c.push_str("    return LASER_TRAP_CONTRACT;\nlaser_publish:\n");
            self.c.push_str("    if (laser_result != 0 && laser_result != laser_written) return LASER_TRAP_CONTRACT;\n");
            self.c.push_str("    *out_ret = laser_result;\n    return LASER_OK;\n");
        }

        if f.ret_ty == Ty::Scalar(ScalarTy::Unit) {
            self.c.push_str("    return LASER_OK;\n");
        }
        if self.fn_used_trap_label {
            self.c.push_str("_laser_trap:\n");
            let rev: Vec<LocalId> = owned_affine.into_iter().rev().collect();
            self.emit_explicit_drops(&rev, f, 1);
            self.c.push_str("    return _trap_code;\n");
        }
        // @ref LLP 0027.000#summary — shared error-cleanup labels emitted in deterministic
        // ascending numeric order (`_laser_error_0`, `_laser_error_1`, ...) for identical
        // ordered droppable local sets.
        let cleanups = std::mem::take(&mut self.error_cleanup_order);
        self.error_cleanup_map.clear();
        for (label, drops) in cleanups.into_iter().enumerate() {
            let _ = writeln!(self.c, "_laser_error_{label}:");
            self.emit_explicit_drops(&drops, f, 1);
            self.c.push_str("    return _error_code;\n");
        }
        self.c.push_str("}\n\n");
    }

}
