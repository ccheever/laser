# Contract syntax member experiments

## Tool spelling

The diagnostic writer borrows the lexer byte-copy and validation helpers.
Eight Rust answers and one refusal test passed under all three engines.
The shared schema includes booleans and sum declarations, so explicit
native64 and wasm32 builds keep the fixed join. A named argument can
be punned in a call, which helps with the repeated output loans.

For the baseline use Tool::derive with a rotating set of UTF-8 names and
clauses, allocating a fresh result for each call. Alternate which engine
goes first. Record raw elapsed nanoseconds and allocated bytes per batch,
with checksums. These are exploratory timings on a shared host.

[Raw baseline](oracle/baseline.csv) records nine pairs after a warmup.
The rotating 100,000-call batch retained 2,100,000 bytes of cumulative
result capacity at the Rust boundary and 1,550,000 bytes through K. This
measures the live String capacity just before each drop, summed over calls.
It excludes transient allocations, process RSS and stack frames. The K
adapter lends an exact-sized vector and validates the returned UTF-8.
The shared host shows wide swings. No speed or shipping claim follows.

## Declaration and step construction

The joined release builds pass on native64 and wasm32. K checks field
counts, tag bounds and primitive widths before reserving a row. The
tree builder still supplies valid references. Splice targets fresh
storage, so a bad cut discards the staged prefix. The mark editor
checks breadth-first partitions before pushing child IDs in reverse.
This keeps slot ownership local to each stack entry. No dependency on
motion is needed inside these modules.

## Differential and integration

A scratch workspace keeps every corpus directory visible. Only syntax
and its dependency closure plus contract-validate participate in Cargo
resolution. The locked package headers must also exist in Exact3's lock.
The driver links the unmodified release crate before instrumentation.
The capture and adapter operate on a disposable source copy.

Capture collected 137,307 calls with 1,394 unique projections. The 968
distinct repository views carried no extracted part marks. A constructed
view adds repeated attributes, a non-string part and a nested slot fill.
The first full replay passed on all three engines. The integrated run
passed 167 syntax tests and one dependent test. The dependent exercises
parsing and expansion but has little coverage of the specialized methods.
Running the driver a second time over the adapter checks those methods.

## Snapshot 004 evidence

The production join has 23 sources including dependencies. Lean approved
955 of 1,513 sites and retained 558 runtime checks. The 36-source root
join with lex, tree, members, walk and cursor also built without Rust for
native64 and wasm32 (1,543 of 2,704 approved). The snapshot 004 group
replay used 1,926 harvested or constructed answers plus 91 layout
fixtures. All 555 tests passed in optimized native, forced ASan/UBSan,
Pilot and a separate Node WebAssembly instance. The 46 negative-suite
tests include 15 private checks and 31 seeded faults.

The adapter ran the 167 syntax tests and the one contract-validate
regression. Replaying the driver returned the same TSV bytes. For
captured rows and views the driver forwards the capture. Those comparisons
come from K replay and the runtime parser hooks. The driver independently
invokes the behavior on constructed inputs, including the nested view,
splicing and parameter queries. The integration uses one loan per row
at the Rust boundary. It does not exercise the lifetime of an entire
K document across multiple parser passes.

## What the faults exposed

The first targeted lookup experiment reported 42/44. Both substituted
the entire name store for the query on an empty list. Choosing the
duplicate-key vector distinguished those programs. In the first focused
sweep a name filter lost method_fix cases. Correcting it exposed a second
problem. A ten-byte output buffer would reject even valid method text,
masking the effect of dropping an encoding guard. The invalid-input test
now has ample space. Additional tests cover a zero-root cycle, gaps in
the attribute partition, empty names at the end of the text store, and an
empty insertion exactly filling the loan. Remaining limits of the sample
include mutation selection, large inputs near the u32 boundary, and the
coverage of field relationships in a heterogeneous AST.

## Timing and allocation

On this arm64 host the median elapsed time for the nine rotating batches
was 9,555,709 ns in Rust and 5,487,375 ns through K. Individual K samples
ranged from 4,061,209 ns to 23,699,708 ns. All checksums were 162,250,000.
These are the raw output-capacity and time observations in
[baseline.csv](oracle/baseline.csv). The caller lends the output bytes
to K. Rust's formatting grows its own string. No whole-parser memory,
timing or shipping conclusion follows.

## Authoring

