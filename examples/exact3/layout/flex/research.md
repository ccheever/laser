# Flex arithmetic and ownership

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Verification, Interop
**Author:** Codex
**Date:** 2026-12-15

[observed] This lane extends the flex study in
[LLP 0040](../../../../llp/0040-exact3-port.research.md#flex-distribution)
under the crate-only fence. The branch is experimental. Independent seats for
Astra 6.3, Fable and Neon remain open under the lane's no-reviewer rule.

## Comparisons fixed before measurement

[inferred] Primary kernels are logical share prefixes including reversed
negative space, mixed packing offsets and one-credit resolution over a
line with progressive clamps. Use the same input sequence and compare
outputs, call counts and allocations on optimized builds. Include stock
Rust twice as a noise control. Rotate order after warming up, keep raw
paired times and a 95% interval for the median paired relative change.
Require a reduction beyond both 3% and the control spread and no regression
in memory or correctness on every primary workload before recommending
adoption. Exercise the integrated full factory on the measured edge table
separately. Unmeasured scenarios or noisy intervals leave parity open.

## Dependencies

[observed] Vendor copies are unchanged. The API snapshot supplies declarations
and core primitives. The unit snapshot supplies raw layout arithmetic. Raw
integer calls do not require a second unit type. Block positioning, API
jobs, lengths, tree, lists, graph, views, observation and transactions are
absent from these snapshots. No local solver stand-in has been linked.

## Prefix slice

[observed] Five native tests supplied 175 distinct prefixes including
internal spaced offsets. With limits and seed 139, 981 prefixes matched on
three arms. Reversing reflection failed the first replay block. The positive
bucket precondition stays checked at both calls (5 of 7 sites approved).
K stores the residue and quotient in local scalars. Neither comparator nor
K allocates per call. Input storage is 47,088 bytes shared by all arms.
See [pairs](oracle/prefix.csv), 256 scans per arm after four warmups.

[observed] K took a median 702,437 ns per scan batch. Paired change against
Rust i128 division was −23.71% [−24.02, −22.40]. Against Rust using the same
quotient split it was +64.92% [+63.42, +65.14]. Duplicate Rust was −0.02%
[−0.55, +0.38]. Ranks 6 and 15 of 20 give a distribution-free 95.86%
median interval under independent continuous observations. Shared-host
scheduling can violate that assumption. Inlining and FFI costs differ.
Keep Rust. No new integer type is justified by this slice.
