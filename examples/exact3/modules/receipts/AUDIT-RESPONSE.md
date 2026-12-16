# receipts audit response

## Round 3

The reviewer confirmed both implementation rows and reported no public discrepancy. N1 concerned the recorder. I added the repeated cell before changing it and saw test_rc_2_60 fail on all three arms. The recorder now asks stock Rust for each occurrence separately and takes admission and failure order from the whole call. It asserts that folding the stream with last-write-wins reproduces the final map. Vectors exercise both overwrite orders and four consecutive occurrences.

A single call now crosses the ABI in parts when the input estimate exceeds 64 MiB. K compares equally sized windows, drives binary search over borrowed strings, matches support and receipt columns, and assigns roster slots. Rust retains the strings, follows the cursor and materializes the public fields. Each promotion page contains a single cell, the first matching support row and at most one matching receipt. The signer check runs once on a header page. K decides each cell and emits the reason and failure templates. The adapter expands loan IDs once and folds the pages in request order. Full digests are compared before their prefixes are projected. The bar only needs to distinguish a 64-byte digest from longer input.

The scan uses 1 MiB windows overlapping by 19 bytes. K unions the masks and replays matched needles through the same declaration-order selection. Duplicate items are indexed separately for symbols and assets. The roster skips thirteen probes for names outside @exact/ and reserves output space for the input and fixed failures. The initial optimization trapped on short names in test_rc_5_60. Checking length before eq_at fixed it. test_rc_empty_roster_destination now catches deletion of the zero-capacity guard.

The full differential compared a 4,294,967,296-byte clean asset, a 4,298,154,061-byte logical roster, a 4,294,967,396-byte pin error and 4,350 leaks totaling 4,561,666,650 bytes. The scan took 1,472 ms in Rust and 2,733 ms through the adapter. A second scratch build lowered the transfer threshold to 128 bytes and compared 20,000 cases per operation. These 100,000 additional checks are separate from the main generated count. Public calls still need enough address space for the Rust results. Direct rc_run calls, including inline test operation 3, retain the single-buffer contract.

For N2 I refreshed schema/validate and compared the vendored files to their upstream sources. These unused copies are outside oracle/order. The base refresh reported snapshot 007.

## Current verification

The read-only archive at 71193f785a built native64 and wasm32 without a Rust tree. The full check and benchmark used Laser 3214567e, snapshot 007 and rustc 1.100.1 on macOS arm64. All 71 Rust vectors and 16 private tests passed on optimized native, native ASan and UBSan, Pilot and Wasm. The check refused 21 directed faults and 11 runtime bypasses. All 6 enabled crate tests and 12 dependent tests passed. The release comparison checked 5,000,000 cases. Each target recorded 554 Lean approvals and 402 residual checks.

The inventory checks 19 adapter call sites. In scratch, deleting each call separately failed the inventory. Keeping the call and substituting a default answer failed the input hash check before compilation. The live bypass trial separately forces an early default return at each K binding or dispatch code. Each directed K fault failed a named Wasm test. The full control still runs all three laser test arms, both Lean targets and Wasm.

The ledger contains 229 refusals, 1 timeout and 10 equivalent mutations. See mutation-survivors.tsv. oracle/kmutate-pins.tsv preserves the compiler and source, vector and test hashes per sample. oracle/replay-inputs.json identifies the current checkout, including scripts and vendored sources. Historical samples retain their original pins.

## Round 2

The original adapter duplicated each matching item in a single serialized result. With 1,450 distinct 1 MiB views of one ASCII buffer and three leak kinds per item, Rust returned 4,350 leaks containing 4,561,666,650 bytes. The adapter’s third buffer exceeded u32::MAX and the binding returned OverflowTrap at lib.rs line 91. I added oracle/large.rs first and observed the same panic with this compiler.

The adapter now calls rc_run operation 7. K validates the input, collects and deduplicates hits, orders them and writes a five-byte record per leak. The first four bytes point to the item length in the packed input and the last byte names the selected pattern. K writes the kind and fix after the first reference to each pattern. The Rust adapter expands these records directly into owned ReleaseLeak values. Its only shared metadata is the fifteen-slot lookup for descriptions supplied by K. Operation 3 retains the self-contained format for direct vectors. Both paths call rc_scan_output.

