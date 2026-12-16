# Source emission and pagination

| | |
|---|---|
| Type | Research, local extension of LLP 0042 |
| Status | Draft |
| Systems | Laser K, Exact3 static web |
| Author | Codex, sources group |
| Date | 2026-12-15 |

## Decision and experiment

Keep shipping Rust. The question for this trial is whether a K writer can
preserve exact source requests, decoding, turn recovery and pagination while
the Rust publisher owns a plan. The evidence is [the replay and integration
log](evidence.json), [paired samples](baseline.json) and [coverage](coverage.csv).
Only the two assigned production files and seven assigned test files are in
scope. The lane brief bars agents and reviewers. Astra 6.3, Fable and Neon
seats remain open. All conclusions here are the author's.

## What moved

[Observed] Carrier admission and its error take one tag and a borrowed
destination. The early oracle extracted the Rust function and enum.
A later Cargo harness compiled a test child alongside the original source
owner. It captured 37 distinct fixture cases, including 15 recovery turns,
11 requests, six decoders, two helper choices, two pointer selections and
one scalar gate template. A fixed linear congruential sequence starting
at 0x8134792e varies late, reuse and missing-hook inputs. The eight tags
and 56 isolated page cases include exact error bytes. Whole-crate linkage
exercises the real route and publication owners in the assigned tests.
Only the 101 serialized vectors run on every K execution arm. The live
Cargo inputs run through the native ABI. They are a larger, separate sample.

[Observed] Validation and escaping use the unchanged base 006 snapshots
and web_resource_quote with web_escape_inline_script from the resource
and sanitize groups. The first trial used a local reverse splice. After
the provider landed we switched to bounded chunks, each with a 1,024-byte
scratch array and an equally sized output array. Cut points preserve UTF-8
and keep the three bytes ending an HTML comment together. The tests put
the boundary on each side of the second dash, in a three-byte scalar and
just before an escaped open angle bracket. The resource owner's turn
query, transaction probe and slot selection also run in K. The Rust
adapter borrows that group's existing lazy query driver.
The bytecode reader and page projector use unchanged files from the plan
port. oracle/plan.py selects a private declaration closure for a second
library. The web join needs neither a second plan definition nor a Rust
transcription of the browser scripts.

[Observed] Source writers keep a private byte prefix. The adapter retries
capacity failures with larger storage. Intermediate edits can exceed final
length. A refusal publishes no draft. Decode records list-bound usage in
a separate mark. A trap aborts the job. No live handle, deferred request
or suspended borrow remains. The decoder uses 65 frames, the encoder 66
including a virtual argument record. The type queue marks nodes on entry.
Repeated minimum selection takes quadratic comparisons for wide records.
Projection sorting compares the rendered JavaScript, so field 10 precedes
field 2 in the unbounded case. Rewriting viewport references validates
all operand addresses and mappings before the first edit.

[Observed] The wire, member and page calls use completion tags. Each
request advances only on a successful result. The K steps preserve which
expression sees the first failure. The enclosing plan supplies borrowed
columns, and the host applies the approved update. K also owns the
name lookup, arg admission, observer classification, position compaction
and serialization. The Rust side still walks the enclosing plan to pack
rows, calls the requested sibling owners and grows caller storage. It
unpacks status values and the resulting map into the types of the caller.

[Observed] The dependency bridge uses core-plan cp_orders mode 2 for
resource order. The first four words per vertex are followed by the edge
pool, which grows by retry. pa_placeholder reads a snapshot with field
strings, type and field columns, the declared bytes and the current row.
The web writer maps its normalized prefix to the same preorder tags as
a live value. K retains separate tags for option absence and unit.
The port copies plan analysis, core-plan and core-eval files unchanged.
The dependency build selects only transitively called declarations,
exports the private operations needed here and keeps the two base text
operations local to avoid duplicate ABI symbols. It checks the originals
byte for byte before compilation.

