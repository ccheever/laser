# notifications audit response

## N1–N6 and live state

N6 previously required the scalar comparison. test_nt_trim_next_line now checks 132, 133 and 134 and the check injects a whitespace fault. N1, N3, N4 and N5 are covered by queue, rank, reminder ID and trim cases. N2 is equivalent on a sorted unique map. An equal old pair is dropped either way. Inserting before the next larger key or at the end yields the same sequence. The private tests exercise insertion, replacement and removal.

K table images now own channel and delivery membership, subscription presence, reminder routes and queued operation names. nt_wake_queue stores and consumes request and lease pairs through NtWake rows in loaned storage. test_nt_wakeup_rows, test_nt_full_image_and_queue_limits and replace_route_and_payload_together check queue bounds, overflow, replacement, removal and JSON association. Rust retains the borrowed channel view, arbitrary JSON and error payloads, typed action slices, live ModuleDoor calls and schema conversions.

Both source rows stay partial. Three tests inspect platform source only. Two ignored Swift cases fail on the stock fixture and adapter at ExactNotifications.swift line 72 because Some is unresolved. See oracle/swiftstock.log and oracle/swift.log. The test rows therefore remain partial and untouched respectively.

## F3. Compiler identity and clean replay

oracle/run.py checks the git revision printed by the actual Laser executable against the selected pin, records its full version and SHA-256 and rechecks identity before publishing results. Setting K_PIN to 91ed8193ec878057442a32463ff2c33e4a7b57be with the new binary made ./check.sh k exit 1 with “compiler pin mismatch”.

The read-only archive at 596f6c0a4 built native64 and wasm32 with no Rust tree supplied. The full check and benchmark used Laser 335a4d45, snapshot 006 and Rust 1.100.1 on macOS arm64. The reviewer ran the previous revision on Linux x86-64. The current run checks 178 Rust vectors and 21 private tests on optimized native, native ASan and UBSan, Pilot and Wasm. It refused 30 directed faults and 18 bypasses. All 12 enabled crate tests and 10 dependent tests passed. The release comparison checked 5,112,064 cases.

kmutate sampled 160 changes across 5 implementation files with seed 1 and up to 40 per file. The copied tree ran the committed vectors and private tests in Wasm. New private witnesses ran against isolated copies of surviving functions and their callers with an unchanged control. oracle/kmutate.tsv records 159 refusals, 0 timeouts and 1 equivalents. mutation-survivors.tsv gives each equivalence argument.

The ABI uses u32 slice lengths on both targets. Length conversions are checked. A field or packed image above that limit cannot cross this interface. The audit inferred that limit and this pass did not allocate a 4 GiB case.
