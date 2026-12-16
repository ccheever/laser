# doubles audit response

## Round 2

The reviewer verified both rows and rejected Dd1–Dd3 in the timer heap. This pass moved L0 outcome tags, error code and message bytes, and sample timestamps into K table images. db_table replaces and orders records. db_slot identifies the opaque payload loan. Rust retains arbitrary JSON, the caller-visible mutable L1SessionHost maps, live reducer dispatch and typed projections. ordered_loan_replacement checks replacement in reverse insertion order, embedded NUL, Unicode, an exact u64 payload and the maximum timestamp. The original tests and the seeded Rust comparison run against this adapter. The implementation stays partial.

## Update 7

The public K record DbBinding stores key and metadata spans and a dense payload slot. db_lookup searches sorted rows. db_bind inserts, replaces or removes a binding into disjoint row and byte buffers. It compacts the slots in the same operation. Rust lends JSON at the returned slot and no longer sorts payloads or searches again after writing. The same K files serve the notification adapter.

Generated Float bounds include positive and negative zero, both infinities, NaN, a subnormal and arbitrary bit patterns. For finite minima the generator checks the bits against the Rust result. For nonfinite minima both JSON results must be null. The caller can still mutate the L1 host and supply an arbitrary L1Reducer.

## Current verification

The read-only archive at 201ae7b3e6 built native64 and wasm32 without a Rust tree. The full check and benchmark used Laser 3214567e, snapshot 007 and rustc 1.100.1 on macOS arm64. All 58 Rust vectors and 28 private tests passed on optimized native, native ASan and UBSan, Pilot and Wasm. The check refused 25 directed faults and 24 bypasses. All 4 enabled crate tests and 9 dependent tests passed. The seeded release comparison checked 5,000,000 cases.

The runner compares the 24 expected adapter call sites with oracle/calls.txt before building. Deleting each site separately in a scratch copy triggered the inventory check. The live bypass trial also forces a default return at each selected ABI entry or dispatch code. Directed mutations require a failed test in a complete compiler report. An entry error cannot count as a refusal.

Each row in oracle/kmutate-pins.tsv records the pin and source and replay hashes for its sample. Unchanged files retained their previous results. The ledger records 290 refusals, 3 timeouts and 13 equivalents. See mutation-survivors.tsv for the reasons.

## Round 1

### Timer growth and D1–D6

The reviewer identified a quadratic insertion sort when many timers become due in reverse order. db_due now freezes the due rows in Arena[DbWake] and heap sorts in K. db_sift accepts the private named comparator db_before. It orders by time and then ID in O(D log D) comparisons over D due timers. The callback may change the live timer map after this snapshot. Tests cover 129 reversed ties, mixed times, heap construction, a short result and inconsistent lengths. The directed tie mutation checks D2. The unused DB_MAX_REORDER is gone.

D1, D3, D4 and D6 are covered by the schedule windows, swaps, checked and wrapping overflow and duplicate-prefix cases. D5 is equivalent. At n=1 the upper bound is u64::MAX minus zero, which a u64 cannot exceed. Both empty and one-element inputs are covered.

The implementation stays partial. A named private function can order rows. A caller-supplied L1Reducer with arbitrary mutable state still needs a live Rust call. Rust exposes the mutable host collections and projects reducer and door JSON. The four original crate tests exercise K.

### F3. Compiler identity

oracle/run.py checks the git revision reported by Laser against the selected pin and records both the complete version and binary SHA-256. It checks again before publishing. Setting K_PIN to the previous revision made ./check.sh k exit 1 with “compiler pin mismatch”. Slice lengths remain u32 on both targets.
