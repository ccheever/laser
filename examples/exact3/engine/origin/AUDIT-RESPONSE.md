# Origin audit responses

## Review of fb2c34adc2 on 31a620780c

The independent audit confirmed all three rung 3 files and found no
difference from Rust on the audited inputs. The changes below cover
the missed mutations and make partial use of a result observable.

### G1 and the two surviving replay mutations

Before the change both M11 and M12 passed 51 of 51 catalog tests.
The unchanged catalog now passes 53 of 53 in python3 oracle/fault.py
catalog. The two new [private tests](oracle/private/catalog.lsrk)
use two strings at absolute field indices 7 and 8.

* M12 changes index-start>=fields to index-start>fields. The last
  legal key gives a 20-word descriptor and primary field 2. At index
  9, shape, layout, position, descriptor and catalog must all return
  zero. The output sentinel must survive. M12 now fails both tests,
  including a bounds trap on the out-of-range second key.
* M11 drops the field base from the second key. The served schema
  must return primary fields and projections [1, 2] and the digest
  of the two declared names. M11 now fails test_eo_second_key_with_base.
  The generated comparison continues to cover varying field bases.

### G2 and G3

The supplemental origin_catalog_words test compiles the original
served_forms.rs two-key contract and serializes the public view from
both catalog and descriptor. [The harness](oracle/skip.py) first
requires an unchanged successful run against the Rust observer output.
It then changes one word at a time, with a separate process for every
header word and each of the three field triples. All 23 changes per
entry failed for the intended reason. Length and holding violations
fail at the adapter. The other checks compare the public values or
the two shape results. The earlier successful-result probes still run.

A second control changes only the collection name lent to K, leaving
the admitted Rust plan untouched. With EO_WRONG unset, the public
shape and the descriptor must agree and change from 2781441385 to
671872380 for this fixture. In a separate copy, I seeded the audit's
Q1 change by calling K and then returning the body of the original
Rust shape_id. The ordinary endpoint passed, but the changed loan
failed with “shape did not follow the schema loan”, showing those
two different values. The normal and linked checks both run this
control and record the two shape values.

### G4 and the full check

The first full refresh after the audit completed on macOS arm64 in
about 15 minutes using the lane's Cargo cache. It reached all the
stages the reviewer could not observe, including the full harvest,
fixtures, default and native endpoints, model tests, trace comparison
and both skipped and changed calls. The control and integrated suites
each passed 177 origin and five dependent tests. The comparison
includes individual test names and outcomes, all nine fixtures and
the three early Plan refusals. No stage or time limit was removed.

The final ordinary ./check.sh ran from a separate archive after the
EoSlots change. The comparison inputs for the new library came from
the separate replay, wasm build and generator. The full run recomputed
them, passed the evidence comparisons and wrote the checked-in result.
It reported 553 origin and four Plan tests, 74,998 observations,
193 successful call traces, 72 skipped-call failures, 27 changed-result
failures and 46 single-word failures. All six default endpoints and
both native endpoints passed. The generated comparison now includes
30 entries. It counts distinct K entries called in the million-iteration
loop. The previously checked-in list included 27, while the review
described 23.

The final linked check passed with all six dependency libraries and
the same origin library hash. It matched the ordinary suite, both
ignored models, six default endpoints, nine fixture outputs and the
same three sets of negative controls. The two native endpoints run
only in the ordinary check.

### Limits and sample provenance

* The original styled interface rejected a 2^32 site count with LSR0105.
  The count and cursor now use u64. K reserves the upper half for
  actions, beyond the maximum length of a Rust slice of nonempty sites.
  test_eo_wide_sites crosses u32::MAX and reaches isize::MAX on a
  64-bit target. The dynamic path still skips validation.
* K reports field overflow. The host signals it using Rust's own
  arithmetic setting. [The comparison](oracle/overflow.rs) checks
  the scalar and write paths against the pinned field_number body
  with debug assertions and overflow checks independently on and off.
* [The manifest](oracle/mutation-inputs.json) distinguishes current
  samples from history. reusable now requires the same compiler pin
  and joined input. The five older files retain their original results
  separately. Changes to the current pin, joined code, runner, tests
  or recorded rows were rejected for all 14 modules.
* All 19 shared base files equal the latest snapshot 007 byte for byte.
  No path for origin appeared in the stale list.

## Previous audits

Earlier reviewers confirmed catalog, development and styled at rung 3 and
found gaps in the tests and the partial rows. The implementation and test
changes below apply to the origin crate. The nested development package
has a separate owner.

