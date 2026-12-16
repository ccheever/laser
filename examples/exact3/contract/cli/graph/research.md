# Contract source graph study

Type | Research
---|---
Status | Draft
Systems | Exact3, Language, Interop
Author | Codex
Date | 2026-12-15

[observed] Scope follows LLP 0042#how-the-work-is-organized and the
[graph handoff](../LEAD-NOTES.md#graph). LLP 0041#decision retains
shipping Rust. LLP 0041.004#one-decision-before-verification motivates
u32 indices and u64 byte counts. LLP 0037#results-and-decisions motivates
checking the returned contents independently of proof counts.

[inferred] Primary section workload is deciding whether code sits beside
the entry from two file facts and two declaration counts. Compare the
same decoded facts in optimized Rust and K, alternating order over 21
pairs. Report median paired difference, range, a Rust repeat and storage
per input. Compare the shipping filesystem call separately. No replacement
without a reproducible win or evidence of identical work and integrated
cost on all workloads. The machine is shared.

The lane brief precludes reviews. Astra 6.3, Fable and Neon seats remain
open. This is an author assessment.

## Design selection

[observed] 54 observations from Contract code_beside and design_path
passed the three arms and Wasm. All 24 mutations failed. The manifest
and directory provider still supply facts. Ordered case inputs include
13 literal dataset fixtures, malformed JSON, empty containers and seeded
file presence. See [pairs](oracle/bench.csv). Median time in ns per
160,000 calls was 373292 Rust, 233125 K with the generated binding,
371542 Rust repeat. Paired K minus Rust ranged from -615709 to 118500
ns with median -133793. Both decisions take two booleans and two u32s
(10 logical bytes), return one boolean and allocate no heap. The ABI
also checks a status. The shipping call including filesystem reads
took a median 2635167 ns per 100 calls on the last fixture.

[inferred] The sign changes and repeat variability make adoption
premature. The shipping workload also includes path and JSON work.
Scalar selection needs no new syntax or compiler change.

## Static data

[inferred] Measure 100,000 accepted relative specs over four paths in
21 alternating pairs with the same repeat and median rule. Compare
against the original spec tests and Path extension match extracted
unchanged from the Rust method. K checks UTF-8 at its byte boundary.

[observed] A first replay of the Rust cases gave 30 passes and one
failure across the first two modules. All arms returned false on
`test_cli_graph_file_25` for `./.../x.md`. The harness checked only
the immediate parent. Component ancestry fixed the supplied completion.
All 30 static tests then passed on the three native arms and Wasm,
including a one-row source arena that refuses the next cache insertion.
The Rust oracle keeps the original diagnostic ID, source count and
consultation count. The generator compares the original Rust predicate
on a million seeded valid UTF-8 paths. It does not exercise a million
filesystem operations.

[observed] All 40 sampled static mutations failed. On accepted specs
the median Rust and K times were 3049709 and 4280042 ns per 100,000,
with a Rust repeat of 3053542 ns. Paired median difference +1159542 ns.
See [raw samples](oracle/spec_bench.csv). Both borrow bytes and allocate
no heap on this path. The extra UTF-8 walk and checked ABI are included
in K. The source row holds five u32 fields and a cache entry holds four.
The session supplies interned bytes. No integrated memory or speed win
established. No new language change proposed.

## Source loading

[inferred] Measure 4,000 digests of the locals test corpus per sample
with the same comparison rule. Compare the shipping plan_digest to K
with a fresh 64-byte vector converted to a string and check all bytes.

[observed] All 50 captured revisions matched the shipping digest.
[Digest pairs](oracle/hash_bench.csv) had medians of 28157083 ns Rust,
33848625 K and 34617541 Rust repeat, median paired delta +9078042 ns.
The K wrapper borrows a 64-byte output, uses a 32-byte hash buffer and
the shared base SHA-256 and hex routines. Each source row and traversal
edge holds five u32 fields, with another u32 per active ID. Failed child
slots survive for diagnostics. This does not measure retained Rust ASTs.
Keep Rust. No new compiler feature is necessary for these rows.

[observed] The first load build said "Lean certify gate failed on
`load` (5 residual site(s)): cli_graph_digest failed certify no_alloc".
The shared hex function exposes no such guarantee. The ordinary full
Lean build succeeded. There is no allocation certificate for this entry.

## Package and graph work

[observed] data.lsrk writes each candidate into an exclusive byte
loan. It keeps .ts and .tsx substitution after both index files and
returns a distinct end status. The oracle copies the Rust ts_file body
unchanged from the pin and varies directory contents. Its 160 queries
include short names, a non-ASCII stem, misses and collisions. The
named binding and alias walk tests use provider rows. The live parser
and package reader still run in Rust. No K OXC equivalent was found.

[observed] The resolved walk stores a document ID and cursor per
active frame (eight payload bytes) in addition to source and edge
storage. Per-call arenas drop on all exits. It traverses uses in
order, skips completed files, distinguishes a conflicting local
origin, and leaves a consulted prefix and source table on ordinary
failure. The joined tail consumes that table, so file IDs, repeated
consultations and cycle errors are compared in publication order.
Seven Rust graphs with and without an explicitly selected design
supply 14 answers. Alias and rejection controls use constructed rows.
The final directory is five pairs of u32 endpoints. Temporary table
sorting uses one u32 index per entry. These are logical costs before
arena capacity, metadata, provider payloads and growth.

[observed] The first joined tail verify reported "no proof slot for
`i` at the 32-variable limit" and a failed cutpoint. Moving separate
loops to head, assets and missing-path helpers restored the full Lean
gate with runtime checks. A row slice lacks the scalar take method,
so the tail checks explicit counts before any publication. Recording
the compiler limit and reusing the existing row-slice work is enough
for now. No separate language change is proposed.

[inferred] The next performance experiment should measure the entire
joined graph after the file and design providers land. Linear scans
of active IDs and insertion sorting may lose on large packages. Try a
K-owned path index and an order vector, keeping first-match behavior,
disjoint loans and refusal rollback. Raw pairs here measure individual
sections. No speed or memory parity claim extends to the full graph.

## Additional timing baselines

[inferred] Measure the TypeScript candidate search through real file
metadata, 200 searches per pair. Start at app.js, with only app.tsx
present. Alternate the extracted shipping function with the K writer
and Rust metadata adapter. Separately measure the string table filter
over 160,000 directory entries, matching the Rust Path extension
predicate. Use 21 pairs with Rust repeats. Include the returned value
check. These do not establish integrated graph cost.

[observed] [Candidate and filter pairs](oracle/search_bench.csv) gave
the following times in ns. Differences are paired K minus Rust.

Work | Rust median | K median | Rust repeat | Difference min / median / max
---|---:|---:|---:|---:
200 searches | 1682125 | 1850250 | 1611625 | -2550209 / +121792 / +9241375
160000 entries | 1533042 | 228500 | 2024750 | -3931374 / -1305042 / -1082792

[inferred] The K path writer borrows a buffer of input length plus ten.
The adapter still constructs a PathBuf per probe. The table predicate
checks OS file-name bytes without allocation. Its advantage on this
mixture says little about a full directory sort or file metadata calls.

[inferred] For resolved depth-first traversal, compare a 3-document
chain and a 64-document chain. Use the same four-word edges, five-word
source rows, active stack, ordered output, linear key lookup and fresh
stores in both implementations. Run 1000 walks in each arm of 21
alternating pairs. Check source order, count and all consultations.
Report logical payloads separately from allocator overhead. The shipping
file walk cannot accept a resolved chain. Time an actual app and one
helper through source_graph_base and tail as a separate reference.

## Ownership and evidence limits

[observed] No new dependency implementation is claimed. Use the lead's
base snapshot 007 for text validation, SHA-256 and hex. Local stand-ins
for missing calls are the document, use, asset and string-table rows,
numeric name and path IDs, and recorded read and stage completions.
The Rust capture executable reads a separate instrumented test target.
Its 50 revisions cover all 16 names. The JSONL retains the manifests.
Only source hashing is replayed for every one of those revisions. The
manifest selection oracle independently reconstructs the literal cases.

[observed] The K tail consumes private arena suffixes. Only a successful
seal exposes the five ranges. On exhaustion the old root survives and
the consumer must discard all scratch suffixes. A test first missed
two mutations that treated a failed owner or library append as success.
Limit the owner arena to one byte, or the consulted arena to four paths
with the manifest already seen. The new tests refused both changes.
The revised sample refused 40 of 40 mutations in tail.lsrk.

[observed] The walk accepts resolved documents only. The cache miss
path always takes the supplied child independent of which read callback
would have produced it. Two flips of the read flags therefore survived
the walk sample. The graph mode never visits the full-load stage 4.
The short digest buffer is also refused by base_hex. The ledger lists
these equivalents. This is a sample. A different seed may reveal gaps.

[observed] Static path differences span -19137458 to +14089209 ns,
digest differences -66134917 to +85948875 ns. All timing ranges here
are sample extrema. Neither the ABI overhead nor the differing UTF-8
checks are isolated by these timings. The Rust repeat runs last so it
is a noise indicator with a possible warm-cache bias.

## Resolved traversal baseline

[observed] [Traversal samples](oracle/walk_bench.csv) include constructing
the rows and checking the results. The Rust comparison uses Vec and a
linear key scan. K uses the same key order with private growable arenas.
The Rust comparison sees opaque document and edge arrays through
black_box. K takes the length through its generated binding. Both pay
for fresh output buffers. Times are ns per 1000 traversals.

Documents | Rust median | K median | Rust repeat | Difference min / median / max
---|---:|---:|---:|---:
3 | 182958 | 104583 | 176334 | -4292250 / -73208 / +2204668
64 | 2447625 | 2321667 | 2367708 | -4102833 / -175583 / +3493292

[observed] Both fixtures reserve 64 documents of 40 bytes, 64 uses of
16 bytes and 192 output words. That is 4352 bytes of logical fixed
storage. The stack, source, edge and frame rows add 52 bytes per
active document at maximum depth, excluding dynamic capacity and
allocator overhead. The shipping call took a median 197081042 ns for
100 two-file graphs across 42 samples. It includes real reads, parsing,
hashing, scope checks and the tail. No integrated K equivalent exists.

[inferred] Both paired ranges cross zero. Large outliers also affect
the Rust repeat. The costs of checking, allocation, compiler optimizations
and the generated binding differ between these arms. This experiment
does not justify adoption or a compiler change.

## Timing uncertainty

[observed] The following sensitivity check uses the sixth and sixteenth
sorted paired differences out of 21 for each workload, in ns. The noise
column subtracts the first Rust time from the last Rust time in each
pair and uses the same ranks. These descriptive ranges make no assumption
of independent samples on the shared host. The final column counts the
pairs where K finished first.

Section | K minus Rust | Rust repeat minus Rust | K faster
---|---:|---:|---:
Code beside | -204874 to -124876 | -121624 to 41916 | 20
Static spec | -250584 to 1449208 | -54625 to 11458 | 8
Digest | -5963958 to 26215875 | -6666 to 23913332 | 8
TypeScript search | -376750 to 643750 | -428333 to 250750 | 8
Table filter | -2495625 to -1292208 | -126000 to 504917 | 21
Walk 3 | -249876 to -64042 | -120999 to 1875 | 20
Walk 64 | -392667 to 946291 | -1936709 to -5250 | 13

[inferred] The table filter is the most consistent local win. The
64-document repeat itself shifts earlier, so the observed small
median improvement on that workload is particularly weak evidence.
Static checking and hashing merit a separate profile after the join.
Keep the byte validator and all fail-closed checks in place.

## First integration

[observed] The first integrated run recorded the same 116
Contract failures and the same isolated stack overflow in the stock
and partial adapter arms. All assigned cases and all 19 consumer tests
passed. The [handoff](REPORT.md) gives exact counts and excerpts.
The first stock run aborted the integration binary. Running the depth
case separately preserved that failure while allowing the other cases
to execute. An early log parser missed a failing should-panic test.
The final parser includes that suffix and reconciles each status total
against Cargo summaries. Both arms now report 116 instead of 115.

[inferred] Equal failure sets do not show equivalent errors, retention,
or work. The nine entry probes exercise generated bindings, and each
probe catches a matching answer returned without a native call. They
cannot establish use of the result at every caller. The missing live
producers and failing reference suite preclude rung 3.

## Second ownership pass

[observed] The unchanged check on 3214567e gave the same test counts
and failure sets. The media merge now receives typed arrays, with
a borrowed byte range per family name, source and sound. K owns
equality, multiplicity and first occurrence. A family keeps its
original face order and remains visible when its definition differs.
The first version used an allocation per comparison. The exhaustion
branch survived mutation, so the revised version compares occurrence
counts with constant scratch. This has quadratic cost per family pair.
The drop filter in Rust only moves the selected syntax values.
Partial coverage continues until the live syntax and scope join exists.

[inferred] For this pass compare the Rust section with the generated
K binding on preassembled inputs over 21 alternating pairs with Rust
repeats. Use duplicate families with reversed faces, module import
flags, table order, repeated cache hits and public-path replacement.
Report timing ranges and payload costs. Retain Rust in every case
until the full consumer path is comparable. No language change proposed.

[observed] For data.rs, K now borrows the package bytes, type and
value imports, shape and module rows and edits all module flags at
once. No edit precedes the last missing-name check. The generated
Rust comparison uses the unchanged load_package validation block
over constructed records. It compares both the first refusal and
the resulting flags. The provider still expands declaration groups
and owns the OXC syntax walk. Packed name ranges cost eight bytes
each plus their bytes and one flag per module.

[observed] The 50 dataset and locals source snapshots each give one
source and no graph errors when compiled as the sole entry. Ten have
code beside the app according to the manifest. The additional fixture
root compares digest, code eligibility, source and consultation counts
and preserves the source ID through the K walk. It assumes no authored
use or members edges and rejects such rows in the generator. Driver,
runtime and type diagnostics remain outside this replay.

[observed] The table adapter now passes unsorted directory basenames,
including non-UTF8 bytes. K selects JSON entries and returns their
stable order. Canonicalization follows selection. Each basename needs
two u32 offsets and up to one returned index in addition to its bytes.
The first sweep stalled after a mutation changed j-=1 to j-=0. The
run was stopped and the loop bounded by the number of earlier entries.

[observed] Static data now uses a K sorted index for canonical path
bytes. Only K allocates the next slot, inserts the key, and updates
the published lengths. Probe misses never allocate slots. Receipt of
a successful read precedes insertion. Two cursor words, 12 bytes per
key and a copy of its bytes replace the Rust HashMap in the adapter.
The caller supplies capacity and retains the Arc and display path in
issuance order. The syntax lease, live read policy and diagnostic
formatter remain Rust. Byte equality here requires canonical OS paths.

[observed] load.rs now delegates the declaration path substitution
to K. The first writer had a u32 output limit. Its guard survived
a flip on the boundary. The new writer accepts a u64 window start
and counts the complete output without allocating it. A 65536-byte
input and 65536-byte replacement produce a 4294967296-byte result.
The comparison checks its last byte through a two-byte window. Input
slices still have u32 lengths. The host lends initialized output
chunks and converts the completed UTF-8 to String. The public home
selection is still supplied by the origin provider.

## Second-pass samples

[observed] [Raw data](oracle/ownership_bench.csv) records ns for 10000
calls using preassembled inputs, with 21 paired measurements per row.
The last column shows the sixth, eleventh and sixteenth sorted paired
K minus Rust differences, in ns.

Work | Rust median | K median | Rust repeat | Paired differences
---|---:|---:|---:|---:
Two duplicate families and sounds | 195458 | 355625 | 200250 | 118166 / 187208 / 202292
Two module flags and a local type | 84583 | 418958 | 74958 | 284041 / 341708 / 360875
Six basenames, three retained | 1141000 | 273083 | 1265625 | -989917 / -869083 / -814917
Hit in four canonical keys | 197958 | 259750 | 216542 | -51292 / 61499 / 137708
Two public path replacements | 1335792 | 1889458 | 1389417 | 442582 / 586916 / 712167

[inferred] The raw-name filter and ordering beat the Rust Path
comparison on this input. Other sections lose at the median. The
ordered cache lookup interval includes zero. The K media loan costs
16 bytes per family, 16 per face and eight per sound plus bytes and
one selection byte per declaration. Rust receives short borrowed
names and fixed arrays in this comparison. The shipping Rust method
also clones strings. Neither direction of bias is ruled out. Rust
uses predecoded module strings and a Path map, K uses generated bindings
with packed storage. Full payload construction, allocation overhead,
filesystem, project-wide compiler cost and peak RSS remain open.
The repeated Rust sample can benefit from warmer data. These results
are section baselines. No integrated speed claim or recommendation
to switch the implementation follows.

## Integration of the five sections

[observed] All eleven modules built with 211 approvals and 121
residual checks. All 176 tests passed on four arms. Eleven million
generated section comparisons matched. The six unchanged mutation
samples and five new samples rejected 432 of 440 faults. The ledger
covers the remaining eight. No timeout remained in the final samples.
The stock and thirteen-call runs each passed 2275 Contract tests and
19 dependent tests. Each had the same 116 failures, two ignores and
one isolated abort. The assigned sixteen tests passed on each side.

[observed] The check enumerates the installed generated binding calls
and pins their five enclosing source files, normalizing only the
archive ID comment. Each probe first checks an actual native receipt
and a result, then checks that changing only the binding result reaches
the probe. Thirteen separate faulty builds each dropped one call or
discarded its result. All thirteen omissions and thirteen substitutions
were detected. This is independent of the Rust suite comparison.

[inferred] These controls detect edits at the pinned call sites.
Re-recording the fingerprints without inspecting the callers could
conceal a dropped result. They give no path coverage guarantee.
Live syntax, package, design and driver dependencies in NOTES remain
unresolved. In particular, the first binding adapter still rendered
the selected missing name in Rust.

## Missing-import text

[observed] The binding operation now writes a missing type or value
diagnostic in K. The typed import comparison and the diagnostic use
the same byte range. On refusal, K writes only the requested window,
reports the full size and leaves module flags unchanged. On success
it commits the flags without allocating a message. Rust supplies the
existing package description, converts the UTF-8 and attaches the
diagnostic ID and span. It no longer selects the name or formats the
refusal. Aggregate input limits remain.

[observed] The reduced oracle compared 4096 cases with the extracted
Rust validation and formatter. Short windows check each offset, the
closing backtick and unmodified bytes beyond the window. Native,
sanitizer, Pilot and Wasm passed. The new sweep refused 40 of 40
mutations on the first stage. The scratch harness initially lacked
the survivor ledger after kmutate completed. I checked the raw table
and log, verified the staged files, restored the ledger and validated
the sample with the normal retention and comparison functions.

[observed] The [repeat](oracle/ownership_bench_diagnostics.csv) uses
the revised interface. For the successful binding case the medians
over 21 pairs were 58667 ns Rust, 496875 ns K and 58250 ns Rust
repeat per 10000 calls. The sixth, eleventh and sixteenth sorted
paired differences were 387625, 432292 and 562208 ns. The empty
diagnostic loan needs no payload on success. A refusal adds a UTF-8
buffer of the exact size reported by K and another call per window.

[inferred] Ordering remained faster across both samples. The cache
hit changed sign, from a paired median loss of 61499 ns to a gain
of 46875 ns. Media, bindings and rewriting remained slower. Neither
repeat measures the cost of an integrated application or demonstrates
parity. Retain Rust.

[observed] On the final full run, 217 of 352 sites were approved
and 135 retained checks. The binding module accounted for 25 of 44,
up from 19 of 24 before adding the writer. All 176 tests and eleven
million section comparisons matched, including one million binding
inputs against the pinned Rust formatter. The full check reused ten
matching samples. The isolated diagnostic workspace normalized its
output directory with the CLI prefix instead of the work prefix.
This changed the recorded command hash, so the full check sampled
bindings again. All 40 were refused. Count that file once. The two Cargo arms retained identical
failed names, the isolated abort and all 19 dependent passes. The
[report](REPORT.md) records the separate repository gate timeout.
