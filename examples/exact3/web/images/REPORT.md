# Images handoff

The five assigned paths total 2,934 Rust lines. K now decodes plan
resource values, orders and searches the asset cache, and drives the
stat and hard-link requests. It also owns image headers, layout policy,
media generation, dynamic source traversal, paths and asset hashing.
The parent lends frozen plan and lowering facts, native path handles
and storage for published payloads. The adapter performs file operations
and projects accepted results to the Rust parent.

| Rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 4 | 0 | 0 | No independent review |
| 3 | 0 | 0 | Full suites failed |
| 2 | 3 | 2,174 | assets, img_dims and media complete |
| 1 | 1 | 564 | root-assets replayed with native publication assertions |
| 0 | 1 | 196 | image_hint_tests untouched, three of four cases reached K |

## Verification

Commit f73e55d70 preserves the requested 9d7587d8 evidence. The latest
evidence.json records the whole check on 91ed8193 with Rust 1.100.1
and the same Exact3 pin. The check exited 1 after writing both failures.

- Three stock harvest tests and 42 K tests passed. Optimized native,
  ASan/UBSan and Pilot agreed on 1,435 vectors. Wasm matched 1,085
  headers. Both release builds and the replay passed without RUST_TREE.
- A million generated headers included 23 Rust panics represented by
  distinct K sentinels. The native run also compared a million each of
  literals, resource values, path sets, quoted strings and collections.
  It checked 3,431,020 positive cache lookups and one million misses.
- All 44 named faults were rejected. Of 400 sampled mutations across
  ten implementations, 387 were refused. The 13 equivalent changes
  have individual explanations in mutation-survivors.tsv.
- Native and Wasm each had 1,287 Lean approvals and 706 residual checks
  for images and 510 approvals and 182 residual checks for the plan
  helper. Residual runtime checks remain enabled.
- All 11 focused tests and five root cases passed. Nine unit cases
  and all five root cases called K. With three additional probes, the
  bypass guard caught all 36 skipped bindings. Eighteen failed through
  the missing call trace alone.
- Five alternating optimized pairs measured 97.8 ms median Rust and
  339.1 ms K per 2,170,000 headers. Median peak child RSS was 10,752 KiB
  for each. The benchmark covers header decoding only.

## Integration blockers

The unmodified web suite passed 1,034 tests, failed 50 and ignored
250 across the library, 86 integration targets and rustdoc. All failures
matched the lead's stock Rust control by name and panic location. They
include unavailable pinned esbuild, socket restrictions, byte ceilings,
digests, fixture anchors, missing route records and retired syntax.

The exact-session-verify dependent passed 114, failed six and ignored
16. Its passing web witness called K six times. The six failures concern
Notes fixtures and counts, an unlisted static and retired syntax. All
six matched the separate stock control. Neither package needed a retry
on 91ed8193. The earlier full-disk and rustdoc failures and retries
remain in research.md and oracle/failures.

The invalid hint stops in the sibling contract compiler before K.
Windows identity has synthetic coverage only. The seven-group join
exported all 36 image functions on both targets. The full 42-group
assembly hit a duplicate NumWidth in edits and modes even with images
excluded. See NOTES.md and the lane's BLOCKERS.md. The lead and sibling
owners must resolve their shared declarations and the stock failures
before the group can claim a passing integration. Shipping Rust and
sibling files were left unchanged.
