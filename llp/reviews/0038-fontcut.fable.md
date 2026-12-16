# LLP 0038, Rejecting a split grapheme — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first recovery patch and preliminary measurements. See LLP 0038 for revisions and retests.
**Input:** Laser-CoreText.vlNTwR/panel/fontcut.txt, SHA-256 4a2884b76c3065ecdd8d5a3975dba7070107b752a7b2be9551c070f45e072445

**Verdict: keep** the typed rejection and rollback as experimental, **revise** the `font_cut` export contract, bridge and cost statement, and **withhold** adoption. This is judged from the paste alone; nothing was run.

**Correctness, atomicity**
- Rollback holds for returned errors: only `text` mutates before the final splice, and restoring cannot reallocate. Tests fail only request 1. *Test:* sweep `fail_at` over every request of a successful edit, with window doubling, `limit < 4`, exclusions and balance.
- Possible host-reachable aborts remain. `project` calls `flow.index(base + end)` on unvalidated mid-scalar ends, lookahead included, despite its comment. `step(ITEM_REQUEST, [replies.len()])` asserts on a host-chosen count. *Test:* mid-scalar ends, gaps/overlaps, a bad slot ≥ 1 after published runs, and 0/17/5000 replies, all under `Budget(1)`.
- A short single reply without a bounds table reports SPLIT, not SHORT, which is the wrong diagnostic.
- Report how many of the 271 paragraphs now refuse.

**K, bridge**
- `range_ok` never checks that `first` starts a scalar. That is fine in `accept_answer` but overclaims across the ABI. Add the load or rename.
- The guard reordering is a prover gap: file a repro, not an RFC.
- "Must fit u32" is only a comment. *Test:* −1, 2³²+3, NaN, 1.5 and offset subarrays.
- Both K files define `main`, apparently both bound to `__k_main`. *Test:* a deliberately wrong `inspect` must change the K-via-TypeScript result.
- `no_alloc` covers the K body; the record result allocates in JS.

**Performance**
- The blocks are unlabeled; I read them as initial, k, ship. Forced and repeat-k are absent.
- Cost is understated. Styled-replace peak rises 581,057 → 597,442 B, which fits the old piece vector surviving preparation, an O(pieces) cost. The backup is O(removed bytes) but benchmarked at ≤ 3. *Test:* large deletions and 10× pieces; a reusable scratch buffer should restore the initial counts.
- In captures, 443 + 138 of 4,219 queries are classified and 3,638 are unexplained. No deterministic row shows the retained shortcut firing.
- Ranks 5/14 suit n = 18, not 36 pooled. Single timings (replace 0.81 → 1.54 ms) support nothing.

**Rust**
- Ship still aborts on the split, so parity is valid-input only. Pin the divergence in a subprocess test.
