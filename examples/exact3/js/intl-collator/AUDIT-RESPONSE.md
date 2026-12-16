# Collator audit response

## Darwin follow-up at 03cc742837

**G0, H1 and N1.** The collator consumes the packer validator unchanged. Packer component vectors now catch the duplicate subdivision and zero-leading variant edits. The public collator also runs a new million tags covering both features, repeated keys, malformed parts, transformed fields and mixed extensions. Rust supplies ordering or exact error text, live slots and build counts. The earlier G1 vectors for Chinese contractions, French secondary weights and stable mark ordering remain in the K and whole-asset runs.

**G2 and G3.** On thirteen traces the driver independently skips each of five entries, changes its K result and selects a stock Rust answer with the changed K call still visible. It also alters the diagnostic byte. The audit executable alone holds a Rust catalogue for the substitution experiment. The production adapter propagates binding errors from the catalogue load and comparison, uses fallback values for infallible accessors and caps buffer growth at u32::MAX. The new 65,536, 65,537 and 131,075-byte tags exercise exact diagnostic text across UTF-8 chunk boundaries. A 128 MiB common prefix still tests the former scratch cutoff. Inputs above the single-slice limit and host exhaustion remain unverified.

**R12. Counter limit.** A synthetic miss at u64::MAX initially trapped in the high word increment. The direct K entry now wraps both words. The Rust bridge preserves the insertion and original count before invoking the host overflow check. With checks disabled K publishes zero. The test compiles all four combinations of overflow checks and debug assertions and verifies the retry as well as the first result. The revised cache sweep also checks numeric ordering and opposing secondary weights. Its remaining survivor at line 120 is equivalent because equal weights are already excluded.

**G4.** The generator checks both counters as well as order at 15, 16, 17 and up to 32,000 marks and with a decisive first primary before 4,194,304 CJK characters. See research.md for the separate timed scale probe. The source row remains partial pending the coordinator's freeze check.

**Time and G5.** The audit stopped all three checks after 43 minutes. The runner now reads Lean totals from each target build, stages the writable Rust packages, shares Cargo dependencies between stages and caches only stock Rust outputs. A single mutation build per group keeps an independent changed call path and named witness for each edit. The driver checks every unmodified test and the exact set of failed witnesses. Full-asset changes run with distinct exports in fresh Wasm instances. All vendored base files matched 007 before testing. The full check verifies the bytes against the newest snapshot. See research.md for the rerun and timing limits.

## Round 3

**H1. Locale validation.** Before editing K, 26 of 39 new vectors failed on the old singleton mask. The collator uses the corrected packer source unchanged. The native and Wasm runs include every audit example and a mix of real duplicates, private use and pairs in reverse order. A seeded mutation restores the old collision. The coverage row stays partial for the coordinator's freeze check.

**n1, n3, n4 and n5. Shortcut and stable ordering.** The main K suite now uses one scalar of scratch at 64 and 65 bytes. A shorter input requires a retry, so changing the threshold to zero is visible even when the final order would agree. A synthetic trie gives a nonzero decomposition to a scalar with a decisive root weight. The leading comparison must decline it. The stable scatter fixture uses distinct class-230 scalars interleaved with class 220. The seeded edit swaps class-230 neighbours. The shifted guard has a separate negative control. The complete native and Wasm traces add the Chinese leading pair and a canonically ordered equivalent of a disordered run.

**G2. Adapter controls.** Thirteen public traces exercise both directions, a Chinese contraction, every collision pair and refusals. Each altered K comparison, error message or counter must change the public output. This remains a sampled check.

**BCP 47 grammar.** The extra million seeded cases start with every ordered pair of the 36 singletons. The rest compose languages, extended languages, scripts, regions, variants, extension sequences, transformed and Unicode fields, private use and malformed parts. The grammar generates inputs only. The pinned Rust implementation decides acceptance, order and error text. Both consumers share the seed. The old validator differed on 33,780 of these inputs in a direct parse comparison. The corrected validator agreed on all one million, with 404,783 accepted.

The full check compares the base files with snapshot 007. The earlier sections below describe the preceding audit rounds.

## Round 2

**G0. Other extensions.** Seven of the new Rust-derived locale cases failed on all three K arms before the fix. The vendored parser now matches the packer. It skips malformed parts of two to eight bytes inside other extensions and leaves the requirement for a valid part intact. The native and Wasm trace includes co-b-true-İ, en-b-ab-İ, JJK-a-İ-Z3l9RaXi and vG-j-J4dnx-st_ECY0-e69-kf, along with rejecting controls. A second locale grammar exercises another million public comparisons with order, errors and both counters.

