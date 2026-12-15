# LLP 0032 — Post-Phase-16 Empirical Reassessment: What Remains to Make Laser v2 Complete & Excellent?

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Codegen, Sunfish, CLI, Ibex3
**Author:** Charlie Cheever (with Antigravity)
**Date:** 2026-12-12
**Related:** [LLP 0031](0031-post-phase-15-empirical-reassessment-and-phase-16-options.research.md), [LLP 0031.000](0031.000-phase-16-plan.rfc.md), [LLP 0011](0011-laser-v2-ibex3-systems-partner.rfc.md), [LLP 0011.000](0011.000-laser-v2-core-spec.spec.md), [LLP 0021](0021-laser3-in-ibex3.rfc.md)

---

## 1. Empirical Baseline at `ccheever/laser@ca1f917c` & `expo/ibex@fd7712a` (`[observed]`)

All 16 phases of Laser v2 have landed with **`0` lines touched in `lean/` since Phase 6**, **15 merged PRs into `expo/ibex`** (every single one 7/7 CI green, `-83` net prod `unsafe` tokens removed in Phases 12–16, **zero handwritten SIMD intrinsics remaining** across `ibex-seam` + `ibex-bc` + `ibex-vm`), and **100% passing tests** across every workspace crate, `target_a1_seam`, `target_a2_ibc` (`0.941×–0.947×` Rust on real compiled JS, `7,631/7,631` differential parity), `target_b_edge_router` (`GATE32_SIM_OK`, `1,000` seeds, `56,094` swarm reqs, `10,000` leak-sweep conns, `11/11` coverage), `target_c_exact_drawer` (`74/74` Lean, `1,273 B` Brotli, 14/14 4-way Wasm32/native parity), and freestanding `wasm32`.

An empirical end-to-end excellence audit of `ccheever/laser@ca1f917c` surfaced **6 concrete, verifiable remaining defects / gaps** between "works great" and **"complete and genuinely excellent"**:

1. **Defect 1 — `laser fmt` silently deletes all `//` comments (`[observed]`):**
   - `crates/laser-syntax/src/fmt.rs` line 3 claims *"Guarantees `fmt(fmt(src)) == fmt(src)` (idempotent) and preserves comments cleanly."*
   - In reality, `format_source` walks ONLY `parsed.ast` and discards every `TokenKind::Comment` token in `parsed.cst.tokens`! Running `laser fmt examples/http_head.lsr --stdout` silently deletes the header comment, and `laser fmt --check` currently fails on **20/20** `.lsr` files in the repo (`examples/`, `std/`, `targets/*/laser/`).
   - For an agent-native language whose rules require `// @ref LLP ...` citations in code and zero-knob formatting (`LLP 0011.000 §2`), a comment-destroying formatter is a real user-facing bug.

2. **Defect 2 — `examples/http_head.lsr` (our flagship `AGENTS.md` onboarding example) is the ONLY `.lsr` file in the entire repository below 100% Lean certification (`8/10` sites, `[observed]`):**
   - Every single `std/` module (`fmt_bytes 24/24`, `sha256 121/121`, `utf8 45/45`) and every target (`A1 101/101`, `A2 743/743`, `A3 11/11`, `A4 153/153`, `B 254/254`, `C 74/74`, `examples/slab_scan 5/5`) is **100.0% Lean-certified** (`0` checks emitted).
   - ONLY `examples/http_head.lsr` fails `2/10` sites under `laser verify --lean` (`site #1` and `site #2` on `rx_buf.at(pos - 1)` after `if pos == 0 { return ... }`, plus a `LEAN_CUTPOINT_FAIL` note on `path_off + path_len <= pos`), because `witness_stmt.rs`'s `IrStmt::If` join does not recognize `if pos == 0 { return ... }` -> `pos >= 1` via `pos != 0 && pos >= 0` (since `Checker.lean`'s `condHyps (.eq l r) false` returns `[]`!). Fixable cleanly with `0` lines in `lean/` (either by lowering `pos == 0` -> `pos <= 0` when `u32`/`u64` in `witness_expr::ser_cond` / `cond_to_hyps` OR checking `pos < 1` — and even better, fixing `witness_expr.rs` so unsigned `x == 0` in `ser_cond` emits `(le x 0)`! Wait: let's check soundness: for unsigned `x: u32|u64|u8|usize`, `x >= 0` ALWAYS holds, so `x == 0` is mathematically equivalent to `x <= 0`, and `!(x <= 0)` gives `x >= 1` directly in Lean's existing `condHyps (.le l r) false` with **0 lines changed in `lean/`**!).

