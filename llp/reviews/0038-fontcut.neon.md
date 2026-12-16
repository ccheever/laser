# LLP 0038, Rejecting a split grapheme — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first recovery patch and preliminary measurements. See LLP 0038 for revisions and retests.
**Input:** Laser-CoreText.vlNTwR/panel/fontcut.txt, SHA-256 4a2884b76c3065ecdd8d5a3975dba7070107b752a7b2be9551c070f45e072445

**Verdict: Revise** (keep `InvalidReply` propagation and edit rollback experimentally; withhold adoption until defects and pending timings are resolved).

**Correctness:**
`font_cut` correctly rejects continuation bytes and mid-grapheme cuts, but a misclassification bug exists: in `fonts()`, when `j.phase == ITEM_REQUEST` and `replies.len() == 1`, `step(ITEM_REQUEST)` is skipped so `bounds` remains `None` (whenever `ITEM_CUT` did not run). If that single reply is short (`range.end < len`), `project()` leaves `boundary = u32::MAX`, causing `font_cut` to return `ITEM_SPLIT` instead of `ITEM_SHORT`. Both map to `InvalidReply`, masking the bug externally, but internal protocol semantics break. Also verify no malformed shaper reply can trigger `ITEM_INVALID` (which still aborts via `assert_ne!`).

**Error Propagation & Atomicity:**
Mapping `ITEM_RANGE`/`ITEM_SPLIT`/`ITEM_SHORT` to `InvalidReply` while keeping `ITEM_INVALID` for internal corruption is sound. Restoring `self.text` via `removed` and deferring `styled`/`lines`/`cache`/`epoch` commits provides strong rollback for returned errors, even across window-expansion retries. However, `removed` allocates on every replacement unconditionally, and cloning `StyledSource` upfront keeps two copies live during preparation.

**K Authoring & TypeScript Bridge:**
`certify no_trap` induces heavy boilerplate—redundant range guards in `describe_runs`/`answer_batch` and prover-driven branching (`stop < text.len`) in `font_cut`—plus a standalone-entry workaround for record returns. The TS bridge (`globalThis.__k_*`) leaves the `u32` contract unvalidated at runtime, and exposing `font_cut` alone (without UTF-8, continuity, or boundary checks) adds ABI surface for minimal standalone value.

**Rust Comparison & Performance:**
Both prior K and shipping Rust abort on Core Text's valid-UTF-8 split (`क\u{301}`); shipping Rust still needs equivalent recovery. Allocator logs confirm +1 allocation per replacement (`edit_replace` and `edit_styles`: +96 calls) and +16 KB peak delta in `edit_styles` from dual `StyledSource` residency. With 0/11,020 `AllSafe` hits versus 10,856/11,691 whole-run spans, real-shaper optimization should target whole-run paths. Performance remains unverified until the 18-round paired suite completes.

**Actionable Tests:**
1. Single short reply with `bounds == None` (assert `ITEM_SHORT`, not `ITEM_SPLIT`).
2. `apply_in_environment` failing on the second window-expansion iteration.
3. TS bridge boundary inputs (`-1`, `NaN`, `2^32`, continuation bytes, empty slice).
4. Execute pending 18-round timing (`initial`, `k`, `forced`, `ship`, repeat `k`).
