# receipts audit response

## Round 2

The original adapter duplicated each matching item in a single serialized result. With 1,450 distinct 1 MiB views of one ASCII buffer and three leak kinds per item, Rust returned 4,350 leaks containing 4,561,666,650 bytes. The adapter’s third buffer exceeded u32::MAX and the binding returned OverflowTrap at lib.rs line 91. I added oracle/large.rs first and observed the same panic with this compiler.

The adapter now calls rc_run operation 7. K validates the input, collects and deduplicates hits, orders them and writes a five-byte record per leak. The first four bytes point to the item length in the packed input and the last byte names the selected pattern. K writes the kind and fix after the first reference to each pattern. The Rust adapter expands these records directly into owned ReleaseLeak values. Its only shared metadata is the fifteen-slot lookup for descriptions supplied by K. Operation 3 retains the self-contained format for direct vectors. Both paths call rc_scan_output.

A matched input has nine framing bytes and at least nine item bytes. A symbol produces at most three five-byte records and an asset at most one. There are at most fifteen descriptions, together below 2 KiB. Thus even a maximum-length packed input has ample space for its compact answer in a u32 slice. The public vector of Rust strings can exceed 4 GiB. The general retry loop caps the destination below the reserved u32 sentinel. Scanner arena exhaustion has a separate status so it cannot trigger buffer growth.

The full run used EXACT3_LARGE_SCAN=1 ./check.sh. The fixture embeds L0InterpreterFixtureEdgeAdapterAgentClip every 64 KiB. It checks every item against its input view before dropping each large result, then compares all ordered kind and fix pairs. The default check uses 4 KiB views to bound memory. The large variant can require over 9 GB for the Rust reference and its deduplication set. See rung3.scan_expansion in evidence.json. test_rc_compact_scan and test_rc_reference_bounds exercise shared descriptions, multiple kinds, duplicates, the last legal byte, a short destination and large offsets.

The packed input must still fit u32. Inline operation 3, promotion, roster and pin outputs require a contiguous destination below u32::MAX. Those limits are stated in coverage.csv and were not exercised with multi-gigabyte inputs for the other operations. The reviewer refused all fourteen receipt mutations at rung 2.

On this run Rust took 1,389 ms and K through the adapter took 8,569 ms. Both returned 4,350 leaks totaling 4,561,666,650 bytes.

## Update 7

No receipt implementation changed. The full size comparison again covered all 4,561,666,650 output bytes. The narrower input and inline output limits from round two still apply.

## Current verification

The read-only archive at 6d19310df2 built native64 and wasm32 without a Rust tree. The full check and benchmark used Laser 3214567e, snapshot 007 and rustc 1.100.1 on macOS arm64. All 62 Rust vectors and 14 private tests passed on optimized native, native ASan and UBSan, Pilot and Wasm. The check refused 21 directed faults and 5 bypasses. All 6 enabled crate tests and 12 dependent tests passed. The seeded release comparison checked 5,000,000 cases.

The runner compares the 6 expected adapter call sites with oracle/calls.txt before building. Deleting each site separately in a scratch copy triggered the inventory check. The live bypass trial also forces a default return at each selected ABI entry or dispatch code. Directed mutations require a failed test in a complete compiler report. An entry error cannot count as a refusal.

Each row in oracle/kmutate-pins.tsv records the pin and source and replay hashes for its sample. Unchanged files retained their previous results. The ledger records 191 refusals, 1 timeouts and 8 equivalents. See mutation-survivors.tsv for the reasons.

## Round 1

### F1. Scan and roster growth

The old scanner compared each item with its predecessors. It took 45–50 seconds on the reviewer’s 60,000 clean symbols. Roster selection repeatedly scanned the remaining extras. The new scanner tests the fixed set of patterns once per input and only retains hits. K stores offsets and pattern masks in Arena[RcIndex]. Heap ordering by kind, bytes and original offset puts duplicates together. The first occurrence survives. Sorting the retained prefix by offset restores source order, including separate occurrences as symbol and asset. Roster verification looks up the fixed thirteen names and sorts unknown names once before adjacent deduplication. See order.lsrk, rc_scan, rc_verify_beta_roster and test_rc_scan_order.

For H matching items or E extras, sorting needs O(H log H) or O(E log E) comparisons and the arena uses linear storage. A comparison can inspect the common byte prefix. Clean scans keep no index rows. Short output still causes an unpublished-buffer retry. A retry repeats the scan.

The full check compiles oracle/scale.rs in release mode alongside unchanged Rust. The table shows median milliseconds over seven alternating pairs after warmup on this macOS arm64 host. Each pair compares complete results. Adapter times include packing and converting the result. The earlier Linux measurements and these runs use different machines. See rung3.scaling in evidence.json for raw nanoseconds and the source hash.

| Workload | Items | Rust ms | K through adapter ms |
|---|---:|---:|---:|
| clean | 2,000 | 0.0381 | 0.0752 |
| clean | 20,000 | 0.3359 | 0.7813 |
| clean | 60,000 | 1.0143 | 2.6072 |
| leaks | 4,000 | 0.7693 | 1.2384 |
| extras | 2,000 | 0.0583 | 0.7864 |
| extras | 10,000 | 0.2558 | 7.7210 |

### F2. Pin alphabet and related faults

The original answer matched Rust. R4 widened the accepted range to 0x60. oracle/vectors.rs now uses the exact equal pin and actual from the audit, three repetitions of 0123456789abcdef followed by 0123456789abcde and byte 0x60. Rust reports “pkg: pinned_sha256 must be 64 lowercase hex characters”. Replaying the old c<96 change failed test_rc_0_47. The adjacent cases cover slash, zero, nine, colon, a, f and g. The release generator also samples 0x60. The check injects the same R4 fault on every run.

R6 now has a direct cross-kind witness with the string “AgentClip.fixture.” and a directed tag fault. R1, R2, R3, R5 and R7–R10 remain covered by digest, identity, roster policy, signer, prefix, wire and constant tests. The standalone roster constant is tested by K vectors. The Rust adapter exposes the public constant. Five million comparisons cover qualification, scanning, promotion, roster and pins, including collisions, refusal precedence and the byte-12 panic text. Rust materializes status entries and raises the slice panic indicated by K. It calls no serde codec here. Both implementation rows remain complete.

### F3. Compiler identity

oracle/run.py checks the git revision reported by Laser against the selected pin and records both the complete version and binary SHA-256. It checks again before publishing. Setting K_PIN to the previous revision made ./check.sh k exit 1 with “compiler pin mismatch”. Slice lengths remain u32 on both targets.
