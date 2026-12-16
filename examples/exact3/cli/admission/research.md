# CLI admission and formatting study

## Formatter boundary

[observed] The merged Contract CLI has no K format_source_at or
span_byte_range. The former remains the external Rust call, including
its source loading. The latter has a local K stand-in, xcli_a_span,
in fmt.lsrk. Reuse Contract's version when it lands. The span starts
and ends are one-based byte columns. The diagnostic reader computes
the displayed column after clamping them to UTF-8 boundaries.

[observed] On 1,000,000 deterministic source, path and coordinate
combinations the K range agreed with the two Rust functions. The path
matcher from fix preserves an initial relative dot and parent components.
There were 268,055 present and 731,945 absent ranges. All 96 command
comparisons agreed on the complete result, text, findings, next steps,
artifacts and final file contents. They check mode 0640 and directory
contents after each real run. This includes the table's example, the
missing file, non-ASCII inputs, CRLF and all eight flag combinations.
The 119 replays include 13 synthetic write sequences. They cover a short
write, interruption, zero progress, a failure in each fallible phase,
cleanup failure after the first error, the last available name and all
1,000 collisions. Wasm checked 9,097 calls including short destinations.
The [24 automatic faults](oracle/atomic-mutations.tsv) in the atomic
writer all failed the Wasm replay, with no timeouts.

## Cost of a real command

[observed] The [samples](oracle/bench.json) alternate optimized Rust,
K and a second invocation of Rust in forward and reverse order. Each
program uses the same Contract library, arguments, source file and
postconditions. It times the handler from the first target choice through
the complete result. Restoring the fixture and checking the result are
outside the clock. Each row has 15 paired samples, median times and
paired changes with a 95% interval from 10,000 bootstrap samples. Peak
RSS is the maximum across child processes.

| Work | Rust / K ms | Paired change in % | Rust control in % | Peak bytes, Rust / K / control |
|---|---:|---:|---:|---:|
| 128 checks | 93.784 / 59.647 | −22.78 [−47.39, +15.12] | −22.92 [−58.71, −9.44] | 4,407,296 / 4,407,296 / 4,407,296 |
| 8 replacements | 209.841 / 211.308 | +3.96 [−19.28, +46.56] | +12.08 [−16.61, +101.67] | 3,997,696 / 4,046,848 / 4,014,080 |

[inferred] The first Rust check took over two seconds. The repeated
Rust control was as far ahead as the K arm across the paired samples.
Neither result establishes parity. Preserve fsync, link semantics and
the original read-only mode when revisiting performance. An integrated
profile should separate file latency from the cost of copying a large
formatted string into both JSON and text.

## Language considerations

[inferred] Explicit phases keep an I/O failure stable through cleanup
and let the test driver inject short writes without a second policy
implementation. A separate tag for the location policy would make the
nine argument words easier to audit. Shared value records work inside
K. This boundary still has to cross the generated host ABI. No new
language feature is necessary for this slice. The lane brief excludes
external reviewers. The design panel seats remain open.

## Input from editors

[observed] The stock and adapted check handler agreed on 17 requests
including malformed flag combinations and the two grammar outputs.
The comparison hashes the serialized result, text, findings, next steps
and artifacts together. The remaining 109 cases compare warning and
error names, bounded reads, UTF-8 errors, five large read sizes and
54 buffer sets, including duplicate paths through a symlink. The
three-arm suite has 156 editor cases. The two suites together reach
9,775 Wasm calls. All 24 seeded editor changes were refused.

[observed] The generated comparison agreed on one million typed buffer
decodes and path checks, with 560,891 accepted sets and 500,345 paths
with the required extension. Keeping the path relative until the
extension check matters for empty names and dot components. A serde
struct may be a sequence with fields in declaration order. The K
decoder accepts these in addition to explicit keys. Rust still formats
errors for rejected input. Producing exact diagnostics for malformed
JSON and all rejected shapes remains open.

[observed] The first adapter installation replaced an expression inside
its own newly added input function. Rust reported E0425 for check::run.
Matching the original multiline target binding fixed the splice. A fresh
stock and adapter run reproduced all 126 saved answers. Cargo emitted
build dependencies after the release versions of serde and exact_schema.
The harness selects the optimized artifacts to keep the ABI consistent.

## Host guidance and range ordering

[observed] All 308 [stock answers](oracle/sites.jsonl) agreed with the
adapter. The four full calls use the source literals from the authored
binding and conditional drawing tests. They compare the full result,
text, findings, next steps and artifacts. The other 304 cases include
all 32 list hints and four CLI overrides, supplied and empty host
guidance, a root drawing with and without explicit sites, the full
unsigned count range, related sites, emoji, equal file prefixes and
ties in byte position. The three K builds agreed on all 304. The
[comparison](site-comparison.json) records the 24 seeded faults and
the aggregate Wasm count. No Rust test file is covered by these four
calls alone.

