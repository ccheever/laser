# doubles audit response

## Round 2

The reviewer verified both rows and rejected Dd1–Dd3 in the timer heap. This pass moved L0 outcome tags, error code and message bytes, and sample timestamps into K table images. db_table replaces and orders records. db_slot identifies the opaque payload loan. Rust retains arbitrary JSON, the caller-visible mutable L1SessionHost maps, live reducer dispatch and typed projections. ordered_loan_replacement checks replacement in reverse insertion order, embedded NUL, Unicode, an exact u64 payload and the maximum timestamp. The original tests and the seeded Rust comparison run against this adapter. The implementation stays partial.

## Current verification

The read-only archive at d8e1395807 built native64 and wasm32 with no Rust tree supplied. The full check and benchmark used Laser 3214567e, snapshot 007 and rustc 1.100.1 on macOS arm64. All 58 Rust vectors and 26 private tests passed on optimized native, native ASan and UBSan, Pilot and Wasm. The check refused 25 directed faults and 23 bypasses. All 4 enabled crate tests and 9 dependent tests passed. The seeded release comparison checked 5,000,000 cases.

oracle/kmutate-pins.tsv identifies the actual compiler and input hashes for each file. Unchanged implementation files retain the 335a4d45 sweep. The edited files use 3214567e. Each copied tree replayed committed vectors and private tests in Wasm. The ledger includes 234 refused mutations, 1 timeouts and 5 equivalents. See mutation-survivors.tsv for the reasons. Timeouts are counted separately from refusals.

## Round 1

### Timer growth and D1–D6

The reviewer identified a quadratic insertion sort when many timers become due in reverse order. db_due now freezes the due rows in Arena[DbWake] and heap sorts in K. db_sift accepts the private named comparator db_before. It orders by time and then ID in O(D log D) comparisons over D due timers. The callback may change the live timer map after this snapshot. Tests cover 129 reversed ties, mixed times, heap construction, a short result and inconsistent lengths. The directed tie mutation checks D2. The unused DB_MAX_REORDER is gone.

D1, D3, D4 and D6 are covered by the schedule windows, swaps, checked and wrapping overflow and duplicate-prefix cases. D5 is equivalent. At n=1 the upper bound is u64::MAX minus zero, which a u64 cannot exceed. Both empty and one-element inputs are covered.

The implementation stays partial. A named private function can order rows. A caller-supplied L1Reducer with arbitrary mutable state still needs a live Rust call. Rust exposes the mutable host collections and projects reducer and door JSON. The four original crate tests exercise K.

### F3. Compiler identity

oracle/run.py checks the git revision reported by Laser against the selected pin and records both the complete version and binary SHA-256. It checks again before publishing. Setting K_PIN to the previous revision made ./check.sh k exit 1 with “compiler pin mismatch”. Slice lengths remain u32 on both targets.
