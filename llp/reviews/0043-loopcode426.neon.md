# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode426.txt, SHA-256 386b47e1624396a263b5e42032b31b2eab14220778a4631c227b5fe1d72203fb

**Findings**

No concrete compiler defects found in `crates/laser-emit-c/src/guard_loop.rs`.

- **Low (`crates/laser-emit-c/src/guard_loop_tests.rs`)**: `quick_slide` (same-slice overlap) is only checked on two non-trapping inputs; it is omitted from the 50,000-case `compare` loop and has no guard-failure/trap parity tests (e.g., short slice or underflow in `1-start+j`).
- **Low (`crates/laser-emit-c/src/guard_loop_tests.rs`)**: The new backend gate `self.prefix_output.is_none() && !self.guard_ranges` is untested; no test verifies transfer guards are suppressed when prefix or range output is active.
- **Low (`crates/laser-emit-c/src/guard_loop_tests.rs`)**: No test verifies rejection of `edit`/mutable scalar parameters in transfer guards, nor an enclosing loop mutating a qualifying outer scalar across inner transfer invocations.

**Residual uncertainty**

- Only excerpts of `emit.rs` are provided; soundness relies on unshown paths guaranteeing every non-param, non-projection `U32` local is value-typed `l_{id}`, zero-initialized, and never address-taken, and that `output_slot(f)` implies `prefix_output.is_some()`.
- In `guard_loop.rs`, the fast path assigns `l_{saved}` and still re-emits `guarded_indices[&write]` at `SliceStore` via `access_index`. This is equivalent under the current pure affine grammar, but couples correctness to `endpoints` remaining side-effect-free.