[observed] An initial scratch link overlapped a Cargo rebuild and lacked
the exact_js_ts_build rlib. The next stock run caught an undeclared
overlays-stdin flag in the synthetic request. Filling the same flag and
argument slots as the parser made the stock handlers run. A short
style key then produced BoundsTrap in the adapter. A prefix probe with
eq_at requires enough bytes, including after the decimal digits.
The first list hint buffer also rejected a valid 296-byte hint. It now
has room for 512 bytes, checked against the complete provider list.

[inferred] The explicit range loan makes publication easy to audit,
but the current adapter copies each earlier range on each duplicate
probe. A packed table for the whole admission result and a single pass
would reduce allocation. The sort uses an in-place heap of ordinals.
It orders by display path before offsets. Equal offsets within a file
derive the same source location. Investigate the cost of copying files
and sorting separately before drawing a conclusion about speed.

## Editor and admission baseline on 91ed8193

[observed] The [six-workload rerun](oracle/editor-timing.json) uses
the 15 triples and 95% paired median bootstrap intervals described
above. Each row includes the maximum resident bytes per program.
The stdin case validates 4,096 repetitions of a UTF-8 source fragment
through the real bounded reader. The buffer cases parse eight files,
or reject the same input with a trailing period. Valid calls populate
the Contract session and check each lookup. The location case renders
128 unsorted uses across 17 files. Its timer starts after cloning the
inputs and stops before verifying the text and related site order.
The timer includes adapter setup and scratch inside each handler.
Session and output destruction follow validation outside the timer.

| Work | Rust / K ms | Paired change in % | Rust control in % | Peak bytes, Rust / K / control |
|---|---:|---:|---:|---:|
| 128 formatter checks | 58.540 / 46.305 | +4.42 [−45.45, +42.45] | +10.87 [−29.30, +92.75] | 4,407,296 / 4,390,912 / 4,407,296 |
| 8 replacements | 901.217 / 693.274 | −16.48 [−28.74, +51.09] | −15.53 [−48.73, +9.19] | 3,981,312 / 4,014,080 / 3,997,696 |
| 64 stdin reads | 3.464 / 37.811 | +982.38 [+520.16, +1693.47] | −17.17 [−48.40, +49.02] | 9,076,736 / 9,469,952 / 9,175,040 |
| 32 buffer sets | 113.801 / 136.566 | +20.00 [−2.65, +38.43] | −16.17 [−45.56, +4.15] | 9,617,408 / 10,092,544 / 9,617,408 |
| 32 invalid sets | 5.286 / 26.844 | +398.08 [+332.72, +491.82] | +4.44 [−22.74, +76.08] | 9,142,272 / 9,977,856 / 9,224,192 |
| 128 finding lists | 4.407 / 4.762 | +38.64 [−32.79, +58.51] | −22.46 [−48.72, +19.76] | 15,007,744 / 15,253,504 / 15,024,128 |

[inferred] The shared host shows substantial variance. Ratios of
marginal medians can even reverse the paired direction. Stdin and
invalid inputs show clear regressions and all other cases remain
unresolved. The adapter performs an additional UTF-8 validation to
construct a safe Rust String. The rejected buffer path also pays for
serde to supply the exact error after K walks the document. Profile
these passes separately, including the foreign allocation and transfer
costs. These are optimized handler comparisons with ThinLTO disabled.
A shipping process comparison with these bodies is still needed.

## Module operations

[observed] On compiler 335a4d45 the [module comparison](module-comparison.json)
matched all 78 calls to the original Rust handler. It compares the
complete outcome and directory bytes and modes before normalizing a
temporary directory in the saved diagnostic. All 210 replays passed
on three builds, including 29 creation traces and six receipt traces.
The combined admission Wasm probe made 12,400 calls. All 36 directed
changes failed. In 1,000,000 generated documents the extracted Rust
manifest code and K agreed on 482,580 changes, 345,824 refusals and
171,596 parse errors. The 63,710 one-byte-short probes all requested
a retry. The generator initially hit E0382 when it moved a JSON object
key before reusing it. Cloning that key repaired the harness.

[observed] An interrupted write repeats at the previous offset. A
zero write aborts. A later directory cleanup failure cannot replace
a manifest mismatch. The original inode stays locked across rename.
The stock receipt preserves typed field order, unlike a generic JSON
value. The unchanged module provider's ms_release_json preserves this
order while the CLI controls when the temporary file can be published.
Its published inspection projection does not run the complete local
provider. Keep Rust at that boundary and keep the file partial.

[observed] The [timings](oracle/module-timing.json) measure eight real
calls per process in 15 paired triples. Setup, postconditions and
teardown are outside each timer. RSS covers the whole process. These
optimized handler runs omit ThinLTO and run with shared-machine load.

| Task | Rust median ms | Adapter median ms | Median paired change, 95% bootstrap interval | Rust and adapter peak RSS bytes | Rust repeat change |
|---|---:|---:|---|---|---:|
| Create five files | 321.43 | 233.53 | −32.09% [−45.54, −14.12] | 3,702,784 and 3,686,400 | −7.92% |
| Inspect iOS and publish receipt | 430.78 | 126.99 | −75.78% [−92.57, −58.59] | 10,895,360 and 10,977,280 | −58.22% |

