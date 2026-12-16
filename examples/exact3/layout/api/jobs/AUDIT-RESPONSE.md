# Jobs audit response

The independent audit confirmed all seven coverage rows. The shipped implementation agreed with Rust on the exercised inputs. The two complete rows are shaping and retirement. The live solver, transaction and receipt paths still limit the main and cold job rows and their two test rows. [Coverage](coverage.csv) records those boundaries.

## Round 3 at 31a620780c

### F1. The integrated check stopped at the overlay calls

I reproduced the unresolved `la_overlay_begin` and `la_overlay_next` calls on the integrated revision. Both entry points now use [one linker](oracle/linked.py). It asks for the lead's owner manifests, includes tree pages and paged text, and lets the lead resolve the journal and generate `exchange.lsrk`. The posting client imports that generated module. Its three clients join after generation with the published write, inline-cache, cold-context and shape-dispatch code. Mutation builds read the jobs bodies from their disposable copy.

`./check.sh linked` passed 19 cases, including eight solver names. The production gate runs those names in the focused suite. Its separate joined suite runs 11 cases, including captured frame writes. Both target builds use 2,987 symbols, 130 exchange records and 217 jobs functions reachable from tests. The old portable-tree splice and journal rename are gone.

### F2. Checked multiplication escaped the K replay

[The new cases](oracle/buckets.lsrk) drive both the pending cursor and the actual `la_jobs_rehash` export. For run 0xfffffffe and capacity 37 the independent bucket answers are 21 at serial 1 and 32 at serial 2. The second multiplication wraps. The tests also cover a capacity above u32 and rehash at the maximum serial. The unchanged focused stage passed 51 cases. In a separate copy M7 failed both new cases with arithmetic overflow.

[The fixed seeds](oracle/check.py) now require the two named failures for M7, the wide release test for M10 and the wide ticket test for M11. The older u32 free-list checks remain. The large capacities are arithmetic and row-loan tests. I did not allocate a multi-gigabyte directory. The audit reported no differing Rust answer to repair.

### Callers, sweeps and partial rows

[The witness](oracle/adapter/witness.rs) records the Rust source location at each successful binding. [The challenges](oracle/adapter/challenges.py) require each skip, discarded result and masked reply to hit the same location as its control. [Twenty-two more routes](oracle/adapter/other-sites.tsv) exercise distinct callers, including publication and lookup, synchronous and asynchronous completion, all three pool checks and the pooled probe. The four additional write cases still require test failures. A source site recorded as observed has run successfully. Only a location with a challenge result has demonstrated sensitivity.

I refreshed checkpoint, cold, native, handoff and dispatch on compiler 3214567e. Their respective refusal counts were 38, 40, 39, 40 and 39 of 40. All 196 refusals occurred in the fast stage. The [four survivors](mutation-survivors.tsv) also passed the unpruned stage. No seed timed out. [The gate](oracle/audit.py) verifies the five current input keys and raw reports, checks all 17 source digests and keeps the other 12 historical samples under their original pins. In disposable copies, changes to a vector, a TSV report, the posting module and the check script each invalidated a key. Both staged base files match snapshot 007.

The native cold driver now calls K for live versus accepted fragment selection, previous-run serial validity and mark/take of a transient decline. The paired `cold_selection` test covers missing generations, absent stores, live precedence, zero and maximum serials, a repeated mark and two takes. These changes leave the [four partial rows](coverage.csv) in place. [The lead notes](NOTES.md) describe the shared loans still needed for callback state, rollback, publication and fixture replay.

### Reproduction

I ran `./check.sh check` unmodified in a clean local clone at e621fce69b with the API and base snapshots checked out. It exited 0 on macOS arm64 with compiler 3214567e and Rust reference fa6a2bcc. Both K entries, the generated exchange module and the four Wasm files matched the separate Rust-free build byte for byte. [The regenerated evidence](evidence.json) records the commands and hashes.

* Each target approved 1,653 of 3,150 focused sites and 8,552 of 14,903 joined sites. The three native arms and Wasm passed 356 focused and 11 joined tests. All 17 fixed seeds were refused.
* Rust reproduced 245 vectors and 6,880 calls across 19 cases. All seven generated comparison families agreed. The 112 API tests, 22 columns tests, 19 provider cases and 16 paired probes on each side passed with zero ignored. The 22 targeted adapter faults failed their required assertions.
* The installed adapter has 114 bindings at 148 Rust call sites. All bindings ran. The gate observed 144 sites and challenged 136 distinct sites across 140 routes. In each of skip and discard mode, 114 routes failed a Rust test and 26 changed later calls or inputs. All 140 masked controls restored the original outcome and were detected. The four unobserved locations concern patched writes, empty layout drains, pending-post close and mark clearing. Eight further observed sites lack a separate sensitivity challenge. The evidence lists each location. These numbers describe this installation and do not establish every caller or allocation at scale.

