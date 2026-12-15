# receipts audit response

## F1. Scan and roster growth

The old scanner compared each item with its predecessors. It took 45–50 seconds on the reviewer’s 60,000 clean symbols. Roster selection repeatedly scanned the remaining extras. The new scanner tests the fixed set of patterns once per input and only retains hits. K stores offsets and pattern masks in Arena[RcIndex]. Heap ordering by kind, bytes and original offset puts duplicates together. The first occurrence survives. Sorting the retained prefix by offset restores source order, including separate occurrences as symbol and asset. Roster verification looks up the fixed thirteen names and sorts unknown names once before adjacent deduplication. See order.lsrk, rc_scan, rc_verify_beta_roster and test_rc_scan_order.

For H matching items or E extras, sorting needs O(H log H) or O(E log E) comparisons and the arena uses linear storage. A comparison can inspect the common byte prefix. Clean scans keep no index rows. Short output still causes an unpublished-buffer retry. A retry repeats the scan.

The full check compiles oracle/scale.rs in release mode alongside unchanged Rust. The table shows median milliseconds over seven alternating pairs after warmup on this macOS arm64 host. Each pair compares complete results. Adapter times include packing and converting the result. The earlier Linux measurements and these runs use different machines. See rung3.scaling in evidence.json for raw nanoseconds and the source hash.

| Workload | Items | Rust ms | K through adapter ms |
|---|---:|---:|---:|
| clean | 2,000 | 0.0325 | 0.0781 |
| clean | 20,000 | 0.3299 | 0.7505 |
| clean | 60,000 | 1.0284 | 1.9957 |
| leaks | 4,000 | 0.8076 | 4.6612 |
| extras | 2,000 | 0.0550 | 0.7608 |
| extras | 10,000 | 0.2663 | 4.6100 |

## F2. Pin alphabet and related faults

The original answer matched Rust. R4 widened the accepted range to 0x60. oracle/vectors.rs now uses the exact equal pin and actual from the audit, three repetitions of 0123456789abcdef followed by 0123456789abcde and byte 0x60. Rust reports “pkg: pinned_sha256 must be 64 lowercase hex characters”. Replaying the old c<96 change failed test_rc_0_47. The adjacent cases cover slash, zero, nine, colon, a, f and g. The release generator also samples 0x60. The check injects the same R4 fault on every run.

R6 now has a direct cross-kind witness with the string “AgentClip.fixture.” and a directed tag fault. R1, R2, R3, R5 and R7–R10 remain covered by digest, identity, roster policy, signer, prefix, wire and constant tests. The standalone roster constant is tested by K vectors. The Rust adapter exposes the public constant. Five million comparisons cover qualification, scanning, promotion, roster and pins, including collisions, refusal precedence and the byte-12 panic text. Rust materializes status entries and raises the slice panic indicated by K. It calls no serde codec here. Both implementation rows remain complete.

## F3. Compiler identity and clean replay

oracle/run.py checks the git revision printed by the actual Laser executable against the selected pin, records its full version and SHA-256 and rechecks identity before publishing results. Setting K_PIN to 91ed8193ec878057442a32463ff2c33e4a7b57be with the new binary made ./check.sh k exit 1 with “compiler pin mismatch”.

The read-only archive at 55f7e7a60 built native64 and wasm32 with no Rust tree supplied. The full check and benchmark used Laser 335a4d45, snapshot 006 and Rust 1.100.1 on macOS arm64. The reviewer ran the previous revision on Linux x86-64. The current run checks 62 Rust vectors and 12 private tests on optimized native, native ASan and UBSan, Pilot and Wasm. It refused 18 directed faults and 5 bypasses. All 6 enabled crate tests and 12 dependent tests passed. The release comparison checked 5,000,000 cases.

kmutate sampled 200 changes across 5 implementation files with seed 1 and up to 40 per file. The copied tree ran the committed vectors and private tests in Wasm. New private witnesses ran against isolated copies of surviving functions and their callers with an unchanged control. oracle/kmutate.tsv records 191 refusals, 1 timeouts and 8 equivalents. mutation-survivors.tsv gives each equivalence argument. The 28-second timeout affected lib.lsrk line 147 (while cell<s.len:). It is counted separately. A one-case Wasm replay used a record with an empty hash with no cells. The control returned a refusal. With the inclusive bound, rc_next calls rc_skip at the end and returns the same offset. The mutated call still timed out with three seconds for execution alone after compilation.

The ABI uses u32 slice lengths on both targets. Length conversions are checked. A field or packed image above that limit cannot cross this interface. The audit inferred that limit and this pass did not allocate a 4 GiB case.