A matched input has nine framing bytes and at least nine item bytes. A symbol produces at most three five-byte records and an asset at most one. There are at most fifteen descriptions, together below 2 KiB. Thus even a maximum-length packed input has ample space for its compact answer in a u32 slice. The public vector of Rust strings can exceed 4 GiB. The general retry loop caps the destination below the reserved u32 sentinel. Scanner arena exhaustion has a separate status so it cannot trigger buffer growth.

The full run used EXACT3_LARGE_SCAN=1 ./check.sh. The fixture embeds L0InterpreterFixtureEdgeAdapterAgentClip every 64 KiB. It checks every item against its input view before dropping each large result, then compares all ordered kind and fix pairs. The default check uses 4 KiB views to bound memory. The large variant can require over 9 GB for the Rust reference and its deduplication set. See rung3.scan_expansion in evidence.json. test_rc_compact_scan and test_rc_reference_bounds exercise shared descriptions, multiple kinds, duplicates, the last legal byte, a short destination and large offsets.

## Round 1

### F1. Scan and roster growth

The old scanner compared each item with its predecessors. It took 45–50 seconds on the reviewer’s 60,000 clean symbols. Roster selection repeatedly scanned the remaining extras. The new scanner tests the fixed set of patterns once per input and only retains hits. K stores offsets and pattern masks in Arena[RcIndex]. Heap ordering by kind, bytes and original offset puts duplicates together. The first occurrence survives. Sorting the retained prefix by offset restores source order, including separate occurrences as symbol and asset. Roster verification looks up the fixed thirteen names and sorts unknown names once before adjacent deduplication. See order.lsrk, rc_scan, rc_verify_beta_roster and test_rc_scan_order.

For the contiguous path with H matching items or E extras, sorting needs O(H log H) or O(E log E) comparisons and the arena uses linear storage. A comparison can inspect the common byte prefix. Clean scans keep no index rows. Short output still causes an unpublished-buffer retry. A retry repeats the scan.

The full check compiles oracle/scale.rs in release mode alongside unchanged Rust. The table shows median milliseconds over seven alternating pairs after warmup on this macOS arm64 host. Each pair compares complete results. Adapter times include packing and converting the result. The earlier Linux measurements and these runs use different machines. See rung3.scaling in evidence.json for raw nanoseconds and the source hash.

| Workload | Items | Rust ms | K through adapter ms |
|---|---:|---:|---:|
| clean | 2,000 | 0.0335 | 0.0783 |
| clean | 20,000 | 0.3358 | 0.8126 |
| clean | 60,000 | 1.0099 | 2.4676 |
| leaks | 4,000 | 0.8150 | 1.1951 |
| extras | 2,000 | 0.0603 | 0.4783 |
| extras | 10,000 | 0.2509 | 2.4075 |

### F2. Pin alphabet and related faults

The original answer matched Rust. R4 widened the accepted range to 0x60. oracle/vectors.rs now uses the exact equal pin and actual from the audit, three repetitions of 0123456789abcdef followed by 0123456789abcde and byte 0x60. Rust reports “pkg: pinned_sha256 must be 64 lowercase hex characters”. Replaying the old c<96 change failed test_rc_0_47. The adjacent cases cover slash, zero, nine, colon, a, f and g. The release generator also samples 0x60. The check injects the same R4 fault on every run.

R6 now has a direct cross-kind witness with the string “AgentClip.fixture.” and a directed tag fault. R1, R2, R3, R5 and R7–R10 remain covered by digest, identity, roster policy, signer, prefix, wire and constant tests. The standalone roster constant is tested by K vectors. The Rust adapter exposes the public constant. Five million comparisons cover qualification, scanning, promotion, roster and pins, including collisions, refusal precedence and the byte-12 panic text. Rust materializes status entries and raises the slice panic indicated by K. It calls no serde codec here. Both implementation rows remain complete.

### F3. Compiler identity

oracle/run.py checks the git revision reported by Laser against the selected pin and records both the complete version and binary SHA-256. It checks again before publishing. Setting K_PIN to the previous revision made ./check.sh k exit 1 with “compiler pin mismatch”. Slice lengths remain u32 on both targets.
