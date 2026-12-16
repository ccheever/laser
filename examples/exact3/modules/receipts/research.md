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

## Update 7

No receipt implementation changed. The full size comparison again covered all 4,561,666,650 output bytes. The narrower input and inline output limits from round two still apply.

The runner compares the 6 expected adapter call sites with oracle/calls.txt before building. Deleting each site separately in a scratch copy triggered the inventory check. The live bypass trial also forces a default return at each selected ABI entry or dispatch code. Directed mutations require a failed test in a complete compiler report. An entry error cannot count as a refusal.