[inferred] The Rust control changed by −73.84% to −31.48% on
inspection. Creation's control interval was −46.59% to +42.11%.
The adapter always ran in the middle. Cache state and storage latency
could explain the gains. Rotate every position and measure complete
release processes before drawing a speed conclusion. Keep Rust.

## Compiler report projection

[observed] The harness copies the original Rust loops for compiler
diagnostics, target findings and the final outcome. The [comparison](report-comparison.json)
matched 256 compiler cases and 80 final outcomes. All 432 replays
passed native, ASan/UBSan and Pilot and rejected 24 directed changes.
These include 64 target messages and 32 platform decisions. The
admission Wasm run reached 14,496 calls. All 126 editor and 308 site
cases also agreed through the changed adapter. The harness initially
failed E0277 for a boxed Path built from a string. It now converts a
borrowed Path to the compiler type.

[observed] A seeded generator compared 1,000,000 reports in process,
including text, sorted JSON object keys and the serialized findings
in order. The six feature totals in the evidence count 500,263
compiler diagnostics, 249,696 holes, 250,045 edit sets, 499,431
target findings, 249,820 ranged target findings and 250,043 empty
reports. Coordinates include zero, columns within multibyte scalars
and end columns beyond the file. A present empty file and an absent
file have different range behavior. A typed hole overrides generic
actual text even if the expected type is empty.

[observed] In the [paired projection runs](oracle/report-timing.json)
each of six possible orders of Rust, adapter and Rust control ran
three times. Each sample sums 128 calls on fresh typed reports.
Generation precedes the timer. The two implementations both consume
the input and return a Rust outcome. Neither includes compilation or
ThinLTO. Peak RSS covers the full process.

| Diagnostics | Rust median ms | Adapter median ms | Paired change, 95% bootstrap interval | Peak RSS bytes, Rust and adapter | Rust repeat |
|---|---:|---:|---|---|---:|
| 1 | 0.145 | 0.227 | +53.21% [+30.40, +294.49] | 6,946,816 and 7,012,352 | +4.29% |
| 64 | 20.738 | 36.599 | +101.79% [+5.13, +226.40] | 7,454,720 and 7,667,712 | +2.33% |

[inferred] Rebuilding the strings and parsing the compact value may
explain part of the cost. Profile the combined process before tuning.
An arena of diagnostic spans could retain the source and message
loans through assembly and remove one transfer per finding. The
foreign source and edit lifetimes need to extend to final publication.
Keep Rust for both workloads.

## CLI path labels and schema names

[observed] Rust keeps the interior spelling of a relative suffix,
even repeated separators and dot components. It normalizes both ends
and preserves an initial relative dot when the prefix is empty.
Canonicalization of the file precedes the base only after lexical
failure. A missing file preserves the input spelling. A symlink can
produce a longer label. The first compiler attempt used a two-argument
copy and failed with “copy takes 3 arguments”. Reusing the transfer
writer fixed it. The Rust enum takes from_bit. The harness had first
called from_wire and received E0599.

[observed] The [path comparison](path-comparison.json) matched 300
labels, 1,405 wire spellings and 32 source ranges. With 27 additional
completion cases, all 1,764 replays passed on three builds. The first
empty-base mutant survived on a relative input. An absolute input
with an empty base distinguished the resulting leading slash. All
20 directed faults were then rejected. A million raw path pairs
included 84,481 successful prefix removals, 43,243 of which needed
lossy conversion. The whole admission suite made 16,562 Wasm calls.

[observed] The [timing samples](oracle/path-timing.json) rotate all
three positions over 18 triples. They include output allocation, omit
ThinLTO and exclude file lookup on the direct path workload. RSS is
the whole process maximum. Intervals bootstrap paired median changes.

| Work | Rust median ms | Adapter median ms | Change and 95% interval | Peak RSS bytes, Rust and adapter |
|---|---:|---:|---|---|
| 8,192 lexical labels | 0.561 | 0.872 | +51.03% [+24.37, +76.90] | 2,670,592 and 2,686,976 |
| 256 pairs of wire names | 0.078 | 0.602 | +640.82% [+554.22, +709.83] | 2,686,976 and 2,752,512 |

[inferred] The Rust schema exposes generated constants while the K
reader traverses the serialized schema for each lookup. Measure the
combined command before changing storage. A precomputed name index
in the schema provider could remove repeated object scans. Keep Rust.

## Hole object boundary

[observed] The independent report sample on 335a4d45 rejected 22 of
24 faults. A duplicate guard masked the first survivor. The public
entry point already checked the same bytes before calling the private
writer. The second survivor changed acceptance of a three-byte object.
No nonempty object fits in three bytes. Removed the duplicate and
required at least six bytes, the size of {"":0}. The accepted loan
still comes from the typed compiler. This check only guards its shape.

[observed] Replaying the 434 report tests on all three arms passed.
Two new probes refused both an off-by-one minimum and a short-object
fault. The expanded admission Wasm run passed 17,458 calls including
bad opening and closing delimiters. The earlier random sample used
the old guard and remains recorded as 22 of 24.

