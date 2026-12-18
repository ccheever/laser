# LLP 0049.017.010, Composing verified programs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/ifacefinal174.txt, SHA-256 deb98ea5b557eb83583f48e15387a07330ed7b8337bb278c7d282345bbee17f8

**Verdict**
No soundness bugs remain in the retained Lean proofs; all checked theorems rely only on standard axioms. The one real code error—grouped replay masking a dropped import in (005)—was properly withdrawn. Remaining issues are scope limits, benchmark-parity gaps, and potential overclaims rather than proof errors. Rust stays.

**Blockers, Smallest Repairs, and Scope Limits**

- **(000) Consumer isolation:** *Scope limit, not code error.* `check.py` slices `Question.lean` by text markers after provider-dependent export; `Bind.lean` rechecks equality by `rfl`. Claiming provider-independent export would be an overclaim. `supplies` quantifies over all fuel only because these providers are loop-free. *Smallest repair:* keep the `rfl` recheck and document text-slicing as a test-harness artifact.
- **(001) Ibex3 publication:** *Blocker:* typed export still rejects byte slices and records. `Publish.lean` is a conditional library law, and `Publish.advance` is disconnected from `advancing_last`; claiming end-to-end verification of `decode_pcs` or `advancing_last` would be an overclaim. *Smallest repair:* keep the conditional boundary explicit; do not add a specialized decoder translation.
- **(002–004) Repeated calls, shared actions, occurrence demands:** *Scope limits:* manual linkage only, zero machine status, single frame, and hardcoded addresses (`508/512/516`, `sp=2032`) in `Cascade.lean` and `Route.lean`. `Actions.lean` projects only `.move` and `.offset`; shifted `orr` and `csel` remain outside the caller reader. `Route.requested` matches an exact `setup` list, so benign reordering breaks the demand. `Ignored.lean` cleanly proves that `first ∧ direct` does not imply `usesSecond`. *Smallest repair:* parameterize `Route.usesSecond` over slot address and frame size before reusing it.
- **(005) Local rechecking:** *Blocker:* after withdrawing grouping, `cascade.rs` recompiles 18 modules per image, leaving edit latency unresolved. *Smallest repair:* profile module-level rebuilds under clean `LEAN_PATH` before proposing any new factoring.

**Challenging the Rust Measurement & Faster K**

The `advancing/limit_abi` comparison (1.063–1.082x) does not establish status-check parity. In `retry.rs`, `trial_byte` unconditionally returns `0`. Under `-Clto=fat`, LLVM’s interprocedural constant propagation can see the constant `0` even across `#[inline(never)]` and eliminate `LaserError::from_status(status).unwrap()`, giving Rust a free pass on error checking. *Smallest repair:* return `black_box(0u32)` from `trial_byte` (or a real nonzero status on a cold path) and verify the branch in `linked.s`.

To narrow the remaining 6–10% gap in `advancing_last` without weakening guarantees or changing the compiler:
1. Drop per-iteration 64-bit widening (`saved = as_u64(pc)`): track `last: u32` (or read `pcs[i - 1]` on exit when `i > 0`), widening to `u64` only once at `return`.
2. In the `pc >= code.len` exit, return `4294967296` if `i == 0` else `as_u64(last)`, avoiding a live 64-bit register across the loop.
3. Combine `if n == 0 or n > left` into a single unsigned check (`n -% 1 >= left`, since `n == 0` wraps to `u32::MAX >= left`), preserving exact semantics under `Publish.advance`.