**G1. Boundaries.** The main K replay checks the position before an exhausted prefix (mc1), a failed candidate that blocks a later mark of the same class (mc2), the gap index (mc3), and the last Hangul syllable beside the first non-syllable using synthetic trie defaults (mc4). It checks the merge separator primary and both directions of secondary comparison (mc5 and mc6). All six edits are in mutations.tsv. The full trace also includes the two specific inputs from the generator at wide 1338 and 237732.

**G2. Result checks.** Entry checks compare three independent traces, covering both orders, an extension with an ignored part and a Chinese contraction. Each trace must change when a binding is skipped or its answer is altered after the call. These are sampled controls.

**G3. Workspace errors.** A cache miss can retry once after making space for the entire tag. A second shortage or an invalid slot is reported as an error. Each comparison retry strictly increases one temporary up to its derived bound and the ABI limit. Decomposition writes at most 17 scalars per input scalar, stable ordering can borrow another full run, and a weight expansion has a five-bit count. Preparation and comparison propagate binding errors. Unknown comparison codes no longer reach an unreachable assertion. Exhaustion and inputs of 4 GiB or more are outside the verified range.

**G4. Long inputs.** Long disordered runs now use a stable counting sort by canonical combining class. Already ordered runs need no extra storage. Short runs retain insertion sort with a 16-scalar bound. A caller supplies the temporary tail and retries on shortage. For long tails that begin with independent, non-ignorable starters, different primary weights settle the comparison before materializing the rest. Cases involving decomposition, expansion, context or shifting still use the full comparison. The check covers 15, 16, 17 and up to 32,000 marks, the 4,194,304-scalar CJK pair and mixed longer strings. Run `python3 repro/probe.py scale` after the full check for timings.

**G5. Dependencies.** Refreshed all six changed shared intl modules including the joined fallback logic. The shared catalogue now checks absent OptionULE payloads and uses the updated search for damaged tables. The million-case postcard comparison still checks rejection text. All base files match snapshot 006.

## Round 1

### F1. Reversed ordering

Commit c0fec7f0d added 768 comparisons to `oracle/native.rs` before the K fix. The run produced 300 differences. For example, Rust returned Less for Accent comparison of U+1EBE against U+1EBE U+031C in zh. K returned Greater. Both Canadian French examples also failed. All failures were ordering differences. The counters agreed.

* **Chinese and Cantonese.** A skipped lower-class mark can precede a multi-scalar trie path with no value at the first step. Moving just one candidate to the front missed the rest of that path. `jc_walk` now follows the suffix across the skipped range. Only a longer match moves scalars. The skipped marks retain their relative order, and an equal combining class still blocks the candidate.
* **Canadian French.** The secondary comparison ran over too much shared text. When one tail is empty, the reference backs up past the last shared scalar before looking for a safe boundary. K now tracks the previous safe boundaries, including the boundary before the last pair. Reversing secondary weights on the resulting suffix matches both audited examples.

The full native and Wasm trace includes all four strengths, both argument orders, composed and decomposed spellings, leading ignorables, controls, six Chinese or Cantonese tags and unaffected settings. The seeded comparison retains its original million cases and adds a sweep of U+0020 through U+30FF for each affected tag and three marks. A further million cases mix Unicode ranges, combining sequences and variable common prefixes. Every native comparison checks order or error and both cache counters. These samples do not establish exhaustive Unicode conformance.

### F5. Capacity

The adapter previously returned a new error when a worst-case weight buffer would exceed a signed 32-bit count. It now starts with small buffers. K requests growth of the scalar, left-weight or right-weight buffer separately. The adapter retries the same prepared slot, so a retry cannot increment the build counter or evict another formatter. The check compares a 128 MiB common prefix against the same prefix plus one character. The private cache suite tests all three retry codes. The three adapter-specific error strings were removed. Generated ABI slice lengths remain bounded by u32 and the checks do not exhaust process memory.

### F7. Missed mutations

The main K replay includes the implicit-weight arithmetic rollover (jc1, an internal arithmetic input outside the Unicode range), 254 and 255 digits (jc2), an equal-class blocker (jc3), the final shifted FIFO offset (jc4), 10,233 and 10,234 (jc5), an unsuccessful candidate before a longer match (jc6), and discontiguous single and multi-scalar matches (jc7). The seven edits are in `oracle/mutations.tsv`. Additional private cases test trie branch pivots, zero final values, distinct skipped ranges and lower-case-first overrides.

### F0 and F4. Integration and dependencies

The common runner checks each of the five adapter entries with both an early return and a changed K answer. It checks all four base files against snapshot 006, including the refreshed codec and number modules. The updated shared catalogue now visits available rows before reporting a too-large sequence, so the duplicate local wide-count scan was removed. Its malformed-field vectors and a mutation of the shared sequence guard remain in the check.

Run `./check.sh build` with RUST_TREE unset, then `./check.sh` and `./check.sh bench` with the pinned tree. The README lists the per-file mutation commands.