## Manifest audit

[observed] The first independent sample rejected 21 of 24 changes
to manifest.lsrk, with no timeout. The tests missed a four-byte
header before a malformed document and a trailing hyphen or segment
beginning in a digit after a valid local prefix. Both are possible
at the raw ABI. Added both tests and a check for short pretty output.
All three new directed faults were refused. The 213 module replays
passed on all three arms and admission passed 17,466 Wasm calls.
The signed status check at line 78 also survived. The equivalent
space result and its preconditions are in the root survivor ledger.

## Completion counts

[observed] An independent sample on starter.lsrk caught 23 of 24
changes. Removing the guard on completed byte counts survived. The
K and Wasm probes now reject a count on a non-write, a failed write
or an interruption, and a count beyond the outstanding bytes. The
full state must be unchanged on rejection. The first directed rerun
omitted the private helper in the extracted test, so it emitted no
test JSON. Moved the helper above the public test declarations. The
rerun passed all 214 tests on each arm and rejected all three directed
changes. Admission now passes 17,470 Wasm calls.

## Inspection audit

[observed] The sample on inspect.lsrk refused 18 faults, accepted
five and timed out on one. Removing the end-of-array break at line
58 ran past 120 seconds in scratch/inspect-6.tsv. It receives no
rejection credit. The repeated syntax check is in the root survivor
ledger. Added the shortest local prefix with a second link, a
protocol route without entries, and an empty receipt. The first
test build reported LSR0002 on the reserved binding out. Renaming
that local fixed the harness. All 217 module tests passed on the
three arms, the four new directed probes failed as intended and the
admission Wasm run passed 17,477 calls.

## Module packet and duplicate diagnostics

[observed] The module sample on 335a4d45 caught 14 of 24 changes.
Three have unreachable equality cases. The others concerned explicit
app selection, short error or package buffers, a mismatched file
count, the final empty body and the body length. The first expansion
passed 221 cases per arm, rejected seven directed probes and passed
17,487 admission Wasm calls. The name and body readers duplicated
bounds checks from the module provider. Both now use ms_end on the
immutable packet. The final empty body remains a valid four-byte
frame. A length beyond the loan fails before cursor advancement.

[observed] The independent admission sample caught 21 of 24
changes. The host prefix test now rejects an unqualified key whose
whole name matches a previous style suffix at the same site. One
remaining comparison operates only on unequal offsets. The other
is a size limit above the largest possible repair. See the root
survivor ledger. The revised module and site suites passed 526
cases per arm, rejected eight directed changes and passed 17,488
Wasm calls. These are separate reruns. The initial automatic
samples still describe the earlier revision.

## Overlay and read boundaries

[observed] The 335a4d45 automatic sample caught 19 of 24 changes in
overlays and 23 of 24 in check. Added a six-byte near miss for the
source key, a repeated source key, a trailing token, a second root
after a scalar and a one-byte workspace for a duplicate two-byte
path. Rust and K agreed on all 130 direct cases. All 161 replay cases
passed per arm, three new directed mutations were refused and Wasm
passed 17,501 calls. The two equivalent changes are in the root
survivor ledger. A rejected packet can have dirty scratch. Callers
consume only a positive length.

[observed] An empty successful read requires no diagnostic space.
A zero-limit request still asks for one byte to detect overflow.
Supplying an empty completion with a zero-byte destination must
return success. The new probe rejects a greater-or-equal capacity
test. It brings this suite to 162 replays per arm and the admission
Wasm run to 17,503 calls. The results are separate reruns of the
directed cases, not a recount of the initial samples.

## Formatter range publication

[observed] On 335a4d45 the automatic sample for fmt refused 23
changes out of 24. Ordinary Contract errors always provided a valid
line in the selected source. Reuse the actual Unicode syntax error
with four injected private completions. The same path retains the
original byte range. A different file, line zero and a nonexistent
line remove the range. These cover the caller's file predicate and
the two None exits in Contract's span_byte_range. No synthetic
completion counts as another run of the shipping formatter. All
123 formatter and writer cases passed on each of three arms. Four
directed changes were refused. Admission passed 17,539 Wasm calls.

## Admission context, compiled sources and authored ranges

[observed] `oracle/probe_context.rs` uses five applications from
`cli/tests/table.rs` and `cli/tests/table/authored.rs`. A first trial
with compile_path_mapped agreed on 264 comparisons but its source map
had neither command PCs nor translations. That agreement is insufficient.
The retained harness calls compile_path_ported with admission capture.
The native query on the command application finds three clipboard calls.
Preview includes the unused action and finds four. The locale query
finds two calls. The package application finds both aliased clipboard
writes, the explicit send and the resource. The 264 comparisons include
a set union and a multi-key missing report starting from 17 errors on
each application.

