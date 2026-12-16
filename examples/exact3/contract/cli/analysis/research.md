# CLI analysis research

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Verification
**Author:** Codex
**Date:** 2026-12-15

## Measurement plan

The section workload is termination aggregation on 4,096 prepared sites
and maxima with known and unknown work. Run the same input columns and
check all eight cells. Compare native release K against optimized Rust
with the same boundary and a second Rust run as a noise control. Alternate
order and retain raw times. Report the median paired ratio with a bootstrap
interval. Require the upper endpoint below one and integrated evidence
against shipping Rust before recommending adoption. Exclude compilation
and allocation of the inputs. Report backing bytes separately from live
process memory. The adapter must also pay for extracting columns from
the real plan. This baseline alone cannot qualify the port.

## Termination summary

[observed] The original reducer in termination.rs counts unknown work,
skips finite step counts over 65,536 for the maximum and treats row
multiplicity independently. The extra edge oracle extracts that exact
function and the limit into a field-compatible fixture. Real bounds
come from Check on the test programs. No allocator is needed in the K
reducer. It validates column lengths and flags before publishing any
cells. Using one shared imported CliTermination declaration avoids
duplicating the schema. Three runtime checks remain in the first build.

[observed] [21 pairs](oracle/bench.csv), seed 143, 500 calls per sample,
gave median K/Rust 2.147, percentile bootstrap 95% interval 1.911 to 2.364
(10,000 resamples of paired ratios with Python random seed 143). Control
Rust/Rust median 0.956, interval 0.881 to 1.051. Input storage is 86,016
bytes plus 64 output bytes for either reducer. A separate time -l run
of the combined binary peaked at 2,654,208 bytes RSS. The Rust control
uses a column implementation. Shipping Rust traverses SiteBound directly
and the full compile has not been timed. Keep Rust. Profile the combined
path before tuning, including the cost of packing, copying and checks.

[inferred] The column translation is a larger concern than syntax.
A producer lending native rows directly could remove it. Keep the
language unchanged pending a measured producer join. No language
proposal. Independent review seats Astra 6.3, Fable and Neon are open
under the brief's local-only, no-reviewer rule.

## Collection publication

[observed] Rust's paired Notes fixture supplies an ordinary plan and a
collection plan, and the required entry on the ordinary plan supplies
the refusal text. Both result kinds and the exact text are checked.
A surviving change applied the session's port flag to every entry. The
public request tests now supply an opposing flag. The rerun refused all
40 samples. The small store uses 13 u64 scratch words plus five u32
request words. It holds plan, map, directory and envelope references,
never copies of their contents. The shared schema names the payload and
the variant. Rust still supplies lowered objects and the app root.
[inferred] Repeated conversions at the handle boundary could dominate
this small operation. The termination baseline says nothing about that
cost. No syntax change proposed.

## Advice and lowering

[observed] The graph directory still contains only a ledger at the
integration merge. The providers in assertions and locations remain
partial. The profiles group has local manifest and terminal checks, with
their own projected input shapes. This lane uses the group's documented
completion boundary. The actual checkers, source graph, AST, retained
expansion, symbol hints, source maps and envelope codecs are external
Rust producers in the scratch comparison. No shared type is forked.
The shared compile_call and diagnostics operations are staged unchanged.
The local lowering policy accepts the exact-plan paging digest as a
parameter. No generated schema transcription is required to build K.

[observed] The advice machine separates preflight, load, syntax and
independent advice. It omits surface and clock calls for a collection
even during syntax recovery. The rank permutation borrows the lead's
stable sort, keeps a private arena and publishes IDs only after success.
All five original build-advice inputs happened to return empty lowering
warnings. Clock advice fired once. The synthetic tie case therefore
matters. The first sweep found a condition around standalone advice
completion that had no effect on reachable histories. Removed it.
The later surviving mapped flag is irrelevant to the sort.

[observed] The lowered pass supplies capture and path policies, manifest
and route decisions, view gather, evaluation order and lowering selection.
The Rust bridge still materializes the BTreeMaps, handles diagnostic
translation, finalization and retention, and calls the providers.
The joined build tests enumerate 32 flag combinations for each phase.
The digest vector checks format selection. It does not compare the
contents of a newly encoded envelope. No independent performance claim
for these operations. No proposed language change.

