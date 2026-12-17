# LLP 0049.012.003, Separate providers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/separate124.txt, SHA-256 5f41226b67802a15f4b292e3bcea2e5c43e070d0ec437b1fd893c522e3395e6b

**Not ready: four blocking gaps.** Findings only, from the packet alone.

**Blocking gaps**
1. **Shared semantics.** Each provider script embeds `MODEL`/`CLAIM` plus conditionally chosen lemma sections. Namespacing whole scripts duplicates `Program`/`claim`, so one `Dispatch` cannot accept both providers' `Block`s. Emission must split into a shared prelude (lemma union) and per-provider sections, with `@TAG@` still covering the prelude.
2. **Identity keys.** `Packets.blocks` is keyed by function name, and `used`, `block{i}` and the report's `packets` by bare index. Key them by (provider, FnId, packet).
3. **Records.** `imported_target` compares `ret_ty` across modules, and `shape` erases names, order and offsets to `Word × …`. A permuted client record silently permutes projections. The `packet{i}.outputs` check compares the selection with itself, and `__modcall_` lookup is by name only, so same-named sibling imports are indistinguishable.
4. **Fuel and names.** If the extracted loop gets its own `iterate` bound (`body::emit` isn't in the packet), old and new entries aren't pointwise equal. The result proofs name `fn0_9`/`fn0_2`, which change when the body moves.

**Smallest general reuse**
- `Block` equality follows from `Program` equality by proof irrelevance, so `A.block_i = B.block_j := rfl`. If register choices differ, fall back to equal `portable` decodings.
- The compiler emits an unfolding equation per function and `entryNew run = entryOld run` for all `run`. That needs unfolding only, with no accumulation induction or byte-carry reasoning.
- One fuel-monotonicity lemma for `iterate` goes in `support.lean`.
- State "old succeeds with r ⇒ new succeeds with r" separately from pointwise `Option` equality.
- Result theorems target `entryN`, never `fnI_J`.

**Trust, as separate report fields**
- **Kernel-checked:** the packet claim, relative to the Arm64 decoder model.
- **`transfer`:** pure congruence, true even of wrong or always-failing callers.
- **Unverified:** `body::emit` (IR to Lean), `marshal` versus real ABI and memory, inlining and linking. `caller_verified` and `linked_verified` are hard-coded false.
- **Result theorems:** `replay` checks axioms only for `entryN_equivalent`, not the hand-written ones.

**Rust comparison**
- **Strongest opponent:** use shipping Rust with `chunks_exact`, `vcntq_u8`/`vpadalq_u8`, target-cpu, LTO and PGO, not autovectorised `count_ones`.
- **Measurement:** sweep sizes, alignments and the `len%8==4` tail, and report time, not instruction counts.
- **ABI risk:** a non-inlined `update` returns 32 bytes through memory under AAPCS64. Confirm the cross-module loop never takes that round trip.
- **K's edge:** at equal safety, K's asm is kernel-checked against the portable body, while Rust's intrinsics are trusted. K wins by discharging `tail`/`take` checks from `blocks` structure as explicit proved obligations, since caller equations never remove checks.
- **Exact code:** pin the complete returning instruction sequence byte-for-byte, modulo relocations, across the move, and fail the build on any difference.