[design] The public CLI context chooses a route, resolves a binding or
operation and carries the full host node number. A stored call kind
selects a direct named predicate in a match. The plan, map and callback
arguments still belong to the calling crates. The adapter borrows their
values at the Rust interface. It converts the Plan with the original
core-plan bytecode adapter and projects node wires, parent IDs, region
parents and external event names. K reads the bytecode and issues map
queries for tools, translations, locale names, node starts, binding
and handler locations, resources or action PCs. Each provider response
can supply both a specific span and a node start. K decides which to
use. The contract map's path is indexed by the span source ID.
K stores two typed arenas for one invocation. One indexes compiled
source paths and keeps the last text of equivalent paths. The other
preserves ordered tools and translations, or maintains a sorted union
of authored ranges before byte conversion. Invalid spans are discarded.
The displayed path sort and first diagnostic remain a separate step.

[boundary] The Rust trait signatures still carry map references, ranges
and callback arguments. Incoming missing keys and counts are framed in
the provider's order. K advances the cursor, performs the site-key lookup,
counts errors, decides whether to request guidance, forms the diagnostic
and checks earlier locations. The calling check.rs still collects the
engine's callback into a Rust map. That separate gap is open in SEAMS.tsv.
Contract's map accessors and the compiler remain provider operations.
All code taken from engine/core-plan/bytecode, its core-eval vendor,
and engine/core-plan/types.lsrk is copied unchanged under vendor/bytecode.
The joined consumer imports the provider's CpInstruction directly.
The build selects complete K declarations and the ABI installer uses the
same provider's unmodified Tables conversion.

[checks] The unmodified Rust output is captured separately from the
instrumented projection. The latter freezes the incoming columns and
observed map request sequence. Replaying requests alone cannot establish
correctness. The final file, start, end, line and column are compared
with Rust. The temporary directory portion of absolute paths and the
Rust checkout are normalized only after comparing the live output.
R9 and R10 run the same cases with requests, range publication, locale
construction and missing-key iteration individually skipped or their
answers replaced. A crash or link failure is a failed experiment.

[performance] The timed workload holds the compiled plan and source map
outside 512 calls to refusal_ranges. Rust and the adapter receive the
same borrowed plan. This includes the conversion of the provider's
tables and sources on the adapter side. Peak RSS covers the whole process,
including the compiler. Each of the six orders of Rust, adapter and
Rust control occurs three times. The interval is a 10,000-sample paired
bootstrap of the median relative time. This comparison cannot establish
end-to-end check or release parity. Keep Rust in place.

[observed] The [paired samples](oracle/context-timing.json) on 335a4d45
include 18 triples per fixture. Times are medians in microseconds per
lookup. RSS is the largest observed process footprint in MiB. The
percent column is the median of paired changes, with 95% intervals.

| Fixture | Rust µs | K adapter µs | Paired change | Rust control | RSS Rust / K |
| --- | ---: | ---: | ---: | ---: | ---: |
| bindings | 1.120 | 11.605 | +777.8% [+317.2, +1228.0] | -6.9% [-28.2, +31.7] | 13.44 / 14.30 |
| svg | 0.401 | 1.361 | +282.7% [+149.3, +1906.9] | -6.5% [-22.9, +6.7] | 13.86 / 13.77 |
| commands | 629.112 | 632.528 | -10.2% [-31.8, +46.4] | +13.4% [-36.1, +46.2] | 13.50 / 13.83 |
| locale | 589.252 | 663.209 | -11.0% [-37.4, +50.2] | +5.3% [-19.2, +52.8] | 13.53 / 13.45 |
| modules | 822.340 | 745.482 | -19.6% [-45.9, +0.0] | -32.4% [-52.4, +18.3] | 13.83 / 13.45 |

The binding and root SVG cases regressed. Command, translation and
module handler results remain unresolved. Those three include path
canonicalization and the repeated Rust measurement also varies widely.
All five still pay for converting the full tables on each adapter call.
Profile the integrated check and reuse a provider loan before attempting
adoption. No experiment here changes the shipping CLI.

### Admission consumer boundary tests

The first automatic sample of context.lsrk left eleven changes. A Node
process stalled on the event-dispatch variant. Replaying the very same
Wasm binary and fixtures in a fresh process failed at the request length
(one word returned, four expected). Only then was the stalled process
stopped. The second sample ran independently and rejected that change.

The new private probes cover module shadowing, a zero-length native
entry buffer, an incomplete site triple, four ways a drawing can be
ineligible, a text loan shorter than its declared extent, a span past
EOF and both empty and absolute locale names. The first test source
used the reserved name out. Renaming the local to rows allowed the build.
The next sample rejected 38 changes. The remaining malformed input guard
used two disjunctions. Adding a short plan with a valid site list and
a valid plan with no result space tests the other disjunction.

The final automatic sample rejected 39 of 40 variants. The surviving
unconditional clipboard scan has no observable result for named,
module and send routes. Only the clipboard route reads that predicate.
The scan is pure on valid provider rows. The guard avoids wasted work.
See [the sweep](context-mutations.tsv) and the shared survivor ledger.

The Node process for m16 stalled. A direct replay of the identical
Wasm file with SHA-256 7540852ad8a6b520b81d32ee4adec148fcdb41a2983341d3daf6722f4867db48
failed its assertion before the stalled child was stopped.