## Warning placement and integration

[observed] The second termination module chooses main and auxiliary
capture modes, compares encoded plans, classifies fallback warnings and
gathers the replacement suffix. The adapter keeps the existing assertion
that retry captures no arm program, and the original equality assertion
on the two plans. A failed retry cannot alter the original vector.
The K gather borrows both tag columns and publishes an index count. The
Rust adapter moves the selected records by index after that succeeds.
The old and new stores and a combined order vector coexist on success.

[inferred] Parallel vectors make the two-store lifetime explicit at the
cost of packing, temporary allocation and more bounds checks. A direct
joined producer could lend these columns without rebuilding them. Try
that before introducing a new type or syntax. The integration runner
logs each returned K call, including during timed tests. It cannot
measure production latency. The original suite also contains a hard
instruction budget, which remains in force. Independent seats remain
open under the same lane restriction.

[observed] The first placement audit left two mutations at the combined
u32 extent. Neither was equivalent. Moving the actual check to
cli_termination_extent lets the same K arithmetic run on lengths
0, 2^31, and 2^32 minus one without allocating those arrays. There is
one additional residual check. The public gather still uses that guard.
The new ordering harness projects the original Rust loops into small
providers with numeric tags. Its seed 191 yields twelve cases each for
the placed and linked view order, retry gather and stable warning sort.

[observed] A second sweep still allowed disabling the caller's guard.
The [native test](oracle/extent.c) passes a read-only anonymous memory
mapping through the generated C binding. With one retained old ID and
an empty output it distinguishes the exact limit (-1, short storage)
from one beyond (-3, overflow). Only the first old ID needs reading.
Both paths preserve the output sentinel. This test needs a 64-bit host
and reserves 4 GiB of virtual address space. All 40 placement changes
were refused after this addition. The other roots refused 157 of 160.
The [three equal outcomes](mutation-survivors.tsv) have no observable
difference on admitted inputs.

## Integrated summary measurement plan

Use the 22 original bounded and unbounded termination inputs. Construct
their real Plan and Check values once. Compare the unmodified private
summarize body with the scratch adapter's complete column conversion,
native K call and report reconstruction. Exclude trace instrumentation,
parsing, plan production and warning placement. Both paths borrow the
same plans, call the same provider libraries and must match on every
scalar and every coverage row. Measure 21 alternating pairs of 1,000
passes each and a second Rust timing. Apply the same paired ratio and
bootstrap rule as above. Report the maximum additional capacity held
by the four vectors and combined peak RSS. The two reducers are optimized
but the shared workspace providers are Cargo test builds. A deployment
comparison would also require optimized producers and an integrated CLI.

[observed] The [joined pairs](oracle/joined.csv) give median K/Rust
4.243, 95% bootstrap interval 3.806 to 4.283. The Rust repeat is 0.998
with interval 0.990 to 1.002. The [calculation](oracle/ratios.py) keeps
every pair, including scheduling outliers. For these small plans the
four conversion vectors together reached 84 bytes of capacity at the
largest live observation. This excludes allocator metadata, transient
growth, vector headers and the 64-byte cell array. Both paths return
the same 296-byte Termination on this host. A second run of the combined
binary under time -l reached 23,199,744 bytes RSS including fixtures,
plans and checks. The original summary needs no conversion buffers.

[inferred] The two workloads differ in site distribution and working
set. Subtracting the ratios would misstate packing cost. Measure each
allocation, the crossing and the reducer separately after the producer
join. In particular, let the owner of the bounds expose compatible
loans and keep the full input validation. These results give no basis
for adopting this experimental section.

## Initial integration and evidence limits

[observed] The adapter requests both standalone advice paths from K.
It retains the original lookup and projection providers. For collection
envelopes it asks K to choose preservation or either encoding after the
non-account plan is finalized. The adapter retains the account guard.
The private enum that carries the independent replies is test plumbing.
No language change proposed. The two seeded omissions in the public
app checker have native vector tests but were never requested by the
assigned Rust suites. They carry no integration claim.

