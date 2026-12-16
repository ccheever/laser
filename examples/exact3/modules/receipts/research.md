# Receipt qualification and release scans

The dispatch probe skips one operation code per run. This includes the stand-alone receipt qualification method. The constant roster has a separate differential check. The generated comparison uses identical pins, qualification bits, symbols and paths on each side. The adapter never invokes a serde encoder or decoder. Its public Rust type declarations retain the following derives for callers.

- QualificationKey, SliceReceipt, HourlyModuleEvidence, RequiredSliceCell, SliceQualificationStatus and PromotionVerdict
- WebPolicy, BetaRosterVerdict and ExternalPackagePin

The mutation runs exposed missing buffer and record guards and a missing negative case for a receipt with the wrong package but matching digests. The additional private tests cover these failures. See mutation-survivors.tsv for equivalent changes and oracle/kmutate.tsv for timeouts.

The schema lookup projects four key columns into the shared ms_host_support_table_lookup format. The projection reuses unpublished destination space. The compiler accepted the Lean cutpoint after the dynamic bound was bound to a local before the loop.

## Verification

The runner verifies base snapshot 007, records the current compiler hash and Rust version and reruns all three native and Pilot arms plus Wasm. Compiler 3214567e and Rust 1.100.1 were used for this pass. The full measurements and vector counts live in evidence.json and oracle/baseline.json. The benchmark measures only the workload named there. The reported memory is peak process RSS.

## Boundary checks

A supported cell with no matching receipt formats two digest prefixes in sequence. K checks for a split UTF-8 scalar at byte 12 of the schema digest first, then the implementation digest. Status -3 carries the offending bytes. Only the adapter requests the failing Rust slice, preserving the panic text. Tests include both invalid cuts at once, neighboring legal cuts, a declared refusal and insufficient projection space.

## Update 6

K allocates an arena of offset and mask records for matching artifacts and another for roster extras. The scanner discards clean entries immediately. It keeps the first occurrence per tag and byte string, then restores source order. The roster uses a fixed key lookup and one sorted unique pass over extras. The paired release timing table and limits are in AUDIT-RESPONSE.md. The full check includes these measurements separately from the baseline.

## Second audit

The large scan now emits input references and shared descriptions. This removes a repeated copy across the ABI and a u32 overflow on output growth. oracle/large.rs checks the complete result against Rust. See AUDIT-RESPONSE.md for the measured size, runtimes and remaining input and output limits.

## Third audit

The reviewer confirmed both implementation rows and reported no public discrepancy. N1 concerned the recorder. I added the repeated cell before changing it and saw test_rc_2_60 fail on all three arms. The recorder now asks stock Rust for each occurrence separately and takes admission and failure order from the whole call. It asserts that folding the stream with last-write-wins reproduces the final map. Vectors exercise both overwrite orders and four consecutive occurrences.

A single call now crosses the ABI in parts when the input estimate exceeds 64 MiB. K compares equally sized windows, drives binary search over borrowed strings, matches support and receipt columns, and assigns roster slots. Rust retains the strings, follows the cursor and materializes the public fields. Each promotion page contains a single cell, the first matching support row and at most one matching receipt. The signer check runs once on a header page. K decides each cell and emits the reason and failure templates. The adapter expands loan IDs once and folds the pages in request order. Full digests are compared before their prefixes are projected. The bar only needs to distinguish a 64-byte digest from longer input.

The scan uses 1 MiB windows overlapping by 19 bytes. K unions the masks and replays matched needles through the same declaration-order selection. Duplicate items are indexed separately for symbols and assets. The roster skips thirteen probes for names outside @exact/ and reserves output space for the input and fixed failures. The initial optimization trapped on short names in test_rc_5_60. Checking length before eq_at fixed it. test_rc_empty_roster_destination now catches deletion of the zero-capacity guard.

The full differential compared a 4,294,967,296-byte clean asset, a 4,298,154,061-byte logical roster, a 4,294,967,396-byte pin error and 4,350 leaks totaling 4,561,666,650 bytes. The scan took 1,472 ms in Rust and 2,733 ms through the adapter. A second scratch build lowered the transfer threshold to 128 bytes and compared 20,000 cases per operation. These 100,000 additional checks are separate from the main generated count. Public calls still need enough address space for the Rust results. Direct rc_run calls, including inline test operation 3, retain the single-buffer contract.

For N2 I refreshed schema/validate and compared the vendored files to their upstream sources. These unused copies are outside oracle/order. The base refresh reported snapshot 007.

The inventory checks 19 adapter call sites. In scratch, deleting each call separately failed the inventory. Keeping the call and substituting a default answer failed the input hash check before compilation. The live bypass trial separately forces an early default return at each K binding or dispatch code. Each directed K fault failed a named Wasm test. The full control still runs all three laser test arms, both Lean targets and Wasm.