The Node process for m20 stalled. A direct replay of the identical
Wasm file with SHA-256 f48f918c7db41f88071617f4cad7f7a3182ece52728abe8e655dac4aa8d618bf
failed its assertion before the stalled child was stopped.

The Node process for m38 stalled. A direct replay of the identical
Wasm file with SHA-256 5f9f51e2a552dfaff9dbd0a5061f0cc311c6e7347792f431b04673eaaab9d1a9
failed its assertion before the stalled child was stopped.

## Contract session requests and overlay storage

[ownership] The compiler group supplies the schema, Unix path order,
canonicalization protocol, ordered key and value ranges, capacity
negotiation and callback state. Only K mutates the range and byte
prefixes. A set becomes visible after all inserts. A present empty
value is distinct from an absent key. The target and editor requests
borrow one provider handle until the matching completion. Rust still
populates CompileSession from the finished pairs and calls the actual
graph compiler. The serde fallback for rejected input and alternate
shapes remains. The three waiting rows stay partial.

[observed] On 335a4d45 the [comparison](session-comparison.json)
matched 130 cases. Suppressing the query or replacing its packet
with a valid install packet changed cases 73, 76, 79, 82 and 88,
including a symlink alias, with zero-based indexing. The generated
parser and path comparison ran 1,000,000 inputs, with 560,891 buffer
and 500,345 path acceptances. This generator exercises the decoder
and path decisions. It does not compile a million source graphs.
Two focused tests passed on all three arms. The Wasm run passed
18,583 calls including the key phases, zero capacities, empty values,
alias lookup, busy session, stale completion and target flags.

[ergonomics] Passing an editable Slice of CliRange to the owner's
read-only function produced LSR0105, which expected SlabView.
Separate the lookup and retryable store to keep the original imports.
A private local FixedArray of the imported row produced LSR1003
and LSR0107. A local repeat of the declaration conflicts with the
owner's type. The typed Rust and Wasm clients now lend their ranges.
The first scratch control invocation resolved a relative artifact
path against the CLI checkout. Using the absolute path fixed it.

[performance] The [stream rerun](oracle/session-timing.json) used
15 alternating triples of 32 calls to the shipping reader, adapter
and repeated Rust control. Valid batches measured 94.304 ms in Rust
and 214.623 ms through K. The median paired cost rose 126.40%
(95% bootstrap interval +37.51% to +193.77%). Peak RSS in bytes
was 9,404,416 and 10,993,664. Invalid batches measured 5.811 and
24.042 ms, up 300.54% (+175.72% to +562.40%), with RSS 9,027,584
and 9,879,552. The Rust control medians moved −3.49% and +42.39%.
The adapter adds copying, path resolution and a second representation.
Profile these separately after the graph driver lands. Keep Rust.

## Check callback storage

The first standalone replay in oracle/collect.py used the pinned
check.rs callback and the Sites alias with ordered numeric triples in
the declaration order of AdmissionSite. It checks 17 successive states,
including repeated insertions and retries after either backing loan is
short. Both tests passed in all three arms. The first separate native
build approved 23 of 63 sites and kept 40 checked. The unit result
excludes provider timing, allocation and enum conversion. The integrated
trial must also exercise the real callback. Use the existing editor
workload for the group baseline. Retain the Rust control samples and
maximum RSS and compare median paired times without a shipping claim.
## Admission site collection

[observed] On 3214567e, [15,625 maps](site_map-comparison.json)
matched the BTreeMap of BTreeSets after 1,000,000 insertions. The
inputs exercise all seven variants, equal and repeated keys, empty
sets, long and non-ASCII names, embedded NUL, duplicate IDs and
maximum u32 values. Skipping collection or replacing the returned
IDs changed 32 of 32 maps each. The 130 streams, 308 site cases,
264 compiled cases and eight earlier controls also passed. Existing
vectors were unchanged. Only the two test fixtures that constructed
the old alias have separate typed input constructors.

[correctness] New keys first reserve bytes and a row, then publish
the ordinal. Sets use binary search and a backwards shift in the
same buffer. A duplicate detected at full capacity succeeds. Explicit
empty keys still suppress fallback searches. The first shared sweep
missed insertion of an empty key at capacity and collection from an
exactly full column. Both tests now run. The seeded loop with an
inclusive upper bound is rejected by the native time limit. The
rerun rejected 38 of 40. Both survivors require equality under an
outer inequality. See ../mutation-survivors.tsv. A client change
rejected empty collections under the strict precondition. The
combined snapshot preceded the seven new zero-capacity queries.
All three mutations failed on the revised client sweep.

[ergonomics] LSR0203 rejects a public precondition comparing the
row count with rows.len/4 when imported. Local checking accepts it.
The public bound is now the word count, and both exported operations
validate stride capacity before indexing the backing store. A
precondition supporting stride would express the actual invariant.
The compiler log is in scratch/sitemap/require.log.