## Audit of 03cc742837

### G1 and mutation D

The former generator chose long inputs only on iterations that also forced allocation identity. The generator now varies identity independently. Six explicit comparisons cover equal and unequal allocations at 65,535, 65,536 and 65,537 bytes. The K replay checks each length, the identity shortcut and a length mismatch. Changing the inclusive adoption guard to a strict one must fail `test_la_jobs_text_suspension`.

The paired `standing_text_boundary` probe posts equal paragraphs at revisions 2 and 1, delivers revision 1 first and asks for revision 2 on the standing allocation. Rust and K both issued [0, 0, 1] further requests. Replacing the fourth cache reply, the adoption at 65,536 bytes, gave [0, 1, 1] and failed the assertion.

### Mutation A

`test_la_jobs_wide_text` now checks all 256 possible endpoint bytes, including A0 through BF and the two adjacent non-continuation ranges. The fixed mask change from 192 to 224 must fail this K test. The million-input Rust comparison still checks request validity separately. The other eleven audit mutations were already rejected by the K replay.

### G2 and substitution S1

[Binding discovery](oracle/adapter/witness.py) reads the installed Rust calls, including the lead’s page and mark adapters. Each of the 102 entries must have a successful call marker and a specific invocation in [routes.tsv](oracle/adapter/routes.tsv). The job exports, call sites, observed entries and fixtures must agree. The 13 paired probes and seven selected stock tests run on unmodified Rust bodies too.

[The verifier](oracle/adapter/challenges.py) first runs the exact test normally. It then skips the call or replaces its reply after K returns. For a void return it changes the edited row. A test failure or a change in downstream calls or their arguments must be observable. The current 81 test failures and 21 changed call traces cover all 102 entries for each fault. A crash, timeout, missing test or missing post-call marker cannot count as a detected discard.

Finally Rust masks each challenged reply. For the cache it computes the original identity, length and equality rule. For the other internal actions it returns a fixed reply recorded from the passing fixture. These 101 fixtures replay internal protocol values. Only the cache control recomputes the rule independently. The normal outcome and downstream calls must return to the baseline, so all 102 substitutions fail the same requirement for an observable effect. I separately replaced the decision at the Rust cache caller with the auditor’s S1 rule in a disposable copy. Its ordinary assertion passed and the discarded reply had no effect. The verifier rejected it.

This check found an additional issue in the partial cold driver. The original adapter asked K to update the built-in solver table but returned the Rust permission bit. Both the pooled and freshly constructed paths now return K’s decision. The cold probe checks built-in availability, patch status and nonempty bookmark rollback. A separate cold root probe checks decline and cancellation.

## Prior findings

| Finding | Change | Check |
|---|---|---|
| F1, lost free links B and N | Assert allocation bounds as well as returned results in the compact K directories and the native adapter. The adapter uses a one-based link directory and borrows individual ticket rows. | `test_la_jobs_release_reuse` opens and drains two jobs 1,000 times. `test_la_jobs_ticket_reuse` consumes 500 batches of eight. Both original cuts are fixed negative tests in `oracle/check.py`. The paired `bounded_directories` probe repeats these workloads with real payloads. The adapter retains two used release positions in six words including the sentinel and eight used ticket positions in fifteen rows, with zero pending after each batch. |
| F2, exactly 1,024 glyphs I | Test the complete allowed window, invalid last glyph, short input and 1,025 glyphs directly in K. | `test_la_jobs_malformed_glyph_buffer`, the fixed inclusive comparison fault and the original large-reply case in jobs.rs. |
| F3, shared base | The producer refreshed its text copy. The jobs join still uses the producer's exact manifest. The lead has the handoff in [NOTES.md](NOTES.md). | `base_versions` compares both entire files byte for byte with the latest local snapshot when present. Both complete files now match 007. |
| F4, native counts, growth, offsets and replies | Keep native lengths, index arithmetic and absolute positions in u64. Borrow one release link, one ticket row or one bounded text window. Validate all four original UTF-8 endpoints. Rust explicitly requires target.end to fit u32. A context end above that limit is legal. The ticket run index remains u32 in Rust too. | The wide release, ticket, text, scheduling and reply tests cross the old ceilings, including receipt number 2^32. Tests cover the final u64 increment and its refusal. They supply synthetic absolute positions and real short slice loans. No multi-gigabyte allocation was attempted. The lead's compact K providers retain target-sized slice bounds. |
| F5, discarded comparison R9b | Mark successful generated calls and separately corrupt the value after the call. Exercise both an equal paragraph with a distinct allocation and a release with no credit. | `fault_checks` runs each case with the call skipped and with the result replaced after K returned. It requires the expected failing assertion, Cargo status 101, one failed test and the appropriate marker. A Rust fallback that ignores the altered K value would leave the case green and fail the gate. |

