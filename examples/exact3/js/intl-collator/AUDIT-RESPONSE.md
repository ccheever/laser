# Collator audit response

## F1. Reversed ordering

Commit c0fec7f0d added 768 comparisons to `oracle/native.rs` before the K fix. The run produced 300 differences. For example, Rust returned Less for Accent comparison of U+1EBE against U+1EBE U+031C in zh. K returned Greater. Both Canadian French examples also failed. All failures were ordering differences. The counters agreed.

* **Chinese and Cantonese.** A skipped lower-class mark can precede a multi-scalar trie path with no value at the first step. Moving just one candidate to the front missed the rest of that path. `jc_walk` now follows the suffix across the skipped range. Only a longer match moves scalars. The skipped marks retain their relative order, and an equal combining class still blocks the candidate.
* **Canadian French.** The secondary comparison ran over too much shared text. When one tail is empty, the reference backs up past the last shared scalar before looking for a safe boundary. K now tracks the previous safe boundaries, including the boundary before the last pair. Reversing secondary weights on the resulting suffix matches both audited examples.

The full native and Wasm trace includes all four strengths, both argument orders, composed and decomposed spellings, leading ignorables, controls, six Chinese or Cantonese tags and unaffected settings. The seeded comparison retains its original million cases and adds a sweep of U+0020 through U+30FF for each affected tag and three marks. A further million cases mix Unicode ranges, combining sequences and variable common prefixes. Every native comparison checks order or error and both cache counters. These samples do not establish exhaustive Unicode conformance.

## F5. Capacity

The adapter previously returned a new error when a worst-case weight buffer would exceed a signed 32-bit count. It now starts with small buffers. K requests growth of the scalar, left-weight or right-weight buffer separately. The adapter retries the same prepared slot, so a retry cannot increment the build counter or evict another formatter. The check compares a 128 MiB common prefix against the same prefix plus one character. The private cache suite tests all three retry codes. The three adapter-specific error strings were removed. Generated ABI slice lengths remain bounded by u32 and the checks do not exhaust process memory.

## F7. Missed mutations

The main K replay includes the implicit-weight arithmetic rollover (jc1, an internal arithmetic input outside the Unicode range), 254 and 255 digits (jc2), an equal-class blocker (jc3), the final shifted FIFO offset (jc4), 10,233 and 10,234 (jc5), an unsuccessful candidate before a longer match (jc6), and discontiguous single and multi-scalar matches (jc7). The seven edits are in `oracle/mutations.tsv`. Additional private cases test trie branch pivots, zero final values, distinct skipped ranges and lower-case-first overrides.

## F0 and F4. Integration and dependencies

The common runner checks each of the five adapter entries with both an early return and a changed K answer. It checks all four base files against snapshot 006, including the refreshed codec and number modules. The updated shared catalogue now visits available rows before reporting a too-large sequence, so the duplicate local wide-count scan was removed. Its malformed-field vectors and a mutation of the shared sequence guard remain in the check.

Run `./check.sh build` with RUST_TREE unset, then `./check.sh` and `./check.sh bench` with the pinned tree. The README lists the per-file mutation commands.