[observed] Evidence is staged. The original Cargo suite ran once on a
fresh copy. The adapter suite ran again after changes, with the same
pinned inputs. The final combined evidence uses the last differential
run, the original stock run, the last adapted run and individual fault
probes. The input hashes of unchanged mutation samples come from the
lead's runner. The reports retain both Cargo failures and the tests
which never returned. No deployment claim depends on an isolated
rerun of a test after a process abort.

[observed] The unmodified suite as run in this lane exposed 20 binding
entries. Each of the 20 corrupted returns failed its chosen Rust case.
A second build inserted a return before each raw binding. All 20 cases
passed with their ordinary results, then failed on bypass. The observer
recorded only the skip marker for the selected operation in each faulted
run. The first attempt to select the unit binary stopped at
`KeyError: 'unit'` because Cargo lists the library target as rlib. Matching
the lib.rs source path fixed the test harness. The rerun exercised all
20 entries. The [report](REPORT.md) records the 116 matched failures,
two ignored cases, process abort and assigned tests. That version of the whole check
reported failure even when the failure sets agreed.

## Compiler 3214567e follow-up

[observed] The pre-change rerun used the same compiler as the earlier
measurements. The original and adapted Cargo suites each had 2,275
passes, 116 failures, 2 ignored and one abort after recovery. Both
passed 19 dependent tests. The old gate failed both groups solely for
their nonzero exits. Preserve the suite outcomes and gate on additional
failures by name, including attributed aborts. The recorded mutation
tables from the five original roots are unchanged.

[observed] The largest open row is lowered.rs. The K hole index uses
the lead's CliSpan and contract-types' CtHoleInfo. Binary search and
insertion into a K arena implement the source, line, column, end-column
map including last-write replacement across expression occurrences.
A K lookup consumes the ordered row IDs. Rust still lends HoleInfo
objects, source texts and the caller-visible reply. Five native tests
and 1,024 generated comparisons passed. Shifting rows can cost quadratic
time on reverse input. Do not infer a gain from the earlier reducer
timing. The shared record and arena support sufficed without a language
change.

[observed] Termination now owns the entry order and the relative order
of placement and inspector refusals. A CliEntryTermination arena holds
indices into the pinned payload dictionaries, and an index arena holds
unplaced warnings. The adapter converts the selected leases when K
finishes. The UTF-8 writer uses base's checked cursor for the main
source and four public messages. Seven tests passed. A reduced pass
matched 1,024 messages and 1,024 tables. The same inspector still
owns the original Plans, Checks and map callbacks. A read-only snapshot
of these inputs would eliminate the temporary flag vector.

[observed] Advice now calls the lower group's own K implementation of
warning rank. The emitted byte ranges are validated before the old
stable order consumes them. The selected sources under vendor/contract
are unchanged. The runner compares the base files byte for byte with
the newest local snapshot. It selected 007. The check matched 32
rank fixtures and 1,024 generated ID and message pairs. The bridge
still copies UTF-8 into a batch. Batches split on row boundaries at
the binding limit. This is not a measured optimization.

[observed] Collection's K reply now distinguishes the mapped-plan
invariant, required-collection refusal, directory request and error
prefix. The bridge truncates only at that returned length. Ten native
cases and 1,024 generated prefix comparisons passed. The stack reply
uses four u32 words, with four of four sites approved. The provider
still materializes the admitted plan, errors and canonical directory.

## Follow-up evidence and timing

[observed] The earlier staged comparison above describes the original
five roots. The follow-up uses one full run from the pinned stock tree.
Before editing, the old runner reported `failures ['stock', 'adapted']`.
The comparison now checks additional failures and aborts by test name.
Each nonzero Cargo exit must still have a named explanation. Recovering
the suffix leaves the original abort in the results. A successful
comparison cannot establish a passing integration suite.