| Finding | Change | Reproduction |
|---|---|---|
| G1, A1 | Exercise enums of 9, 10, 11 and 1,000 members. The independent SHA-256 framing reproduces the two Notes shape IDs 0x1b4db809 and 0xb583e1d5. | oracle/vectors.py catalog_edges, check.sh replay and seeds. The decimal-to-hex mutation now fails. |
| G2, A7 | Place a key after a three-member enum and a second served key after two enums of 2 and 11 members. Check both the digest and descriptor. Vary key positions in one million fresh schemas alongside the recorded plans. | check.sh generate compares both streams to Rust digest_id and collection_id. Removing the member skip fails check.sh seeds. |
| G3, F1, A11, M9 | Share one little-endian length writer. Check both sides of every byte carry and u32::MAX in native and wasm replay. Store and read actual tokens of 65,535, 65,536, 70,000, 16,777,215 and 16,777,216 bytes in the native differential. | oracle/private/session.lsrk and oracle/generated.rs. Both zeroed high bytes fail the named mutations. |
| F2, M4 | Read back all four slot bytes at 2^24−1, 2^24, 0x89abcdef and u32::MAX. | test_eo_slot_bytes refuses the three-iteration writer in Rust-free replay. |
| G5, F3 | The U+0277 uppercase vector failed all three arms with the old core-eval table. Refresh all six stale files, including the JSON sorter, with exact snapshot 006 bytes. Verify every vendored base module against the latest published snapshot. | test_eo_unicode_18 expects U+A7DD. Every check reports the matched snapshots. The linked build exercises the dependency joins. |
| F4, cursor history | K hashes all bytes across separate loans and selects growth and buckets. The adapter lends frames of at most 1 MiB plus four length bytes. An aggregate byte offset no longer limits the history. | wide_inputs compares 24,000 insertions including 8,000 duplicates with HashSet, checks bucket occupancy, then queries every member. The large tokens also cross frame boundaries. |
| F4, arguments and tickets | K indexes both code coordinates with chained buckets. Ticket loans hold 256 slots each. K splits and reconstructs the full ticket identity. | Replay covers colliding keys, zero bins, malformed PCs, unpublished slots and boundary pages including u64::MAX. wide_inputs checks 16,000 write sites and three full ticket pages. |
| F4, refusals and traps | Empty shape, layout, position and reply loans trapped before the fix. A bad tag reached descriptor output. Validate structure before reading and refuse with zero. Check name length conversions in the projection. Use wrapping additions for release counters. | oracle/private/catalog.lsrk tests truncated records and bad offsets and tags. The served and paged tests cross u64::MAX. The original empty and overflow vectors failed before these changes. |
| F5, G4 | In addition to skipping calls, corrupt successful K results while keeping the successful trace. Challenge every catalog, development and styled entry and the clock bits. Corrupt the shape in each descriptor output buffer as well as the standalone shape return. | oracle/reach.py and oracle/skip.py require a real failing Rust test for each injected value. origin_endpoints checks shape_id against descriptor and a caller-specified catalog shape. In a separate scratch build I called K and discarded its answer, then returned the original Rust shape. The endpoint passed normally. The challenge gate rejected that build with “successful K result ignored” for eo_shape_id. |
| F6 | Compare length-matched cursor bytes explicitly. | test_eo_cursor_loan and test_eo_prefix_width cover unequal first and last bytes, empty, absent and truncated tokens. |
| F7 | K admits scalar and optional fields. The wire adapter lends type tags. Add a live image to the native fixture. | test_eo_field_kinds and the wrong-result check cover field selection. origin_native_image requires Accepted and then Idle in both original and integrated builds. |
| G6 | Refresh the compiler, native and wasm site counts from actual runs. The normal check compares the checked-in pin, source digest, Lean totals, generated statistics and named faults with the new result. | check.sh refresh produces a candidate in the build directory. The normal check rejects stale evidence without editing the checkout. |

## Additional checks

The linked origin adapter handles the three cleaned authorities that
previously differed from Rust. Run python3 repro/check.py to compare
the raw trailing colon, hidden empty ports, cleaned empty authority,
explicit port and the long path controls. The driver also prints the
separate compile failures for the remaining dependency and ABI gaps.

Across 14 modules the current compiler sample refused 359 of 360
changes. The earlier pin accounts for 184 of 188 separately. No sample
timed out. All five equivalents are explained individually
in [mutation-survivors.tsv](mutation-survivors.tsv). The raw outcomes
are in [oracle/mutation-results.tsv](oracle/mutation-results.tsv).

The updated Plan dependency also resolves the three outstanding test
rows. The observer records the ordinary envelope and three rejected
candidates from unmodified tests. The separate K replay reads the original
header and runs decoded-plan validation on the candidate envelopes. It
checks BadMagic, Statement and two Argument refusals. All four results
matched on native, sanitizer, Pilot and wasm32. Three additional faults
in the Plan checks were refused. These cases remain absent from the
origin call trace because Rust never enters origin for them.
