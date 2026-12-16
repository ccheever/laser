# notifications audit response

## Round 2

The reviewer verified the four rows and refused N7–N9. The core now keeps the exact action strings produced by nt_action in an nt_table queue. nt_batch and the vendored door stream code control admission, closure and whole-batch delivery. The Rust adapter turns the returned fields into public strings. packed_action_batches covers a full queue, repeated drains, reuse and closure. Silent wakes and door calls still lend arbitrary JSON and typed results. The three platform source checks and two ignored Swift cases retain their earlier status.

## Current verification

The read-only archive at 3dc90a07ba built native64 and wasm32 with no Rust tree supplied. The full check and benchmark used Laser 3214567e, snapshot 007 and rustc 1.100.1 on macOS arm64. All 178 Rust vectors and 21 private tests passed on optimized native, native ASan and UBSan, Pilot and Wasm. The check refused 30 directed faults and 18 bypasses. All 12 enabled crate tests and 10 dependent tests passed. The seeded release comparison checked 5,112,064 cases.

oracle/kmutate-pins.tsv identifies the actual compiler and input hashes for each file. Unchanged implementation files retain the 335a4d45 sweep. The edited files use 3214567e. Each copied tree replayed committed vectors and private tests in Wasm. The ledger includes 159 refused mutations, 0 timeouts and 1 equivalents. See mutation-survivors.tsv for the reasons. Timeouts are counted separately from refusals.

## Round 1

### N1–N6 and live state

N6 previously required the scalar comparison. test_nt_trim_next_line now checks 132, 133 and 134 and the check injects a whitespace fault. N1, N3, N4 and N5 are covered by queue, rank, reminder ID and trim cases. N2 is equivalent on a sorted unique map. An equal old pair is dropped either way. Inserting before the next larger key or at the end yields the same sequence. The private tests exercise insertion, replacement and removal.

K table images now own channel and delivery membership, subscription presence, reminder routes and queued operation names. nt_wake_queue stores and consumes request and lease pairs through NtWake rows in loaned storage. test_nt_wakeup_rows, test_nt_full_image_and_queue_limits and replace_route_and_payload_together check queue bounds, overflow, replacement, removal and JSON association. Rust retains the borrowed channel view, arbitrary JSON and error payloads, typed action slices, live ModuleDoor calls and schema conversions.

Both source rows stay partial. Three tests inspect platform source only. Two ignored Swift cases fail on the stock fixture and adapter at ExactNotifications.swift line 72 because Some is unresolved. See oracle/swiftstock.log and oracle/swift.log. The test rows therefore remain partial and untouched respectively.

### F3. Compiler identity

oracle/run.py checks the git revision reported by Laser against the selected pin and records both the complete version and binary SHA-256. It checks again before publishing. Setting K_PIN to the previous revision made ./check.sh k exit 1 with “compiler pin mismatch”. Slice lengths remain u32 on both targets.
