# LLP 0049.017.010, Composing verified programs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/ifacecode174.txt, SHA-256 42104e87197f18d7b0442461654912102102358a16329b5f0f7134e20e56cbff

### Concrete Blockers

1. **Provider-dependent quotation (`check.py:quotation`)**: `isolate()` extracts `Quoted.lean` by string-slicing `Question.lean` after running `project(root/'source')`, which requires `provider.lsrk` to exist. This violates 0049.017.010.000’s goal of testing *before* any provider is available and makes extraction brittle to formatting changes.
2. **Unbridged publication model (`Publish.lean`)**: `Publish.Law` operates on an abstract `Nat → Nat → Nat` heap with no formal link to `decode_pcs`, `retry.lsrk`, or the 16-byte `Boundary` ABI. Because `laser query region` refuses `decode_pcs` (non-`u32` slice/return), the Ibex3 proof gap remains open.
3. **Action projection stalls at two ops (`Actions.lean`, `cascade.rs:caller_gaps`)**: `action` only embeds `.move` and `.offset`. Both `orr ... lsl #32` and `csel` fail in the caller parser (`unsupported caller instruction`), so the second-operation transfer test fails.
4. **Brittle grouped replay (`cascade.rs:grouped`)**: Stripping `import ` lines and concatenating 15–19 `.lean` files into `section ... end` blocks relies on accidental namespace hygiene and does not separate Lean startup from elaboration cost.

---

### Review of the Six Interface Trials

- **Quotation/binding (`Consumer.lean`, `Bind.lean`, `check.py`)**: `Bind.lean` cleanly proves `Direct.open1 = caller` by `rfl`, and `check.py` exercises six stale-binding mutations plus an equivalent guard edit. However, `Consumer.lean` still hardcodes slot indices (`0, 1, 2, 3`), coupling it to ABI layout.
- **Partial publication & retry (`Publish.lean`, `retry.lsrk`, `retry.rs`)**: `Publish.lean` cleanly separates initialized words from committed publication (`MayRead`, `stale`, `retry`), and `retry.rs` thoroughly cross-checks `retry.lsrk` against `oracle`. Formal connection to K remains missing.
- **Arbitrary continuation (`Continue.lean`, `Cascade.lean`)**: `nextCall`/`lastCall` fold arbitrary direct-call chains cleanly over unchanged `Calls.lean`/`Legs.lean`, using `Frame.bank` in `Feeds`. Still pinned to `r 0 = 0`, single frame, and hardcoded addresses (`508, 512, 516`).
- **Action projection (`Actions.lean`)**: `projects` and `agrees` are sound and catch width/register mismatches, but cover only two trivial operations.
- **Second-use demand (`Route.lean`, `Use.lean`, `cascade.rs`)**: Strong separation of `requested` (exact setup at occurrence `i`) from `usesSecond` (dataflow from cell `512` to tail `r 0`), with `ignored` proving a caller can preserve both calls yet drop the second result. Limited to manual assembly (`cascade.S`), not compiler-emitted callers.
- **Grouped replay (`cascade.rs:grouped`)**: Valid as a temporary startup-elimination baseline, but fragile and unprofiled.

---

### Rust Fairness, Overclaims & Faster K

- **Fairness**: In `pc.rs`, Rust `tuned` and `direct` are `#[inline(always)]`, while K (`last_pc`, `decode_pcs`, `direct_last`, `byte_last`) crosses an opaque `libk.a` FFI boundary plus `.unwrap()`. Either mark Rust `#[inline(never)]` or enable cross-language LTO (`clang -flto` + `rustc -Clto=fat`, as in `variations`) for portable comparisons.
- **Overclaims**: Do not claim provider-free consumer generation while `quotation()` slices a provider-projected `Question.lean`, nor generalize `Cascade.lean` beyond manual `.S` linkage.
- **Faster K (same guarantees)**: Replace `for i in 0..<code.len` + `if pc==code.len: break` in `decode_pcs`/`direct_last` with a `while pc < code.len` loop (fuel-bounded by `code.len - pc` since `n > 0`), and keep the 256-byte `WIDTHS` table (`byte_last`) to avoid the 512-byte shift-and-mask lookup.

*Opt-in development only; no adoption recommended until blockers 1–3 close.*
