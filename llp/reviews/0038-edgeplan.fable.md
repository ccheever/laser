# LLP 0038, Paired inline edges — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Edges.15kU5a/panel/edgeplan.txt, SHA-256 a520936c044a31f0c6c695f8e31b26ff5e6b576a1b78eec07f38e6db7b3848a1

## Recommendation: revise

Keep the experiment, but don't land the LLP 0038 addition as drafted. The kernel looks sound, the evidence summary is not, and adoption stays deferred until parity.

**Evidence the draft misreports**
- **Allocation win is not K's.** The 25→12 drop comes from reservation: aligned Rust is identical, and fused Rust makes one fewer call with up to 2,768 B lower peak.
- **Future size.** The future shrank against prior but grew 1,240→1,376 B against ship, which the draft omits.
- **Unreported public regression.** Public itemization is 25–62% slower than ship and prior on eight inputs, with all five pairs positive. Scheduled is 11–39% faster than prior. Aligned, fused and direct track K, and the gaps exceed the section's whole cost, so suspect inlining, layout or an op mismatch. Explain this before optimizing.
- **Noise floor.** Duplicate-K reaches 9–12%, so the siblings +10.8% is not established either. Forced ≈ K, so proofs currently buy no measurable time.

**Correctness and scheduling**
By my trace the port preserves the original semantics:
- **Stack and context.** Links are absolute, so a nonzero `top` survives windows, unmatched closers yield owner zero, and the context column code is unchanged.
- **Offsets and splits.** Byte offsets stay absolute in Rust, cancelled widths still split, and closers promote openers in earlier windows.
- **Pauses.** One `charge!` plus `due_chunk(n-1)` with `n ≤ uninterrupted()+1` reproduces the per-item schedule, and the K borrow never spans an await.

Weaknesses:
- **Redundant owner half.** It is only asserted against `bx.parent`, never used.
- **Stale state accepted.** Processed openers and closers are indistinguishable, so a `top` naming a closer row pops silently. Document "safe, not validated" or tag the rows.
- **Refusal becomes panic.** `expect` and the asserts fire under a caller that returns `LayoutRefusal`, and the sentinel is caught only incidentally by `top <= len`.
- **Dead guards.** `at>=rows.len`, `slot>=rows.len` and the `count` cap cannot fire given `head<=i` and the length check.
- **Cancellation test is tautological.** `is_none()` holds by construction, and it runs only at n=257.

**K ergonomics**
- Five positional `u32`s invite transposition; pass `EdgePlan` in if the ABI allows.
- The row format is hand-encoded in five places and needs helpers.
- The sentinel and the wrapper's failure are two error channels.
- Literal typing is inconsistent (`as_u64(3)` beside bare masks).

**Beating optimized Rust without losing guarantees**
- **Branchless split count.** `cuts ≤ 2·len < 2^32` discharges `cuts += split` without the guard.
- **Guard removal.** Prove `head ≤ i` and delete checks Rust must keep as bounds checks.
- **Functional proof.** Prove pairing against the two-Vec model, then drop the cross-check. Rust cannot offer this.
- **Narrower rows.** Halve them to `u32` if the owner half stays unused, and reserve by box edges, not all items.
- **Fuel.** State a per-row bound that justifies the 4,096 window.
- **Box count is not K-specific.** Rust can count starts too, so add a counted-Rust arm and replay gather's charges.

**High-value tests**
- All two-cut partitions through eight events.
- Stale `top` and inflated `boxes`/`splits` state.
- Worst-case fuel at a 4,096-row window.
- Cancellation that asserts frees and arena state at every poll, at depth.
- `project_with` at `limit` and `limit+1`, with non-box items.
- All-non-box batches straddling a yield.

`survey.py` hardcodes ten rounds and `pairs[4]`, so the 18-pair rule is not yet implemented, and `src/bench.rs` was not supplied. The 237 debug versus 285 release test counts need explaining.
