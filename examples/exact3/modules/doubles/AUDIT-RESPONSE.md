# doubles audit response

## Timer growth and D1–D6

The reviewer identified a quadratic insertion sort when many timers become due in reverse order. db_due now freezes the due rows in Arena[DbWake] and heap sorts in K. db_sift accepts the private named comparator db_before. It orders by time and then ID in O(D log D) comparisons over D due timers. The callback may change the live timer map after this snapshot. Tests cover 129 reversed ties, mixed times, heap construction, a short result and inconsistent lengths. The directed tie mutation checks D2. The unused DB_MAX_REORDER is gone.

D1, D3, D4 and D6 are covered by the schedule windows, swaps, checked and wrapping overflow and duplicate-prefix cases. D5 is equivalent. At n=1 the upper bound is u64::MAX minus zero, which a u64 cannot exceed. Both empty and one-element inputs are covered.

The implementation stays partial. A named private function can order rows. A caller-supplied L1Reducer with arbitrary mutable state still needs a live Rust call. Rust exposes the mutable host collections and projects reducer and door JSON. The four original crate tests exercise K.

## F3. Compiler identity and clean replay

oracle/run.py checks the git revision printed by the actual Laser executable against the selected pin, records its full version and SHA-256 and rechecks identity before publishing results. Setting K_PIN to 91ed8193ec878057442a32463ff2c33e4a7b57be with the new binary made ./check.sh k exit 1 with “compiler pin mismatch”.

The read-only archive at 533837db0 built native64 and wasm32 with no Rust tree supplied. The full check and benchmark used Laser 335a4d45, snapshot 006 and Rust 1.100.1 on macOS arm64. The reviewer ran the previous revision on Linux x86-64. The current run checks 58 Rust vectors and 26 private tests on optimized native, native ASan and UBSan, Pilot and Wasm. It refused 25 directed faults and 23 bypasses. All 4 enabled crate tests and 9 dependent tests passed. The release comparison checked 5,000,000 cases.

kmutate sampled 240 changes across 6 implementation files with seed 1 and up to 40 per file. The copied tree ran the committed vectors and private tests in Wasm. New private witnesses ran against isolated copies of surviving functions and their callers with an unchanged control. oracle/kmutate.tsv records 234 refusals, 1 timeouts and 5 equivalents. mutation-survivors.tsv gives each equivalence argument. The 28-second timeout affected defaults.lsrk line 178 (while at<keys.len:). It is counted separately. A one-case Wasm replay looked up an absent key in an empty table. The control returned -1. With the inclusive bound, db_skip returns the same offset at the end of the table. The mutated call still timed out with three seconds for execution alone after compilation.

The ABI uses u32 slice lengths on both targets. Length conversions are checked. A field or packed image above that limit cannot cross this interface. The audit inferred that limit and this pass did not allocate a 4 GiB case.
