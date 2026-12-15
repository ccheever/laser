# Jobs audit response

Both reviews confirmed the same seven rows. Neither reported a wrong answer on an exercised input. The two complete rows are shaping and retirement. The live solver, transaction and receipt paths still limit the main and cold job rows and their two test rows. [Coverage](coverage.csv) records those boundaries.

## Later review

| Finding | Change | Check |
|---|---|---|
| F1, lost free links B and N | Assert allocation bounds as well as returned results in the compact K directories and the native adapter. The adapter uses a one-based link directory and borrows individual ticket rows. | `test_la_jobs_release_reuse` opens and drains two jobs 1,000 times. `test_la_jobs_ticket_reuse` consumes 500 batches of eight. Both original cuts are fixed negative tests in `oracle/check.py`. The paired `bounded_directories` probe repeats these workloads with real payloads. The adapter retains two used release positions in six words including the sentinel and eight used ticket positions in fifteen rows, with zero pending after each batch. |
| F2, exactly 1,024 glyphs I | Test the complete allowed window, invalid last glyph, short input and 1,025 glyphs directly in K. | `test_la_jobs_malformed_glyph_buffer`, the fixed inclusive comparison fault and the original large-reply case in jobs.rs. |
| F3, shared base | The stale text copy belongs to the text producer. No jobs copy is listed in the coordinator inventory. The jobs join still uses the producer's exact manifest. The lead has the handoff in [NOTES.md](NOTES.md). | `base_versions` compares the table and the declarations of base_compare, base_scalar, base_emit and base_validate with snapshot 006 when the snapshot tree is present. All four functions match. Evidence records hashes and matching snapshots. The full text file still matches 001 and 002 at the reviewed integration revision. |
| F4, native counts, growth, offsets and replies | Keep native lengths, index arithmetic and absolute positions in u64. Borrow one release link, one ticket row or one bounded text window. Validate all four original UTF-8 endpoints. Rust explicitly requires target.end to fit u32. A context end above that limit is legal. The ticket run index remains u32 in Rust too. | The wide release, ticket, text, scheduling and reply tests cross the old ceilings, including receipt number 2^32. Tests cover the final u64 increment and its refusal. They supply synthetic absolute positions and real short slice loans. No multi-gigabyte allocation was attempted. The lead's compact K providers retain target-sized slice bounds. |
| F5, discarded comparison R9b | Mark successful generated calls and separately corrupt the value after the call. Exercise both an equal paragraph with a distinct allocation and a release with no credit. | `fault_checks` runs each case with the call skipped and with the result replaced after K returned. It requires the expected failing assertion, Cargo status 101, one failed test and the appropriate marker. A Rust fallback that ignores the altered K value would leave the case green and fail the gate. |

## Earlier review

1. **Generated comparisons.** The normal check links [generated.rs](oracle/generated.rs) to the unchanged Rust API and the K library. The deterministic stream covers one million inputs each for UTF-8, comparison, cache selection, request validation and glyph runs. It checks Rust valid-prefix lengths, byte equality, the documented window and identity rules, `ShapeRequest::is_valid` and `ShapeRequest::accepts`. Inputs include nonfinite float bit patterns, malformed byte sequences, split scalars and multi-chunk runs. The results are discrete. The seed and counts are in the evidence.
2. **Runtime fault sensitivity.** The four F5 runs supplement the direct K mutations. They execute after both stock suites and the paired probes, exclusively in disposable copies.
3. **Pair consumers.** The fixture remains replayed at rung 2. The original six frame-stack inputs are joined by 29 block tree-store cases. The oracle uses that consumer's chain builder and sizes 16, 64 and 256, the measured and refusing two-node cases, and 24 original and edited display/text combinations. A rolling digest covers every ordinary and anonymous key, subtree refusal, child, parent, display, text length, leaf status, epoch, reads and retirement. This exercises the fixture projection. It makes no claim for the block solver.
4. **Native-width parity.** F4 covers the earlier count and table findings, including the adapter's former job_count rejection. The K finish policy also checks both words of the fragment identity before choosing reuse, stamping and older-epoch eviction.

## Additional mutation coverage

The eight-file sample rejected 315 of 320 changes. The five equivalent edits involve one-credit polling, a non-block dispatch read, a window ending exactly at its limit and a write to the same release header word. No sampled edit timed out.

The new dispatch sample admitted an unconditional return of the requested solver. `test_la_jobs_column_route` now creates a block with a two-column style, requires redirection to Columns, and checks both same-node recursion and an explicit Grid request. The native sample also exposed missing empty comparisons, nonterminal windows and zero-length ranges. Direct K tests now exercise those inputs.

## Reproduction

Run `./check.sh` for the full gate, `./check.sh build` for the independent Rust-free build and `./oracle/mutate.sh` for the per-file sample. [README.md](README.md) lists the environment. The [mutation report](oracle/mutations.json) records the implementation digests. Each equivalent change has a source location and reason in [mutation-survivors.tsv](mutation-survivors.tsv). The [run evidence](evidence.json) lists the actual test arms, generated comparisons, Rust suites, export calls, fixed mutations and fault runs.
