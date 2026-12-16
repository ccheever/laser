# LLP 0041, Final four proposals — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the port research, examples and measurements. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/language144.txt, SHA-256 20b7c11f0f9897a60a6d4acd872c43ffc543b26f209dae91c73fbd9063e6924c

### Design Review: LLP 0041 and RFCs 0041.000–0041.003

**Scope:** Evaluates readiness for bounded compiler trials only; does not ratify any RFC or authorize production adoption.

#### 1. Critique of LLP 0041
LLP 0041 is strongest where it is skeptical: leaf-function counts do not measure replacement progress, and no port has achieved speed parity with *tuned* Rust across primary workloads (Drift regressed 24–30%; music trailed improved Rust by +13.74% with CI spanning zero; boxed floats trailed by 4.9–9.1%; decimal parsing trailed Rust `std`).

Two gaps weaken the synthesis:
- **Unmeasured prioritization:** Ordering is an explicit judgment call. While 0041.000 and 0041.003 fix executed soundness bugs, 0041.001 rests on weak authoring counts (25/30 game locals are `0.0/1.0/0.5/2.0`; the 150-constant Rust regex scan counts name occurrences, not uses or productivity).
- **Speed vs. equal Rust untouched:** None of the four RFCs addresses the integrated performance regressions (Drift’s 24–30%, small-budget overhead, row copies).

**Before parallel porting:** After fixing 0041.000 and 0041.003, diagnose the 24–30% Drift regression (likely ABI/call-boundary or record materialization overhead) and lock per-subsystem paired-vs-tuned-Rust baselines plus ownership/credit/trap contracts. Do not delay porting for 0041.001.

#### 2. RFC Verdicts & Must-Fix Items

**LLP 0041.000 (Constant Checks) — Verdict: Approve for bounded trial (must-fix first).**
Probes prove severe soundness failures (`u8=256→0`, `bool=7→true`, `u32::MAX+1→0`, `1<<32→0`, `lean_total_sites: 0`).
- **Must-fix:**
  1. *Suppress cascades:* `Item::Const` omits failed constants from `const_by_name`, triggering later `LSR0102` errors and violating single-root-cause diagnostics. Insert a poisoned sentinel.
  2. *Unary negation & shifts:* Handle parenthesized signed minima (`-(2147483648)`) before inner `Expr::Int` bounds checks; explicitly specify literal shift-count typing/bounds (e.g., negative literals on unsigned LHS).
  3. *`Byte` vs. `u8` hashing:* `compute_lsri_bytes` hashes `ConstVal::Byte` (`u8=`) differently from `ConstVal::Int` (`i=`); test that preserving `Byte` aliases preserves `.lsri` digests.
  4. *Cache invalidation:* Verify a warm cache from the prior compiler rejects previously accepted invalid constants.

**LLP 0041.003 (Explicit Integer Widths) — Verdict: Approve for bounded trial (must-fix first).**
Executed Arm64/Wasm32 divergence (`4294967296` vs. `0`) and Clang `size_t*`/`uint64_t*` failure prove `usize` is unsound. Blocking it cleanly supersedes 0041.000’s constant-only subset.
- **Must-fix:**
  1. *Audit implicit `usize`:* Verify no built-in, slice length, loop index, or conversion leaks `ScalarTy::Usize` into user types or C codegen; confirm whether `isize` exists and needs identical rejection.
  2. *Cache & Beam replay:* Test warm-cache invalidation on prior `usize` artifacts and Beam imports.
  3. *Wasm cost:* Since `u64` can cost more than `u32` on Wasm32, ensure ported kernels evaluate `u32` where bounds permit.

**LLP 0041.001 (Named Floating Literals) — Verdict: Revise before trial (defer behind porting).**
The final scope contradicts itself: rejecting double-rounding-sensitive decimals and nonzero underflow for `const` diverges from ordinary `let` literals (`Expr::Float`), breaking local-to-const parity.
- **Must-fix:**
  1. *Resolve parity split:* Apply ambiguity/underflow checks to both `const` and `let`, or match local literal semantics exactly.
  2. *Bit-exact hashing & contracts:* Hash raw IEEE bits (`u32`/`u64`) in `.lsri` so `-0.0` and `+0.0` stay distinct; define contract lowering up front rather than conditionally.
  3. *Keep/withdraw test:* Counting edited sites on just `CELL` and `FIELD` is too weak to justify permanent syntax; require measurable clarity/maintenance gains without binary drift.

**LLP 0041.002 (Restricted K Import Diagnostics) — Verdict: Approve for bounded trial (low priority, must-fix first).**
Sound ergonomics fix with strong privacy rules and zero runtime/ABI cost.
- **Must-fix:**
  1. *Shared predicate & no cascade:* Drive `restrict_interface` and diagnostics from one predicate; ensure rejected imports do not trigger spurious `LSR0202` unused-import errors in `elaborate_one`.
  2. *Privacy under parallel/warm builds:* Verify immutable in-memory metadata stays out of `.lsri`/cache keys and that private-to-public, public-to-private, and private-ABI-export cases remain indistinguishable from missing symbols across `workers > 1` waves.