3. **Defect 3 — CLI Multi-File & Query Hygiene Gaps (`[observed]`):**
   - `laser query facts/layout/checks`, `laser spec-lock`, and `laser audit` call `elaborate_source` directly and fail on any multi-file program with `use` imports (unlike `laser check`, `laser verify`, `laser build`, and `laser test`).
   - `laser query layout` only searches `m.records`, never `m.sums`, and doesn't report `ownership` (`Copy`/`AffineRaii`/`LinearProtocol`).
   - `laser verify --lean` returns exit code `0` even when `lean_approved_sites < lean_total_sites` (`examples/http_head.lsr` returned `ok: true` with `8/10` Lean sites!) when `certify: bounds_eliminated, no_trap` is declared!
   - `laser --help` omits `--lean`, `--emit-inline-header`, and `--target=wasm32` flags that already exist in `build_cmd.rs` and `verify_cmd.rs`.

4. **Defect 4 — Structural File-Cap Headroom (`[observed]`):**
   - `crates/laser-ir/src/laws.rs` grew to `1,406` LOC after Step 16.2 (`94` LOC from the `1,500`-LOC hard cap).
   - `crates/laser-verify/src/verify_t1.rs` sits at `1,289` LOC, `crates/laser-emit-c/src/rt_h.rs` at `1,247` LOC. Splitting `laws.rs` cleanly (e.g. extracting statement/container/control-flow law helpers into `laws_stmt.rs` or moving lock helpers) brings every compiler source file comfortably under `1,150` LOC.

5. **Gap 5 — Remaining High-Value `laser3` Consolidation Pieces (`docs/laser3-handoff.md`, `[observed]`):**
   - **5A. Incremental Resident Builder (`laser worker`, `crates/laser-sunfish/src/worker*.rs` — `~1,100` LOC core + tests, pure Clang driver mode without needing `resident.cpp`/LLVM C++ headers):** Keeps the checked module graph warm across edits in one stdio session with explicit `Build` / `Replay` / `Audit` requests, reachability-pruned native emission, interface-boundary early cutoff, independent dual-Clang audit comparison, and full invalidation/recovery tests (`worker/tests.rs`). This directly fulfills `rules/RULES.md`'s `< 15 s` incremental rebuild and fast agent edit loop!
   - **5B. Pure Builtin Fast Byte & SHA-256 Acceleration (`bytes_eq`, `bytes_find_byte`, `sha256_blocks` — `0` lines in `lean/`, `0` new `IrStmt`s!):** In `laser3`, `byte_query` and `sha256_blocks` were added as new `IrStmt`s touching 12 files + `rt_h.rs`; on `main`, we already have the typed pure builtin registry (`crates/laser-ir/src/builtins.rs`)! Wait: `bytes_eq(Slice[u8], Slice[u8]) -> bool` and `bytes_find_byte(Slice[u8], u8) -> u32` (bounded `[0, slice.len]`) or `std.fmt_bytes` / `std.sha256` optimizations: note `std/sha256.lsr` is already `121/121` Lean and `6,931 B` Wasm32, and `ibex-vm` already has `v256` `find_byte`. Adding `laser_rt_bytes_equal` / `laser_rt_find_byte` to `rt_h.rs` changes `laser_rt.h` in `expo/ibex` (forcing another `ibex` sync PR) — so we should weigh whether `rt_h.rs` changes are worth it vs keeping `rt_h.rs` lean and keeping `expo/ibex` synced cleanly.

6. **Gap 6 — Top-Level Documentation & Ratification Readiness (`[observed]`):**
   - `README.md`, `llp/0000-fire.explainer.md`, and `docs/beam-quickstart.md` still describe Laser v2 as *"Phase 1 / Phase 2"* (missing Phases 3–16: Lean 4 cutpoint checker, 4-arm `--eval-trace`, `wasm32`, `Target B` DST, `Target C` Caltrain drawer, `Arena.clear()`/`Arena.fill()`, `v128`/`v256` Two-TU AVX2, compositional aggregate ownership, and 15 merged `expo/ibex` PRs).

---

## 2. Candidate Roadmap to "Complete & Excellent"

