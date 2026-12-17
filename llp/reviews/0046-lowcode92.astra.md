# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lowcode92.txt, SHA-256 20b45d5c5e69047a42821f42b3c0188499926ef492a67546274e076f6019f01e

1. **High — Packed ABI pairing.** `construction.py` selects `checked_low` for replay but still checks `tag+"_checked("` and rewrites `pub fn checked(` for the raw rescan. The combined module retains the wide caller. Consequently the packed binding can pass using the wide declaration. Derive both substitutions from the selected entry, verify its signature and reject crossed declarations before compilation.

2. **High — Incomplete rescan coverage.** `packed_pairs.rs` exercises `enter_compact`, while both packed-mode controls in `authored_pairs.rs` select quick. The unrelated writer test gives each method’s entry and rescan identical observable results. Swapping those operations can escape detection. Exercise all four linked sites with distinguishable probes, including malformed inputs rejected before the leaf, then compare compact entry and rescan against the portable oracle with fresh scratch.

3. **Medium — Encoding regression coverage.** The `/2` test compares zipped instruction lists without asserting equal lengths. The packed `/4` changes lack a complete comparison against the previous manual listing in this packet. Assert equal counts and compare every word, including linked words. Require the wrong-index replay to fail specifically on result mismatch.

4. **Medium — Claim diagnostics.** `claims::check` drops the resolved label when `register(name)` fails. Include it in the error and test malformed declarations against the promised line-and-label diagnostic.

**Rust comparison.** The packet supplies no paired measurements establishing parity. Compare against equivalently optimized Rust with identical validation reuse, handler policy, scratch initialization, budgets and eager expansion. Separately measure actual shipping Rust end to end. Report paired uncertainty, allocation and peak memory costs.

**K optimization.** Save the pass counter `x8` and change accumulator `x14` in `q0` once per handler run. Use `x8` for the loaded successor and retain the union in `x13`. This removes the per-edge `umov`/`ins` dependency. Restore both registers before commit, preserve every bounds check, and rerun liveness, replay and paired timings.

No ratification.