## Earlier review

1. **Generated comparisons.** The normal check links [generated.rs](oracle/generated.rs) to the unchanged Rust API and the K library. The deterministic stream covers one million inputs each for UTF-8, comparison, cache selection, request validation and glyph runs. It checks Rust valid-prefix lengths, byte equality, the documented window and identity rules, `ShapeRequest::is_valid` and `ShapeRequest::accepts`. Inputs include nonfinite float bit patterns, malformed byte sequences, split scalars and multi-chunk runs. The results are discrete. The seed and counts are in the evidence.
2. **Runtime fault sensitivity.** The initial four F5 runs supplement the direct K mutations. They execute after both stock suites and the paired probes, exclusively in disposable copies.
3. **Pair consumers.** The fixture remains replayed at rung 2. The original six frame-stack inputs are joined by 29 block tree-store cases. The oracle uses that consumer's chain builder and sizes 16, 64 and 256, the measured and refusing two-node cases, and 24 original and edited display/text combinations. A rolling digest covers every ordinary and anonymous key, subtree refusal, child, parent, display, text length, leaf status, epoch, reads and retirement. This exercises the fixture projection. It makes no claim for the block solver.
4. **Native-width parity.** F4 covers the earlier count and table findings, including the adapter's former job_count rejection. The K finish policy also checks both words of the fragment identity before choosing reuse, stamping and older-epoch eviction.

## Additional mutation coverage

The eight-file sample rejected 315 of 320 changes. The five equivalent edits involve one-credit polling, a non-block dispatch read, a window ending exactly at its limit and a write to the same release header word. No sampled edit timed out.

The new dispatch sample admitted an unconditional return of the requested solver. `test_la_jobs_column_route` now creates a block with a two-column style, requires redirection to Columns, and checks both same-node recursion and an explicit Grid request. The native sample also exposed missing empty comparisons, nonterminal windows and zero-length ranges. Direct K tests now exercise those inputs.

## Shared owner checks

The stock suites passed 112 API tests and 22 columns tests with ignored cases enabled. Together they called 82 distinct K exports. A separate pass ran the same 19 jobs and frame-stack cases with named K providers. All 13 probes passed in both the Rust control and the adapter. The three suites and adapter probes reached 102 exports, including 13 from the shared storage adapter. Skipping the K call and discarding its answer each failed the expected assertion on all 11 routes. Only the discarded-answer runs recorded a successful call.

The accepted-root check exercises the shared page owner through the lead’s native bridge. Other probes cover the nested and text providers, receipt diff, ordered overlays, saved marks, inline replies, frame entry and exit, comparison and release. One million additional text frame inputs agreed with Rust, including 100,116 refused conversions. The [six-file sample](oracle/seam-mutations.json) rejected 234 changes and left six reviewed equivalents. The three refreshed samples rejected 119 of 120 mutations. The surviving window edit returns the identical endpoint at equality. The other eleven ledgers retain their original results. Their historical input hashes and pins were reconstructed from the paired checkouts named in the reports. They are excluded from the current run count.

## Earlier reproduction

Run `./check.sh` for the full gate, `./check.sh build` for the independent Rust-free build and `./oracle/mutate.sh native.lsrk shaping.lsrk text_frame.lsrk` for the three refreshed files. [README.md](README.md) lists the environment. The [mutation report](oracle/mutations.json) records the implementation digests. Each equivalent change has a source location and reason in [mutation-survivors.tsv](mutation-survivors.tsv). The [run evidence](evidence.json) lists the actual test arms, generated comparisons, Rust suites, export calls, fixed mutations and fault runs.