[Observed] Ten seeded differential streams use a common xorshift state
starting at 0x14900190. Each stream runs one million comparisons in
[the generated harness](oracle/generated.rs). They cover bytecode,
URL and header templates, raw template bytes, pointer selection, family
edits, page wiring, requests, placeholders and reply decoder generation.
Generated rows stand in for read-only plan accessors. Original Rust
bodies and the selected plan and JSON libraries supply the answers.
Examples include every opcode byte, invalid UTF-8, truncated lengths,
nested options, depth 63 through 65, non-finite wire numbers, missing
hooks, duplicate names and header case. Non-finite instruction values
compare by NaN class or exact bits. The reply trial also compares the
list-limit side effect on failure and record detection on the same
million shapes. Error string comparisons use the pinned replace_once
and replace_section functions and literal diagnostics checked against
the pinned modules. Each diagnostic also runs with one byte too little
output space. Missing and competing hooks test which failure wins.

[Observed] The group has 1,690 lines of production K across
19 top-level files. The excluded adapter has 1,310 Rust lines and
24 Python lines. The rest of oracle has 1,037 Rust, 747 Python,
41 JavaScript and 404 K lines. These counts exclude vendor files,
data and generated bindings.

## Misses and friction

[Observed] The initial seed-19 sample accepted seven changes. A reversed
section ending at byte zero, an out-of-range child, an empty body, an
unknown diagnostic, the keyed origin, a duplicate projection and keyed
failure logging now have tests. All seven original samples failed on
rerun. Of 15 units, two contain only constants. The original facts sample
changed a range token. After the bytecode work a new facts sample
disabled the sole gate on an otherwise fixed view. A new test observes
the transition from no gates to one. This sample also failed on rerun.
The next run found two further holes. A section at offset zero
and a missing route-head loop now have separate witnesses. Changing
the router or page guard in keyed to a conjunction also survived. The new witness checks all 64 flag combinations against an
empty argument list, a dependency and an immutable state read. The
[last sample per unit](oracle/seed19.tsv) retains the concrete edits.
These are deterministic samples, with no claim of exhaustive predicate
coverage. Two script-only files have no sites to mutate.

[Observed] Generated decoder case 16 reached an option containing a
bounded list of nested options. The Rust child failed before the list
limit was applied. K previously set the helper flag on entering the list.
It now sets the flag when leaving a successfully decoded item. A separate
K case checks a failed item and a successful one. This result matters
even though the public error text agreed. The byte-comparison audit
replaced dynamic needles with a length guard and byte loop. Unequal
suffixes, a short tail, a nonzero match and the empty end now have
explicit cases.

[Observed] Separate edit markers are needed for two mutable slices.
A nested missing-brace scan failed Lean's cutpoint check. Moving the scan
into web_sources_close restored verification and preserved the failure
path. Constants in the join must remain private. Duplicate definitions and
unused imports were caught during assembly. Frozen WebSpan imports worked.
See [evidence](evidence.json) for the approved and residual
counts of each library. Runtime checks remain enabled.

[Inferred] An explicit stack gives useful path rollback and bounded depth
at the cost of a larger state description than recursive Rust. The current
forms suffice. A library scan helper and a shared read-only plan view are
worth trying before a language change. No new syntax or language sub-RFC
is proposed.

## Baseline and uncertainty

[Observed] Two isolated workloads use rustc -O and release native K on
the same machine. Carrier rotates through all eight tags 800,000 times.
The second workload alternates the two page helpers 1,000 times and
returns owned UTF-8 strings. Each checks the answers before timing and
checks the batch total. The carrier order alternates. The page order rotates
through the shipping formatter, K, a second shipping run and a clone
of cached Rust output. The cached variant makes preassembly available
to both languages. The table gives medians of 11 batches and the second
through tenth ordered paired differences in nanoseconds. This is a
descriptive range on a shared host.

| Batch | Rust | K | Median K minus Rust | Paired range |
|---|---:|---:|---:|---:|
| Carrier | 324,417 | 702,208 | +377,791 | −1,330,458 to +21,703,125 |
| Page helpers, shipping | 2,228,166 | 671,916 | −1,502,375 | −2,091,084 to −938,292 |
| Page helpers, cached | 199,875 | 671,916 | +418,500 | +263,042 to +673,000 |

