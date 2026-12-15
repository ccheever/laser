# Origin start audit response

Both reviews confirmed the three complete source rows and nine replayed
test rows at rung 3. The [coverage table](coverage.csv) now names the
path and message responsibilities more precisely. No source file was
partial or untouched. The fixes are in `59a1e432b` and `3746b0fa1`.

## Findings from the later review

| Finding | Change and regression |
| --- | --- |
| 1. Mutant I lost elapsed time for one outstanding request | [The K replay](oracle/private.lsrk) drives one answer through the end sequence and checks frame word 12 before and after delivery. [The native test](oracle/state.rs) compares zero requests with one prequeued answer. It delays delivery inside the measured interval and checks that the reported wait is positive and bounded by the call's elapsed time. The original timeout and four-answer cases remain. Changing the guard to `>1` failed both `test_ost_one_answer` and the native `single_answer` assertion on `waited.is_zero()`. Relinking the original K library restored the native pass. |
| 2. Mutant G skipped the first key byte | [The path oracle](oracle/harvest.rs) and [committed vectors](oracle/vectors.tsv) add eight keys for `/x` with only the first byte varied. The exact `G` followed by 63 lowercase a's gives `AccountKey`. Lowercase hex at byte zero succeeds. Starting the loop at one fails `test_ost_46`. This also covers earlier finding 1 and M1. |
| 3. Fault S bypassed two shared calls | [The runtime controls](oracle/skip.py) distinguish writer events and both reason payloads. The new `start_sites` test joins a start and supplies an engine with no opening work. The joining and already-open engine probes each require the injected error from their own K call. Substituting either matching Rust answer in the scratch adapter was detected. |

## Additional findings from the earlier review

| Finding | Change and regression |
| --- | --- |
| 2. Faults C and D bypassed product links and the start deadline | The `product` test calls `Why::product_links` alone. The `start_sites` test asks for the deadline before any end call. A separate probe checks the end deadline through its caller. I replaced both with the Rust answers in scratch and verified that each missing call failed its own control. The original retry, path, and envelope probes remain. |
| 3. M5 and M14 dropped the outer refusal tag | [The replay generator](oracle/replay.py) supplies kind 2 with both nested store tags, including detail `WRONG`. Both must retain the no-app-id text. The regular kind 7 vectors check pass-through and redaction. The two dropped-tag faults fail `test_ost_wrong_family_2` and `test_ost_wrong_family_1`. |
| 3. M7 ignored the partition at stage 25 | `test_ost_defensive_install` checks a partition and an account source together, then the same source alone. The first gives code 5 and the second gives 6. |
| 3. M4 dropped the capacity overflow guard | [Message sizing](refused.lsrk) compares the full u64 requirement against available bytes. There is no narrowed overflow sentinel. Tests cover u32::MAX and the next byte, exact and short buffers, and a valid two-byte diagnostic. A fault that accepts sizes over u32::MAX is seeded in [faults.py](oracle/faults.py). |
| 4. Fixed headroom and redacted details could cause a panic | K measures only the fields in the chosen template. It never requests access-denied system text. The old check failed `test_ost_exact_envelope`, `test_ost_capacity_edge` and `test_ost_denied_edge`. The new tests cover a 46-byte exact buffer, the 45-byte prefix at the u32 boundary and an unused maximum-length detail. Native `wide_message` exercises literal and field requests, including a UTF-8 scalar across a loan boundary. |
| 4. Rust preclassified relative paths | [K](path.lsrk) reads the first byte for both account paths and startup admission. Empty or relative bases win over key errors. The driver lends at most one byte for this decision. `wide_path` checks oversized bases with and without a final slash, invalid keys and relative paths. |
| 4. Unused dependency copies had drifted | Refreshed the partition writer's load file and the collection API's messages, origin and store files. All ten copies matched the integration checkout byte for byte. Only store API and engine API model are joined. This crate has no vendored base file and no entry in the stale-base list. |

The adapter also preserves the original returned post in the debug panic
payload. The [K guard tests](oracle/private.lsrk) cover the profile split.
The native driver copies large fields and bases in loans of at most 65,536 bytes.
The u32 and u64 ceiling checks use synthetic lengths. No multi-gigabyte
allocation was attempted.

## Reproduction

Run `./check.sh k` with `RUST_TREE` unset, then set it to the pinned
Exact3 checkout and run `./check.sh all`. The full check includes the
generated comparisons, runtime controls, unmodified tests, 28 named
faults, and a 40-fault sample on each of the five implementation files.
See [the run record](evidence.json) and [the operator results](mutation-results.tsv).
The [historical survivor](mutation-survivors.tsv) describes a preliminary
saturating addition. The final code returns zero for overflow, preserving
the exact maximum. Repeating that comparison mutation now fails
`test_ost_exact_limits`. The runner requires every sampled fault to fail.
