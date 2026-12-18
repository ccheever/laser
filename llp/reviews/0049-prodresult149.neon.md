# LLP 0049.017, Composing checked operations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/prodresult149.txt, SHA-256 802b0fb443b24d0aa45101397172cc90093d269052a4babb27a7c89883aa9c91

**Verdict & Composability**
The measured conclusions are sound and disciplined. Swapping four workers behind a byte-identical `client.lsrk` with verbatim reuse of `Score.lean.in` demonstrates genuine read-only proof composability: `Traversal.lean.in` decouples loop state from the client contract, all four workers replay with standard Lean axioms only, and direct probes confirm guard, overlap, tied-lane, and wrong-half refusal.

**Decisions & Blockers**
Endorse **KEEP** (widening multiplies, read-only `Slice[u32]` prefixes, short-loop capture, `Traversal`), **WITHDRAW** (4-lane carrying schedules), **REVISE** (16/32-independent schedules), and **KEEP Rust** in production. Two blockers remain for any stronger claim:
1. `caller_verified=false` and `linked_verified=false`: proofs cover the exported model, not binary refinement; byte checks confirm loop membership, not dynamic path execution.
2. Scalability/bloat: 32-independent required bumping `maxRecDepth` to 4096 in `caller.rs`, and the linked listings show LLVM auto-vectorizing the scalar residual loop inside `_short_value_score` (adding a second `ldp`/`umlal` loop and inflating code to 628–700 B).

**Challenging Rust & Arm64**
The listings expose fragile control baselines. Both `_ochre_value_score` and matched Rust (`_sable_score`) suffer from LLVM emitting back-to-back `umlal`/`umlal2` into the same `v0..v3` registers, serializing accumulations (1,067–1,087 ns at 4,096). `_sable_tuned` (574 ns) relies on `unsafe` NEON intrinsics, manual 8/4/2/1 tails, and fusing the DC split—breaking modularity without formal proof. Split Arm64 (`_coral_score`, 600 ns) is beaten at 4,096 by proved 32-independent K (582 ns, 0.970×); `_coral_tuned` (529 ns) wins only by carrying 16 vector accumulators and fusing the DC split, again unverified.

**Best Next Experiment**
Chain a proved 8- and 4-word checked tail behind the 16-word worker using the same `Traversal` invariant and unchanged `client.lsrk`, suppressing residual auto-vectorization. This directly tests multi-block proof composability and targets the 341-triple gap without widening the TCB or recursion depth.