[observed] Each of the original five mutation samples retains the
compiler and input hashes. For the four new roots, the fast command
builds just that root's tests for Wasm and compares the Rust vectors.
Only survivors need the native and Pilot command. All final samples
cover 40 faults per file with at most two workers. The original rank
case had both an odd endpoint count and excess text. Two altered
guards survived until the test isolated the first condition. A changed
lookup bound timed out after 360 seconds across both stages. Starting
with the empty loan catches the bad index immediately. The final three
survivors in the hole index each admit equality inside a branch that
already requires unequal operands.

[observed] The new native workloads use seed 153. The private hole
loop, message strings, warning ID predicate and first-error selection
come from the pinned source with projected inputs. Rank calls the
original lower crate. Entry order, paging and plan matching use
explicit models. The native driver combines every one-byte value at
the str boundary with longer UTF-8, repeated symbols, empty fields,
embedded controls and line breaks. Rust cannot pass an invalid str.
For those cases the comparison uses std::str::from_utf8 at the boundary.
No floating-point input occurs in these operations. Oversized fields
and unbounded input sizes remain open as described in BLOCKERS.md.

[observed] The adapter entry list comes from the installed calls.
Two omission modes get additional cases in the probe binary alone.
A changed return and a skipped call each have to break the selected
passing Rust assertion. For the stock-body control the original body
takes over while the K result is poisoned. The assertion then passes
without a return from the selected K binding. That is exactly the
loss of sensitivity which would fail the ordinary control. Retaining
the markers distinguishes this result from an unrelated test failure.

[observed] The [section measurements](oracle/cost.csv) use the raw
release ABI, rustc -O, a warm-up and 21 alternating pairs per section
with a separate Rust repeat. The [driver](oracle/cost.rs) checks equal
results before timing and consumes all outputs. The intervals use the
same resampling rule as the summary. Ratios above one cost more in K.

| Work per call | Calls per sample | K/Rust | 95% interval | Repeat Rust/Rust | 95% interval |
|---|---:|---:|---:|---:|---:|
| 64 descending hole rows, 32 keys | 1,000 | 1.986 | 1.677–2.101 | 0.985 | 0.913–0.999 |
| 512 descending hole rows, 256 keys | 30 | 6.162 | 5.587–6.353 | 0.989 | 0.978–0.993 |
| Pack and rank 64 warnings | 2,000 | 1.503 | 1.302–2.146 | 1.084 | 0.910–1.510 |
| Order 64 report IDs and their refusals | 5,000 | 0.909 | 0.900–0.918 | 1.000 | 0.995–1.004 |
| Format one missing-map message | 20,000 | 2.510 | 2.472–2.558 | 1.000 | 0.988–1.002 |
| Select the first of eight errors | 100,000 | 1.060 | 0.888–1.126 | 1.002 | 0.996–1.107 |

The Rust comparators use the original map loop, rank functions,
format strings and first-error helper on small types. The report
workload models ordered publication of integer IDs. It excludes the
snapshot callback and report materialization. Packing and result
allocation are timed. The same Rust first-error helper converts the
selected vector into one public error in both paths. See
`python3 oracle/cost.py` after the main check.

A separate run of the combined section binary under time -l reached
3,440,640 bytes RSS. This includes the Rust control. At 512 inputs
the K bridge uses 10,240 logical bytes for four u32 columns and an
order vector, plus 9,216 bytes of live K rows at 36 bytes per distinct
key. Rust prepares 10,240 bytes of Point and ID pairs, plus its BTreeMap
and the returned 1,024-byte order. This omits allocator slack and
metadata. Retained real payloads cost more on both sides. The 64-entry
workload stores 64 four-word K rows and 16 u32 misses in its two
arenas, plus caller buffers. The warning batch uses two offsets and a
rank per row in addition to the copied bytes. The reply is four words.

[inferred] Descending order makes shifting after binary search grow
quadratically. Measure a stable sort of input IDs followed by a linear
last-write pass before considering adoption. Profile the producer join
and compare lending existing UTF-8 against packing the warning batch.
The report model's smaller median cannot establish a speedup on real
reports. The reply interval crosses one. Keep shipping Rust. These
results give no evidence that a syntax or language change is needed.