The declaration order in the shared file suffices for the 91 record and
variant shapes. K uses checked constructors over raw cells. Text lookups
and spelling suggestions use the joined base text routines. The only
local string algorithm beyond the module-specific writers is the
single-edit method comparison over decoded scalars. Fixed-width bit
patterns travel through the row codec unchanged, even for NaNs. Number
text uses base_display, with a negative-zero special case for the Rust
integer cast. These modules need neither libm nor a local Exact3 crate.

The fixed join avoids duplicating shared records. Native imports cannot
yet express the nested CsRow, boolean fields and sums across both
explicit targets. Separate capacity checks and a staged prefix work for
the current editor. No language change is required by these results.

The standard [sweep](oracle/mutations.tsv) refused all 84 sampled edits,
12 per production file with seed 41. There were no survivors or timeouts.
They supplement the original 31 targeted mutations. They do not enumerate
every candidate fault. The group evidence covers these nine Rust files
only. Shipping Rust remains in place.

## Independent audit preparation

The original 555-test replay and integrated check passed again with
the environment pins. The first archive with the new layout driver
failed to compile with E0277 because ParamValue lacks Default. Supplying
ParamValue::Number(1.25) let the driver instantiate every variant. The
adapter sends each through cs_member_put and compares the decoded Rust
value. Step::kind now supplies the 47 names in the driver output, with
an assertion against Step::KINDS. Previously that loop only iterated
the constant. The TSV stayed byte-identical.

The [broader sweep](oracle/wide.tsv) seeded 263 faults, using the
default seed and limit per module while the tests were being extended.
It recorded 252 ordinary refusals and nine survivors. Two more mutants
hung in native tests and were interrupted. They are marked interrupted
even though kmutate counted both nonzero exits as refusals. A traversal
that pushed one extra child revisited a node. Inverting the invalid UTF-8
guard let a decoder loop without advancing. The targeted suite now rejects
both edits without waiting for a timeout. One case fills a two-slot stack
with two children and the other supplies valid nonempty text.

Replaying all nine survivors individually with the final tests rejected
five of them. The remaining four preserve the result for the reasons in
[mutation-survivors.tsv](mutation-survivors.tsv). The new failing cases
for the five edits are listed below.

| Location | Regression test | Observable difference |
|---|---|---|
| params.lsrk 7, changed disjunction and triple width | test_cs_mem_lookup_boundaries | A malformed trailing word must invalidate the store. One complete triple must match. |
| anatomy.lsrk 46 | test_cs_mem_marks_boundaries | A decreasing end can pass a final totals check. |
| test_steps.lsrk 43 | test_cs_mem_step_preflight | An out-of-range failure kind must be refused before writing the prefix. |
| payload.lsrk 78 | test_cs_mem_payload_constant_bounds | A large destination exposes acceptance of an unknown constant ID. |

To repeat the wider sample after a full check, set CS_AUDIT to the run
directory printed on its first line. From the group directory run the
following. A timeout can occur for a nonterminating edit. Inspect the
log and output table even when kmutate exits nonzero.

~~~sh
export CS_AUDIT
while read -r file; do
    name=$(basename "$file" .lsrk)
    kmutate "$PWD/$file" --root "$PWD" --jobs 2 --timeout 60 \
        --run "python3 -B oracle/audit.py $name" --out "$CS_AUDIT/$name-wide.tsv"
done < sources.txt
~~~

The standard sweep remains separate so every run also covers its 84
seed-41 mutations. The seven targeted additions protect the five detected
differences and the two loops. The suite now has 27 private tests and 38
targeted faults.

The [benchmark rerun](oracle/audit-bench.csv) verified the Cargo JSON
link path and matching checksums in nine more pairs. The medians were
5,313,708 ns for Rust and 7,119,667 ns for K per 100,000 results. That
reverses the order of the first run on the same shared host. Cumulative
output capacities remained 2,100,000 and 1,550,000 bytes respectively.

## Archive proof

The clean git archive of b80caf240 ran ./check.sh with fresh target and
cache directories on macOS arm64. The 567 replay cases passed on all
four engines. All 65 negative checks, 84 standard mutations, 167 syntax
tests and the dependent regression passed. The standalone build also
passed with RUST_TREE unset. A before-and-after comparison of 20,129
files under examples/exact3 found no changes to names, modification
times or SHA-256 hashes. The evidence snapshot was copied explicitly
from the completed run. Linux x86-64 has not been exercised here.

## After the independent review at 513a16a27