### Phase 17 — Compiler & Tooling Excellence (`0` Lines in `lean/`)
- **Step 17.0:** Modularize `crates/laser-ir/src/laws.rs` (`1,406 -> ~850` LOC) so every compiler Rust file sits well under `1,300` LOC (and split `verify_t1.rs` if warranted).
- **Step 17.1:** Fix `examples/http_head.lsr` to **100% Lean (`10/10` sites, `0` checks emitted)** with **`0` lines in `lean/`**:
  - In `crates/laser-verify/src/witness_expr.rs`, serialize unsigned `x == 0` / `0 == x` (and `x != 0`) using `(le x 0)` / `(not (le x 0))` (mathematically identical for all unsigned `u8`/`u32`/`u64`/`usize`, sound against `Semantics.lean` and `--eval-trace`!), unlocking `!(pos == 0) => pos >= 1` for EVERY Beam program automatically!
  - Fix the 3-var loop invariant `path_off + path_len <= pos` in `examples/http_head.lsr` (or keep it inductive cleanly in Octagons) so **`100%` of every `.lsr` file in `examples/`, `std/`, and `targets/` is 100.0% Lean-certified (`0` residuals, `0` checks emitted)**!
- **Step 17.2:** Make `laser fmt` **strictly comment-preserving & idempotent** (`fmt(fmt(src)) == fmt(src)`, preserving every `//` line/trailing comment from `parsed.cst.tokens` with zero comment loss!), add regression tests across comments in items/blocks/exprs, and verify `laser fmt --check` stability across all `.lsr` files.
- **Step 17.3:** Close all CLI multi-file & strictness gaps:
  - Support multi-file `use` imports + `--std-dir` uniformly in `laser query facts|layout|checks`, `laser spec-lock`, and `laser audit`;
  - Extend `laser query layout` to inspect both `record` AND `sum` types and report `ownership` (`Copy`/`AffineRaii`/`LinearProtocol`);
  - Make `laser verify --lean` fail closed (exit code `1`, `ok: false`) when a `certify: bounds_eliminated` / `certify: no_trap` function has unapproved Lean sites or failed cutpoints;
  - Document all flags (`--lean`, `--emit-inline-header`, `--target=wasm32`, `--symbol-prefix`) in `laser --help` and add CLI end-to-end integration tests!

### Phase 18 — Incremental Resident Builder (`laser worker`) & Final Consolidation (`0` Lines in `lean/`)
- **Step 18.0:** Port `laser3`'s pure-Rust incremental `Worker` (`crates/laser-sunfish/src/worker.rs`, `roots.rs`, `codegen.rs`, `native.rs`, `tests.rs` — NO external C++/LLVM `resident.cpp` build dependency, keeping `laserc` 100% zero-external-crate!) + `laser worker` CLI subcommand (`Build` / `Replay` / `Audit` over JSONL stdio) with full invalidation, interface-boundary early cutoff, reachability-pruned emission, and independent dual-Clang audit verification tests.
- **Step 18.1:** Evaluate & decide via panel whether to port `sha256_blocks` / `Slice.equals` (`16.C`) OR defer permanently (since `std/sha256.lsr` is already 100% Lean + 6.9 KiB Wasm32 and `ibex-vm` has full AVX2 `v256` SIMD without bloating `laser_rt.h`), sync `expo/ibex` ONLY if `laser_rt.h` or generated C bodies change (otherwise leave `expo/ibex` clean and zero-churn!), and update `README.md`, `llp/0000-fire.explainer.md`, and `docs/beam-quickstart.md` to accurately reflect Laser v2's complete verified state.

---

## 3. Focused Panel Questions

1. **Q1 (Completion Roadmap):** Are Phase 17 (file-cap headroom, unsigned `x == 0` -> `x <= 0` Lean witness fix for 100% Lean across every `.lsr` file, comment-preserving `laser fmt`, CLI multi-file/strict-`--lean` closure) and Phase 18 (zero-dep `laser worker` incremental stdio builder + `README`/`quickstart` truth update) the right final two phases to call Laser v2 "complete and excellent"? Is there any fundamental soundness, verification, or ergonomics gap we missed?
2. **Q2 (Unsigned `x == 0` -> `(le x 0)` Witness Lowering):** Is lowering unsigned `x == 0` (and `0 == x`) to `(le x 0)` in `witness_expr.rs` (`ser_cond` + `cond_to_hyps`) 100% sound with respect to Lean `Semantics.lean` and `--eval-trace` 4th-arm parity (with `0` lines in `lean/`)? Are there any signed-type or cast traps to guard against?
3. **Q3 (`laser3` `worker` vs `sha256_blocks`/`Slice.equals`):** Should Phase 18 port `laser worker` (pure-Rust Clang driver + PCH + independent `Audit`, no C++ `resident.cpp`), and should we **skip** `sha256_blocks`/`Slice.equals` (to avoid bloating `laser_rt.h` and forcing unnecessary `expo/ibex` churn) or port them?
4. **Q4 (`laser fmt` Comment Preservation):** What is the cleanest, bug-free design for comment-preserving `laser fmt` given our existing lossless `Cst` (`parsed.cst.tokens` with exact byte `Span`s)?
