# Session verification experiment

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Interop, Verification
**Author:** Codex
**Date:** 2026-12-15

Local companion to LLP 0042. The lane permits no reviewers or remote commands.
Astra 6.3, Fable and Neon have open seats.

## Canonical projection

The primary section workload is appending a present 33-byte provider key and
hashing a 4096-byte core, 4096 projections per batch. Include input allocation,
adapter and output disposal on both sides. Compare optimized shipping Rust
with release K, alternating order after warmup for 21 pairs. A second Rust run
estimates noise. Report the median paired percentage change and a distribution
free interval from order statistics 6 and 16. Keep Rust on any unresolved
result and until a full walk also clears the performance gate.

[observed] The initial median time difference was +53.9% on this shared
machine (interval +34.0 to +69.8%). The repeated Rust control moved −2.0%.
This is section evidence only. Both sides start with a 4096-byte vector and
grow to a capacity of 8192 for 4138 useful bytes. K initializes the entire
suffix loan and uses stack storage in the shared digest. Rust may select
hardware SHA instructions. Neither CPU dispatch nor an isolated adapter cost
has been established. Measure them before attributing the difference.

[observed] A mutation writing seven length bytes survived zero-filled loans.
Initializing the loan with a nonzero sentinel before copying the core made
the missing high byte visible. All 44 projection mutations were then refused
(oracle/canonical.tsv). K needs an explicit width conversion for the
little-endian shifts. No syntax change is warranted for that conversion.

## Comparing the index and scanner

Use the same pairing rule for a projection followed immediately by index
lookup (128 states, 64 unique, 128 fresh indexes per batch), and a scan of
128 repeated cfg-test and public static pairs, 256 scans per batch. Measure
live output capacity and inline state sizes separately. The projection and
index comparison includes the K adapter on every call. It still excludes
building and driving an engine, so it cannot establish parity for the walk.

[observed] The matched run in [bench.json](bench.json) gave the following
paired differences. Positive values mean K took longer. Each control
compares two Rust times from the same triplet.

| Work | Median | Interval | Control |
|---|---:|---:|---:|
| Projection | +50.0% | +37.8 to +70.9% | −0.1% |
| Projection and index | +30.3% | +4.8 to +50.1% | +0.7% |
| Source scan | +186.9% | +159.5 to +240.2% | +6.1% |

[observed] Both projections kept 8192 bytes of capacity. The index itself
occupied 40 bytes inline in Rust, 144 in the adapter. The adapter also
reserved 9728 bytes of row storage and 32768 bytes of retained payload.
The shipping BTreeMap's internal node allocations were not measured.
The scanner retries with a larger loan when it finds more than eight
declarations. That gives the scanner two passes on this input in addition
to UTF-8 validation and per-line Unicode trimming. The Rust input is
already a string. Try a single-pass cursor and a validated ASCII fast path
in the optimization pass. No language change is needed to test these.

[observed] K stores stable indices, rehashes in reverse insertion order and
requests a loan of each candidate for full digest and byte equality. A
mutation could replace a bucket head while inserting a second row and
still pass a test that rebuilt the table immediately afterward. The revised
test checks links before rehash and replays lookups against the original
Rust index. A separate trial could keep a packed arena for small states
and fall back to loans when the aggregate exceeds the portable slice range.
That is a representation choice, with no compiler change proposed.

## Hostless checks

Use the two scene fixtures from the D5b test. The primary workloads are
1024 complete pointer reports over the clean snapshot and 1024 over the
occluded snapshot. Include the snapshot queries, hit tests, result vectors
and drops. Use the same paired timing rule and versions as the projection.
The snapshots are constructed before timing. Record inline report sizes,
vector capacity and job bytes. Production adoption also needs the walk.

[observed] The clean run took 31.6% longer in K (29.2 to 33.3%,
control −0.1%). The occluded run took 19.7% longer (7.3 to 24.2%,
control −0.2%). Inline reports were 48 bytes on each side. Both allocated
zero output slots on clean and four control slots and five hit slots on
occluded. The K job uses another 72 bytes. The compiled dependency code
is shared by the two arms and is in the Cargo development profile. This
comparison isolates changes to the optimized verifier on those inputs.
It cannot predict optimized whole-engine costs.

[proposal] Batch immutable snapshot metadata for a paint pass while
preserving the order and short circuit of offset calls. Compare the extra
memory traffic against the current per-request ABI. The paint-order loan
and integer parent indices already express this in K. A language extension
would need stronger evidence. The ad hoc local helpers are vfy_same for
exact byte equality, vfy_copy for bounded diagnostic output and the static
source scanner. No dependency source was regenerated from Rust.