[performance] The [18 balanced triples](oracle/site_map-timing.json)
per row each measure 24,576 inputs and full enumeration into the
same shape. Max RSS includes the whole process. Small batches have
12 entries and up to four keys. Spread and repeated batches have
256 entries with up to 64 keys or one key. The K comparison sorts
its key enumeration in the test to compare against Rust key order.
The handler requests keys in missing-map order.

| Shape | Rust ms | K ms | Paired median and 95% interval | Rust control and interval | RSS Rust / K bytes |
|---|---:|---:|---|---|---|
| Small | 1.268 | 0.999 | −12.02% [−27.00, +15.82] | −25.24% [−46.14, −1.91] | 2,736,128 / 2,703,360 |
| Spread | 2.801 | 7.270 | +157.37% [+59.73, +283.37] | +63.44% [−32.40, +218.79] | 2,899,968 / 2,981,888 |
| Repeated | 0.466 | 2.391 | +374.73% [+290.82, +588.19] | +4.51% [−0.60, +69.72] | 2,752,512 / 2,916,352 |

Measure scan, shift and ABI costs on an integrated check. The larger
cases regress and the small comparison remains unresolved. Keep Rust.

## Host guidance

[observed] On 3214567e, all [288 cases](guidance-comparison.json)
agreed with the Rust callback. These exercise ten provider keys,
every ordered pair of keys, embedded NUL, Unicode, a missing last
byte and generic messages, in both modes. Both controls changed
all 130 nonempty results. The unmodified 130 stream, 308 site
and 264 compiled-plan comparisons still passed along with the
earlier controls. The call uses a named predicate on the selected
mode. The host owns provider order. The CLI owns the decision to
request it and the lifetime of the returned hint.

[correctness] The shared sweep refused 40 of 40. The client refused
26 of 35 with the actual host. The ten nonempty provider responses
measure 148, 149, 138, 194, 78, 159, 81, 102, 64 and 80 bytes.
Each has one NUL and two nonempty fields. Unknown input returns
zero. Invalid UTF-8 returns the maximum u64, also covered in Wasm.
Thus 511, 512 and 513 byte buffers and thresholds agree. No malformed
packet can arrive from this provider. The shared tests cover the
malformed case independently. On an absent response both offsets
stay zero, so skipping the early return produces the same length.
See ../mutation-survivors.tsv for each equivalent change. Recheck
these bounds when replacing the vendored files.

[performance] The [18 rotating triples](oracle/guidance-timing.json)
each include 9,216 requests. Preview took 0.0142 and 0.2068 ms at
the median with maximum RSS of 2,686,976 and 2,703,360 bytes. The
paired change was +1,360.04% (95% bootstrap interval +1,334.19%
to +1,393.81%). Rust against itself moved +0.29% (−0.59% to +0.89%).
Native guidance took 0.6843 and 3.3459 ms, with RSS of 2,801,664 and
2,703,360 bytes. Paired change was +413.04% (+292.99% to +600.38%).
Rust against itself moved +19.40% (+2.83% to +108.69%). Both paths
regress. Measure the allocation per callback and the cost of crossing
the ABI on an integrated check. Keep shipping Rust.

The shared site map replaces the private collector. The callback replay compares every key prefix and every ordered set through xcli_site_ids after each event. The standalone check passed all 17 events on all three arms.

## Shared admission consumer

[observed] The focused [native comparison](seams-comparison.json)
used the published providers through the lead's normal join. Lean
approved 5,470 checks and left 3,344 at runtime across 18 modules after adding the capacity helper.
The first focused run stopped at a Python class binding error after
the text comparisons. Assigning the report to the probe instance
fixed the failure. The rerun passed.

Each of one million generated texts reached both host_style and
platform guidance. The Rust and K results agreed on 500,390 recognized
styles and 398,494 hints, including refusals and empty suffixes.
The additional 499,968 invalid byte cases checked K's native error
status separately because the Rust function requires a string.
Another million cases compared the isolated span and the full authored
range resolver with equivalent Unix paths, repeated points, a missing
preferred point and extreme columns. 475,740 yielded ranges. K chose
the last source text and preserved ordering for both ordered routes.
The old standalone path probe no longer performs a Rust map lookup in
the adapter. Its caller lends the single text directly.

One million projected site insertions agreed. Five adapter substitutions
changed 32 of 32 maps each. Omitting the empty constructor produces
the same empty state. Only the call count distinguishes that bypass.
The focused run uses the original enum with numeric ID wrappers.
Keep the real Cargo type comparison and the earlier three-arm vectors.
The site backing now grows independently by column and saturates at
the binding limit. A map requiring more than one loan still lacks a
segmented interface. Withhold complete status pending that boundary
and the rest of the per-entry negative controls.

## check.rs callback wiring and baseline

[observed] The focused driver installs the adapter in scratch and
executes the resulting callback bodies. The stock guidance closure
comes directly from check.rs. The provider comes from apple/tool.
The native run repeated the text, span and map results above through
this wiring and all six site controls. The event replay still uses
the original check.rs insertion closure. No provider was redeclared
in K.

