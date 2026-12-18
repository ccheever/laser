# LLP 0049.019.004, Block facts — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/windowfinal158.txt, SHA-256 cf0e0debb5c24620bdd0c16a80c9695787dd8093bc456bdfa48c858491b73fd8

**Review**
No soundness defect found in the Lean proof within the stated model.
- **Clobber frame**: `Frame.check` and `Frame.preserved` soundly prove all non-clobbered scalar/vector registers survive across `Runs`, matching the `clobber` list (`nzcv` is implicitly unconstrained).
- **Restricted reads**: `restrict` + `boundedHit` cleanly enforce that loads only touch aligned words in `[base, base+4*n)` and never execute when `¬i.ok`.
- **Non-vacuity**: `ties` constructively inhabits `Input`/`Args`/`Ready` across all `n ≤ 1048576` with nonzero upper register halves and `adr` wraparound, though it calls `linkedHit` rather than `boundedHit` and omits a concrete `¬i.ok` witness.
- **Validation defect**: `let Some(t) = setup() else { return };` silently passes the Rust test if the environment is unconfigured.

**Challenge & Speed**
Exact word comparison against a separate `gold/asm.S` is redundant maintenance once Lean proves `Layout`/`Frame` on the emitted words; it rejects valid reschedules (word 46) and equivalent encodings (word 95). Compare the linked binary directly against the proved `words` instead.

For speed without losing guarantees: cache the 9 static `.olean`s outside per-image runs, and replace O(n²) `List` indexing in `fetch`/`Frame.check`/`sites` with linear list traversal so kernel `decide` stays fast without adding axioms.