[Observed] The second shipping Rust median was 2,342,916 ns. Its paired
range against the first run was −136,583 to +1,138,709 ns. The slowest
K carrier batch took 36,194,166 ns. The raw samples retain all outliers.
The carrier interval crosses zero and gives no evidence of parity.
Neither carrier path allocates on the heap. The K page benchmark reserves 12,288 bytes in
the caller and transfers that buffer. Rust result capacities for the two modes were
7,976 and 8,952 bytes. The cached control keeps one extra copy of each
string. Formatting temporaries, ABI columns, zeroed buffers, retries and
result copies add costs. The viewport pass uses one transient mark byte
per byte of code. Peak process memory and whole-publication costs are
unresolved.

[Inferred] The shipping comparison rewards preassembly. The cached
control reversed that result. Measure an integrated publisher separately,
with borrowed plan tables, repeated calls batched across the ABI, and
allocation and validation time included. Retain the shipping implementation
until every primary workload has credible parity.

## Integrated result

[Observed] The clean archive of 989e8319b retained all 51,402
files with the same content digest after the run on macOS arm64. The
Rust-free build passed with RUST_TREE unset. Linux x86-64 remains
untested. The final check passed 169 cases on native O3, native
ASan/UBSan and Pilot. Node ran 64 Wasm cases. All 32 explicit faults
were refused. With both assigned Rust modules bypassed the linked run
passed 41 source library cases and 44 integration cases, including the
normally ignored ones. The painted browser test and 40 SDUI server
tests passed. A separate limits test ran under both implementations.
The invalid slot and resource type cases now panic through a K refusal.
An absent router used to compare equal to a forged maximum slot ID.
The record walk used to discard a malformed root and keep scanning.

[Observed] The five linked commands recorded [1, 3, 1, 2, 1] processes
reaching K. They reached 75 public source functions through the ABI.
The differential driver added direct observations of expand and
has_record, bringing the total to 77. The stock library passed its
assertions and failed the K gate. Per-test branch coverage remains unknown.
SDUI tests can return before
optional browser steps when the checkout has no node_modules directory.
The painted test explicitly exercised the browser using cached Playwright
1.65.1 and the installed headless shell. The package manifest asks for
1.65.2. No dependency was installed.

[Observed] Broader probes remain red. The routes suite passed 84, failed
seven and ignored 21. A stock replay with a scratch target directory
resolved the two missing-directory errors and reproduced the five record,
keyboard and line-limit failures. The full painted package passed 54 and
failed one CPU pixel expectation because hidden already matched at both
scales. No expected results were changed. A partial lead join assembled
84 files but failed Lean cutpoints in four sibling functions. See
[NOTES.md](NOTES.md). The normal integration path uses only the verified
resource and sanitize declarations and the private dependency closure.
The rest of the web crate has separate owners.

## Refresh on compiler 3214567e

[Observed] The first K-only run after Update 7 stopped with LSR0102 for
web_escape_inline_script_part. The sanitize owner had split its script
escaper into a streaming part. The group copies peer definitions by
name, so it now also takes that function, web_sanitize_cut and
WEB_SANITIZE_PART. Two linked runs then failed to compile the spliced
resources probe: first on the peer's observe_call tracer, then, after
the merge at 76ceafaef9, on crate::resource_closure, the peer's own
installed K closure. The bridge stubs the tracer and maps the closure
back to the pinned active functions it used before. Neither change
touches a source K file, a vector or a test.

[Observed] With that, the full check passed on macOS arm64 with
rustc 1.100.1. Lean approved 1,032 sites and left 279 residual checks
on each target, against 1,026 and 277 on 335a4d45. All 8 added sites
belong to the sanitize part writer now in the closure. No approval
fell. The dependency closure stayed at 203 and 253. The replay passed
169 cases on native O3, ASan/UBSan and Pilot. Node passed 64 Wasm
cases. All 32 explicit faults were refused. The vectors matched: 56 page,
8 carrier and 37 fixture rows. Ten generated streams ran 1,000,000
comparisons each. The linked suites passed [41, 44, 1, 40, 1] = 127,
with [1, 3, 1, 2, 1] processes reaching K. The stock library passed 41
and failed the K gate. All 77 public entries were observed. The browser
used cached Playwright 1.66.0. No source K changed, so the seeded
mutation sweep and the timing baseline were not rerun. The baseline
remains the 335a4d45 measurement.

[Inferred] Copying peer bodies by name breaks whenever an owner
refactors. The joined build avoids this. A group check that imports the
peer file and receives its private helpers would remove the copy.