The [small site workload](oracle/projected-timing.json) measures
24,576 insertions per sample, including enumeration and conversion
to sorted Rust rows. The existing balanced triple protocol gave
18 paired samples with numeric ID wrappers. Median Rust time was
69.29 ms and K time was 89.34 ms. The paired median change of +59.9%
had a 95% interval from −37.5% to +206.2%. The Rust control changed
−45.8% with an interval from −70.6% to +121.2%. Maximum resident
sets were 2,146,304 bytes for Rust and 2,162,688 bytes for K. This loaded host cannot establish parity.
Rust retains the compiler, plan assembly, platform refusals, diagnostics
and report accumulation identified in NOTES.md.

The pre-merge experimental module error path asserted a positive
error length for every rejected manifest. A valid JSON document that
the manifest reader cannot represent would yield zero from the second
reader. Keep the previous Rust error conversion until those cases are
separated and the error text has been compared.

## Capacity and limits

The K policy takes the current u32 extent and the required u64 count.
It keeps a sufficient loan, doubles a short one or takes a larger
requirement directly. It caps doubling at the ABI limit. The adapter
supplies initialized storage and cannot carry a larger map across
multiple calls yet. This is an outstanding R12 limit.

The [sweep](capacity-mutations.tsv) refused 18 of 21 faults. The first
driver rejected the three survivors. The rerun checked exactly the
[three equivalent changes](mutation-survivors.tsv), with no timeouts.
An independent capacity test passed in all three native test arms
including Pilot. Six wasm32 calls agreed, with one residual Lean check
on the standalone module. The focused joined comparison detected both
additional faults through the requested capacity, 8 instead of 14.
All eight controls test the site adapter. Context, path and finding
functions are separate entry points.

The original full run and Cargo control used bindings built before
the capacity export. I interrupted them during native compilation and
the stock Rust build, respectively. Those attempts yielded no test
verdict. Both commands were restarted against the updated join.

## Joined Wasm replay

The [joined run](sample-comparison.json) completed 19,696 calls on
wasm32 with 5,520 approved and 3,349 residual sites. The focused
three-arm replay passed the growth boundary, shared client and
17-event stream tests. The latter keeps the original ordered
triple projection and uses the shared K map after every event.
This establishes neither a full Cargo result nor a rung 3 row.

## Joint K verification

The default group check completed the full replay with 3,578 tests on
native O3, forced checks with ASan and UBSan, and Pilot. It repeated
the 19,696 Wasm calls. The counts agree with the focused runs for
both Lean builds. These are the results through the Wasm stage.
The Cargo differential, remaining seeded checks and joint stock
and adapter suites are separate gates. No outcome from them is
inferred from the K results.

## Shared transfer consumers

The four changed handlers use the declarations in shared/cli_transfers.lsrk
and the existing Contract request and completion calls. The staged Rust
client packs string lengths, offsets, row lists and provider handles. In
particular, an absent string has offset zero and present empty text has a
real four-byte length. Fixed-width edit rows preserve byte offsets above
4 GiB. The containing loan still has the u32 length limit.

Run `./check.sh transfers` for the nine boundary tests on the optimized,
sanitized and Pilot arms. Run `./check.sh transfer-native` for the Rust
comparisons and `./check.sh transfer-sample` for the Wasm corpus. The latter
two select the admission functions and their transitive dependencies from
the lead's joined source. The regular check keeps the full join. The
focused build excludes the unrelated TOML diagnostic module that fails
the full native and Wasm certification at integration commit 31a620780c.

The native run used the release serde and serde_json artifacts named in
this lane's Cargo JSON log. The edit and adapter controls reused the same
compiled static library and ABI. See transfer-native.json for commands.
The generated buffer sets and manifests each cover 1,000,000 cases. The
manifest comparison includes 171,596 syntax errors and checks the original
message, line and column. The edit comparison uses the original to_diag_fix
and rel_display bodies and 1,000,000 generated fixes. The formatter checks
1,000,000 typed completions with a projected provider. This measures phase
and span transfer only. It does not run Contract's formatter. Six pairs of
controls change the observable result when a call is omitted or replaced.
The results do not cover every adapter entry or the unmodified CLI suites.

The first check_transfer.lsrk kmutate run rejected 34 of 40 faults with no
timeouts. Its six surviving changes exposed missing tests for an exact fit,
reversed intervals and report guards. Keep check-transfer-mutations.tsv as
the original result. The updated tests exercise those cases. The focused
Wasm sweep replays the survivors, expanding indistinguishable operator
columns on the same line. Eight of the ten variants returned a different
answer and two raised overflow traps. The module, formatter and buffer
sweeps each rejected ten changes. A single Wasm compilation gives each
variant its own function names. Each process runs one variant and the
unchanged variant must pass. See the four transfer-sweep JSON files for
source hashes and each substitution. `XCLI_SWEEP=1 ./check.sh transfers`
verifies them. `XCLI_SWEEP=kmutate ./check.sh transfers check` runs the full
40-fault check sweep again.

The full and focused builds have different sets of functions. Compare
Lean totals only for identical scopes. No source status or test replay
status changes from these measurements.
