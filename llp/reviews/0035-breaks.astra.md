# LLP 0035 break-token ownership — Astra 6.3 via Codex CLI (gpt-6.3-astra)

**Date:** 2026-12-12
**Method:** Independent read-only design review, one pass. The same packet went to every reviewer for this stage. Review predates the final revision.
**Input:** Laser-Breaks.sdJLX4/panel/breaks.txt, SHA-256 `1a8c8ce07ba07c27e85ae1e90fb23cedbe0dab935886541656cf92c22e3af12e`
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Direction — Keep Rust in production. Run the word-hash second pass, then proceed to the next experimental section. High confidence in this decision, moderate confidence that hashing explains most of the long-token gap.**

1. **The ownership boundary still excludes valid Rust inputs.** The signed descriptor limit prevents a drop-in replacement. More importantly, poisoning a session after partial mutation requires retiring every outstanding graph reference before restarting its ID domain. The adapter’s panics alone do not demonstrate that property. Inject traps during rehash, word installation and unlinking. Verify that surviving graph handles cannot reach a replacement session. Seed counters near exhaustion and verify duplicate insertion, refusal and retirement. After each randomized operation, check that both indexes contain exactly the live slots and that live and free word chains partition storage without overlap.

2. **The benchmark accidentally couples payload length to collision behavior.** For the supplied generator and FNV recurrence, all eight-byte inputs hash to 5 modulo 8. At 128 buckets they can occupy at most 16. Conversely, the 257-byte inputs permute the low seven hash bits across all 128 buckets. Each input bit affects its corresponding hash bit an odd number of times, and multiplication by an odd constant preserves that dependency. This substantially complicates interpreting the length comparison. Record chain lengths and comparisons per operation. Repeat with independently randomized bytes, controlled bucket occupancy, common prefixes, forced collisions and mixed-length churn. Include cold creation and steady reuse.

3. **The matched Rust control still confounds implementation costs.** K wins the long direct comparison by 4.08% yet loses to shipping Rust by 301.22%. Both experimental implementations share expensive storage and hashing choices. Rust also performs one read lookup and bulk byte copies while K performs two lookups and scalar unpacking. Test the shipping word hash in both languages, preserving exact equality and checked tails. Then independently measure checked full-word output stores, lookup count and contiguous or larger-block storage. Give Rust each optimization too. Record retained backing for every arm and reconfirm isolated and integrated results on fresh paired samples.

4. **The loop failure warrants a diagnostic.** Keep `let count=tokens.len` and the existing syntax. Explain that the loop captures its extent once while `link` receives editable storage. Test shrinking, replacing and growing the arena during iteration, including mutations through helpers. Preserve subsequent access checks. For bucket updates, test coincident buckets and shared predecessors across rehash and deletion before considering field-update syntax.

No new grammar, ownership ABI or automatic proof rewrite is justified yet. The synthetic workload supports an optimization experiment, with production adoption remaining blocked by domain coverage and performance.
