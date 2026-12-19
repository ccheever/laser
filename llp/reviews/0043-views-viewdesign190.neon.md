# LLP 0043.043.000, Returning one borrowed window — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/viewdesign190.txt, SHA-256 b9dd5facdc27079f74b2a444851016cb2e2b16cd353e9c0361c86793a1840b12

**Disposition & Scope:** **Conditional Accept** as a bounded v1 replacing 0043.043.000’s withdrawn inference. Keeping `from` explicit, private, read-only, single-root, and backed by typed-IR provenance fixes Beam’s Law 1a soundness hole without expanding K’s borrow model. Scope must also specify handling of discarded `from`-call results (`dst == None`) and whether recursive `from` calls are rejected in v1.

**Decisive Objections:**
1. **Call-site lock-release ordering:** `laws.rs` currently skips `release_temp_arg_view_locks` whenever `dst` is non-`FirstClass`. Releasing non-projected temporary arguments *must* run *after* attaching `ActiveLock { root: proj_arg, view: Some(dst) }`; otherwise `pick(a: x.tail(1), b: x.tail(2))` risks leaking `b`’s lock or breaking `x`’s parent chain in `release_chain`.
2. **`loan_ends.rs` gating:** Adding `IrStmt::Call` to `derived` must require `!is_temp || derived.contains(proj_arg)` (matching `SliceTail`/`SliceTake`), else a `from` call over an unmodeled temp or explicit `with` could prematurely shorten a lexical lock.
3. **Discarded results & `is_try`:** If a `from` call’s result is discarded, all temporary argument locks (including `proj_arg`) must be released immediately (or discards rejected). Calls with `is_try` must not leak locks on the error path.

**Concrete Tests:**
- *Same-root alias + extra temp:* `let v = pick(a: x.tail(1), b: x.tail(2))`; mutating `x` while `v` or `w = v.tail(1)` is live must fail (`LSR1003`); mutating an unrelated `y` passed as `b` must succeed.
- *Discarded call:* `window(data: x.tail(1), offset: 0); x[0] = 1` (must either release `x`’s lock or reject the discard).
- *Explicit `with`:* `with v = window(data: x, offset: 0): ...` must retain the lexical lock past `v`’s last use.
- *Beam soundness:* Beam `project` returning another parameter, a local `FixedArray`, a literal, or a branch join of two roots must fail (`LSR1002`).
- *Verification fail-closed:* `ensures result.len == 2` with `.take(1)` rejected by Lean; valid caller `v[0]`, `v[1]` verified with zero residual bounds checks.

**Rust Comparison & Speed Opportunities:**
Comparing against Rust’s `fn window(s: &[u8], off: usize) -> &[u8]` is asymmetric: Rust has NLL and `&mut` elision, but depends on LLVM inlining to elide bounds checks. K’s `ensures result.len == 2` proves caller bounds statically *even across non-inlined calls*. Benchmark both inlined and `#[inline(never)]` Rust baselines.
*Speed:* Mark private `from` helpers `alwaysinline` (or inline post-check) in native/Wasm codegen, achieving zero-cost call parity with Rust while preserving separate IR provenance and Lean verification.

**What Would Invalidate This Design:**
Withdraw if (1) Ibex3’s two decode-table sites show no real clarity or proof-obligation win over a named local (repeating 0043.043.000’s outcome), (2) `result.len` propagation bloats caller verification, or (3) Pilot/native/forced/Wasm parity or lock-chain soundness fails on multi-arg or subview cases.
