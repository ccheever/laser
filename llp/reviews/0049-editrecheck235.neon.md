# LLP 0049.017.012.002, Independent edits under a single loan — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/editrecheck235.txt, SHA-256 83844bed2a66409a71b79fa3756f6691cd8fe87651155fd576217a3996487862

**Verdict:** Satisfactory to integrate experimentally (not production; no ratification).

**Blockers:** None. Both revisions match the stated contract within the abstract model:
- **Jump barrier:** `explore` emits `.span (.lit 0) 0` when `markJumps` is true. `insertRead` (`k != 0`) cannot cross it, `insertSpan` (`count == 0`) will not move it past `.write`, and `clear` strips it post-normalization with a transparency proof (`cleared`).
- **Widened span search:** `insertSpan` and `insertRead` have universal execution proofs (`insertedSpan`, `insertedRead`), so widening search is sound.
- **Semantics, scope, helpers, carry, parser:** `Commute.Log` is directional and preserves read/write/per-cell histories; `Commute.accepted` checks full status on the unmodified graph; `Quad.apply` enforces `edit && permit` and drops shadowed bindings; `parse_for_export` restricts to one function and one counted view; `Group.specialize_run` justifies carried-word substitution; CLI/declaration agreement holds under `--require-linked-entries`.

**Advice:**
- Add a regression with a jump marker between `.write` and `.span` to verify `insertSpan` preserves the barrier.
- `Body::parse` rejects `commute` when `inspect` is true; a read-only diagnostic mode for `commute` scope would help.
- Linked-entry checks prove word equality, not runtime caller binding—keep that explicit.

**Rust Comparison & Beating Rust:**
- Comparing 3-pass K against fused Rust is an algorithmic mismatch (fusion drops a memory pass); benchmark shipping, optimized external, inline, and matched-intrinsic Rust separately from fused Rust.
- **Beating Rust with the same guarantees:**
  1. Add **immediate-offset/post-index `ldp`/`stp`** or reusable derived addresses to remove the four redundant `add x6, ...` instructions per 16 elements in `mwide`.
  2. Prove **range fusion** in the abstract model to forward pass-2 writes into pass-3 accumulation.
  3. Support **inlined machine entries** to eliminate small-size call overhead.
