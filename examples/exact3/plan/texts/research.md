# Plan texts research under LLP 0042

**Type:** Research  
**Status:** Draft  
**Systems:** Exact3, Language, Interop  
**Author:** Codex  
**Date:** 2026-12-15

## Hour cycle

[observed] Eight differential inputs and one killed mutation exercised the
extension scanner. The first run approved 13 of 25 sites. Rust and K
both borrow input and return scalars or static words with zero heap
bytes per lookup. See bench.csv for 15 alternating pairs of 250,000
lookups and a second Rust timing. The first run's medians were about
1.53 ms Rust and 1.19 ms K. Rust split and normalized the result to a
code. K returned that code directly. The difference includes the ABI
and this representation choice. No claim of integrated parity.

[inferred] Keep explicit bounds and byte scanning. No language change
is needed for this slice. The lane brief excludes other reviewers.
The Astra, Fable and Neon seats remain open.

## Strings

[observed] The 290-vector run found a dynamic needle lowering defect
even where the native, sanitized and Pilot answers agreed. See BLOCKERS.md.
An explicit bounded comparison fixed the disagreement. Nine mutations
failed tests. A borrowed PlanText stores two u32s and a flag. A fill
keeps one descriptor per resolved piece before allocating output.
Rust holds two machine words per piece. Callback replay repeats scans and
the Rust adapter copies input. Hour lookup timings cannot establish
interpolation or whole-plan performance. Retain shipping Rust.

[inferred] Prefer the library comparison while eq_at is investigated.
Binding a scalar loop limit and splitting expression parsing made the
proof obligations tractable without changing the message grammar.

## Message compilation and auditing

[observed] The next run matched 699 vectors in total with 20 rejected
mutations. Tests compare the ordered compiled representation independently
of evaluation, including literal versus numeric equality and invalid keys.
An audit keeps base sets by offset and length and reuses the entry search.
It emits the fields of PlanCatalogIssue directly into a private writer.
The compiler stores borrowed pattern spans instead of cloned strings
and exports complete variants at the boundary. Repeated key lookup is
linear in prior arms and sorting distinct names can take quadratic work.
The adapter also moves bytes for each host call. These costs remain open.

[inferred] Keep the base integer parser and a single scanner. The plain
integer record import cannot pass PlanCompiledMessage or its arena. No
new language proposal beyond the existing record-import work is needed.

## Product records

[observed] The first combined run matched 833 vectors including 134
surface cases. An additional examination of the linked executable found
the marker at byte 301355. The initial K literal omitted the first zero
but acquired one from its surroundings. Split the suffix in two and
test the scanner against its own binary. Keep the public marker for
callers deliberately declaring records. The declaration list stores
offsets rather than copying every field during parsing. Duplicate
comparison is byte-exact and a matching duplicate pops its scratch fields.
The sorted index can move many records on insertion. There is no measured
speed advantage over Rust's BTreeMap for this path.

[inferred] Avoid language changes for the record writer. A const FFI
contract would need more than a different K loop. Keep the generic
const functions in the Rust integration experiment and count the
runtime K measurements separately.

## Supplemental cost protocol

[inferred] Before rerunning, add two probes to the paired timing command.
Time 20,000 full calls on each fixed input, alternate order, remeasure Rust
as a noise control and compare the bytes on each call. Pseudo-localize
"Save {count} items" and emit the two-argument dice record. Give Rust
its normal typed inputs and give K the same inputs through the adapter
encoding, including the host allocation for the input. The fixed array
constructor is callable at runtime in Rust. The comparison includes
boundary cost and alone cannot justify replacing a subsystem.

## Measured costs

[observed] The repeated optimized run on Apple Arm64 used 15 pairs per
probe. Change is K time divided by the corresponding Rust time minus
one. The interval is the middle half of the pairs. The control is the
median change for a second Rust run. See [lookup](bench.csv) and
[conversion and recording](cost.csv), with operation numbers from README.

| Probe | Rust median ms | K median ms | Change | Middle half | Control |
|---|---:|---:|---:|---:|---:|
| Hour cycle | 1.525 | 1.189 | −22.2% | −33.2 to −22.0% | −0.03% |
| Pseudo-localization (13) | 1.661 | 2.448 | +49.7% | +47.2 to +69.1% | −1.75% |
| Dice record (19) | 0.267 | 4.035 | +1433.9% | +1386.0 to +1602.5% | −0.03% |

[observed] Rust reported a 32-byte string capacity and a 58-byte array.
K uses a 1,024-byte inline buffer per arena before spilling (generated
laser_rt.h, laser_arena_init). The two measured K results fit inline.
The driver also allocates a 64-byte result for pseudo-localization and
uses a 58-byte record array. The encoded input payloads take 22 and 38
bytes respectively, excluding Vec overhead and spare capacity. Each
call constructs these inputs. This is a storage baseline, not a process
high-water mark. The machine is shared and the samples include noise.

[inferred] The record path adds dynamic encoding, UTF-8 admission,
arena initialization and two copies to a fixed-size Rust operation.
The large loss warrants measuring a typed K caller separately. The
lookup experiment does not establish parity for integrated messages or
plans. Retain Rust on all paths and leave optimization for the integrated
pass. No general language change is proposed. Dynamic eq_at is a
compiler correctness issue. The explicit comparison is sufficient here.

## Cost of the group split

[observed] The group followed the lead's source order and hash. The
initial checkout lacked pool, debug and schema accessors. A packed input
projection allowed locale and binding work to proceed without an alternate
decoder. The adapter must still marshal table slices, slot flags, ordering
and references. No Exact3 dependency beyond these views was needed.
We renamed the private string reader to avoid the schema group's
plan_texts_read name and reconciled method names against the lead's map.
A merge added debug and pool to the join and required a portable runner.
The lead runner referenced its own host path. This group's runner accepts
the external tree and tool environment.

[observed] dc92ac9b imports only public flat integer records. The frozen
types file has private records, booleans, nested records and functions.
Record arguments and arena edits in the lead reader and writer still
require a single compilation unit. No shared declaration used here
qualified for an import. Source concatenation increases the amount
compiled for every mutation. The numbered base snapshot handles byte
comparison, scalar decoding, search, integer parsing and decimal digits.
Unicode White_Space, control tests, sorted names and the ordered surface
index are local. No other Exact3 crate or external Rust library implements
these operations on the K side.

## Final evidence and limitations

[observed] [Evidence](evidence.json) records 840 vectors, 50 tests
on three arms, 38 rejected mutations and 840 native ABI comparisons.
The last run also scanned the linked executable and found no records.
The joined build, including the lead and base, had 742 approved sites
and 399 residual checks. Approval does not prove the output strings.
Wasm matched all eight extension lookups. The freestanding backend
rejected the minimal arena probe in BLOCKERS.md.

[observed] In a fresh scratch copy the adapter preserved all test
sources. The first integration attempt failed with E0463, "can't find
crate for exact_plan". The generated bindings also needed a dependency
search path in the test binaries. With that path the combined adapter
passed 164 exact-plan tests with three upstream ignores and all 25
exact-core-eval tests. Cargo's ignored tests are two unrelated link
checks and a collection decoder allocation check. The host still holds
the plan and the public Rust representations. PluralCategory::as_str
forwards at runtime and cannot be used in Rust const evaluation through
this adapter. The two generic surface constructors and the borrowed
getter remain in Rust in that suite. The tested K writer and getter
run in the differential harness. No experiment changes shipping Rust.
