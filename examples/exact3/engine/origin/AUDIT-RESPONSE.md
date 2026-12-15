# Response to the two origin audits

Both reviewers confirmed catalog, development and styled at rung 3 and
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

The automatic audit covered 14 implementation files. Tests refused 542
of 548 seeded changes. The six remaining changes are explained individually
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
