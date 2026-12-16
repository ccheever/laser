# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carrystudy61.txt, SHA-256 020bec8dbb6e34c41ade0780c71e732ac10358d8797169a56055f949974c2745

1. **Test register persistence before expanding the language.** Build a counted reverse loop with four carried words, definitions and uses, returning four reduced and four incoming words. Compare scalar carry, portable helper, compiler-allocated vectors and fixed D pairs on identical work. Inspect the linked back edge for moves, lane extraction, repacking, spills and guards. Record actual fallthrough run lengths. If Clang breaks persistence, try a checked whole-loop region before introducing a public vector type.

2. **Make D pairs a typed placement contract.** Require two distinct lane positions per physical vector, each supplied by a `u64`. Preserve parameter order independently of register order. Seed Lean’s vector state with both symbolic inputs, keeping view offsets and load accounting intact. Lower each overwritten input vector as one tied early-clobber `+&w` operand. Test reversed lanes, interleaved parameters, partial pairs, destructive overlap and untouched inputs. Arithmetic equivalence alone cannot certify physical placement across iterations.

3. **Broaden ordinary K carry immediately.** Reuse the preceding incoming row whenever the first successor is adjacent, including joins and handler rows. Accumulate all four handler words in one scan and refresh carry directly from computed values. Preserve old-row reads for self-edges and apply handler contributions after normal kills. Test reusable immutable bounds separately. These changes could eliminate more work than instruction selection.

4. **Strengthen the Rust challenge.** Shipping Rust measures deployment benefit. The tuned comparison still leaves a plausible faster Rust combination untested. Give Rust compact indices, native sets, broad carry and preparation-time first-use accumulation together. Match validation, scratch initialization and pass-limit semantics in a separate checked comparison. Measure paired solver, preparation, full analysis and emission costs with uncertainty and peak memory. Track incremental build time and retained artifact bytes using one reusable harness. Keep production Rust while parity remains unresolved.