The review exposed two different errors in the checks. The oversize
probe expected a panic that the release reference never gave, while
byte-for-byte driver equality accepted Rust implementations that skipped
K. [The response](AUDIT-RESPONSE-1.md) lists the corrective tests and the
scope of the shared u32 slice limit.

The first failing reproduction produced a TryFromIntError at the Rust
boundary for argument number 2^32. After widening the ordinal and
matching release addition at u64::MAX, K and the release driver agreed
on all 15 new cases. The independent generated comparison also samples
arbitrary 64-bit values. It uses a common input per iteration, comparing
each text operation before moving to the next, so a first difference
has a reproducible input and seed.

The successful-call observation lives in the scratch bindings. The
unmodified and adapted drivers have the same observation interface.
Restoring the three Rust bodies from the audit made the route check
fail with exactly those three missing names. Removing each of the 160
required observations individually also failed while the driver answer
files remained byte-identical. These checks distinguish complete
bypasses. They do not establish that every individual call took the
same path, or that an adapter cannot call K and discard its answer.
Inspection of the adapter and the direct differential are separate
evidence for those questions.

The joined base files match snapshot 006. Substituting text.lsrk from
snapshot 003 in scratch failed the base check. Both production joins
in the lead's Rust-free build used 105 sources, with 7,005 of 11,054
Lean sites approved. The members join used 23 sources, with 972 of
1,543 approved and 571 remaining checks. Its 585 tests passed on all
four engines, and the 72 negative checks include 42 targeted faults.

[The new paired run](oracle/review-bench.csv) recorded nine more
matching checksums. Median batch times on this shared host were
13,801,250 ns for Rust and 4,863,584 ns for K. The cumulative output
capacities remained 2,100,000 and 1,550,000 bytes respectively.

## Second audit and compiler 3214567e

A successful call and an identical answer can coexist with a Rust
fallback. The reviewer demonstrated this for argument, attr and text.
[The second response](AUDIT-RESPONSE-2.md) describes the result probes,
three actual fallback reproductions and the separate 160 controls.
The new probes execute only in the test driver. They alter the result
after the generated status check, leaving K and the ordinary reference
comparison intact. The string case reserves at least one byte of output
space in the test adapter.

The generated comparison agreed on one million cases per text entry
and rejected 128 malformed single bytes. The 23-source join approved
973 of 1,543 sites under compiler 3214567e, up one from 91ed8193.
The remaining 570 sites keep their runtime checks. Each laser test
invocation names one file. All 587 replay cases passed on all four
engines. The 74 negative cases include 42 targeted mutations.
The earlier [seed 73 sample](oracle/review.tsv) remains historical
evidence under 91ed8193.

The [Tool::derive samples](oracle/round2-bench.csv) cover nine pairs
of 100,000 results after warmup on a shared macOS arm64 host. The median
was 4,919,417 ns in Rust and 4,368,875 ns through the K library. Both
produced a checksum of 162,250,000 on every batch. Cumulative output
capacity was 2,100,000 bytes for Rust and 1,550,000 bytes for K.
These measurements cover the caller's result buffers. They give no
estimate of peak resident memory.

## Third independent review at 03cc742837

The reviewer reproduced the previous evidence counts and answer hashes
on Linux x86-64. That resolves the earlier uncertainty about that run
on Linux. The new round of changes was exercised here on macOS arm64.
[The response](AUDIT-RESPONSE.md) describes the additional tests.

All four previously thin mutations failed their old test and an
independent new test when applied separately to the joined K.
The final replay has 596 cases and the negative suite has 92 cases.
The group join approved 976 of 1,548 sites with 572 checks remaining.
The lead's Rust-free build joined 152 sources. Lean approved 11,921
of 17,122 sites in the standalone join and 11,727 of 16,674 in the
graph before its five imports. Both native64 and wasm32 built.

The checked profile raises the Rust overflow panic for a free function
at the largest argument index. The release profile wraps. A later
bad splice cut leaves the earlier host lists edited, so the adapter
now publishes the K prefix up to the bad cut before raising the panic.
The stream test compares every page of 2^32+37 bytes with the release
Rust string writer. It bounds the input and result storage independently
of that logical length.

[The paired benchmark](oracle/round3-bench.csv) linked against the
clean run's release artifacts. The median for 100,000 Tool::derive
results was 7,951,916 ns in Rust and 4,504,125 ns through K. All nine
pairs had equal checksums. Cumulative result capacities were 2,100,000
and 1,550,000 bytes respectively, excluding internal scratch.
