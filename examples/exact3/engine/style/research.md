# Style reader findings

## Current audit

See the [response](AUDIT-RESPONSE.md) for the regression cases, the
[ledger](coverage.csv) for ownership and [evidence](evidence.json) for
the current results. The full check tests each directed fault with
the native suite and development Wasm. It records a binding only after
a successful native return and reruns the relevant executable with that
binding disabled. No integration claim extends to unobserved paths.

The two joins use base snapshot 007. They preserve the vendored bytes
and convert two-space levels to tabs while joining. Native record imports
alone cannot replace these joins because the code uses private helpers
and records whose fields are views or nested records.

The JSON tape remains the strict Value reader. The shared pull reader
supplies serde-compatible numeric conversion and the base decimal writer
formats typed refusals. Kernel style contributes its Debug table and
writer with num support. The check regenerates the data using the
pinned rustc and independently compares each scalar in a range refusal.
Decoded map keys determine the first invalid field. Positions in an
array instead follow the original sequence. Contract views, snapshots,
eval_at, Plan decoding and public serde_json and style API projections
are Rust work. The compact vectors supplement the mounted traces and
large integrated tests. No diagnostic comparison uses string prefixes
in place of complete expected messages.

## Second audit pass (2026-12-15)

[observed] The vendored style API reader was an older copy of
engine/style/api (R13). After the refresh the shared reader no longer
caps depth, so es_parse applies serde_json Value's rules itself: finite
numbers, no lone surrogate, and at most 127 nested containers. The K
this session started from passes all 259 current tests. The old copy's
cap enforced the same limit, so results did not change.

[observed] The first kmutate sweep left 21 survivors over seven files.
They were unasserted loan limits, two missing competing-field messages,
u32 boundaries, an unreachable node-number path and the CSS default of
an unmapped trace. Each now has a test or vector, or a line in
mutation-survivors.tsv. The final table.lsrk sweep refused 60 of 60.

[observed] Generated comparisons now use 32 atoms. These include
out-of-range numbers, surrogates, 30-digit integers and nesting from 125
to 130. There were 1,700,000 installs and property comparisons and at
least 1,059,139 of every other stream, with no differences.

[observed] The host needs the same macOS 27 toolchain workaround as the
carrier: Apple clang for ASan and Xcode's ld behind `ld64.lld`.

[inferred] Update 6 could move omitted.rs's backing Vecs and seed_scan
flag into a K arena. Rust would then only project OmittedReader, and the
row could become complete. That was not attempted in this pass.
eval_at, Plan::decode and the serde_json Value views come from other
crates and stay Rust.

[observed] Timing under 335a4d45 ([oracle/timing-335a4d45.txt](oracle/timing-335a4d45.txt)).
There were nine alternating pairs of 50,000 style_property hits.
Medians were 7.54 ms for Rust and 110.78 ms for linked K. The paired
K/Rust ratio had a median of 15.3, with a range of 7.2 to 19.4.
Combined peak RSS was 2,211,840 bytes. The host was shared, with a
load average of 28 to 68, so the absolute times are noisy. K stays
far slower, as in the 2f0700f0 baseline (3.95 ms against 62.29 ms).
Rust stays in place.

Weak evidence: Linux x86-64 is untested. The timing has no quiet-host
control.

## Third audit pass (2026-12-15, compiler 3214567e)

[observed] The per-binding control (skip a binding, see the binary fail)
missed adapter sites whose K answer no run depended on. The first probe
run stopped at es_binding@lib.rs:298, which no run exercised beyond
completing the call. A token-table witness was added. The second run
reports every survivor at once and named five sites: es_binding,
es_context, es_order, es_program_error and es_walk. The mounted example
reached them, but only its exit code was checked. Comparing the
examples' stdout with Rust's left only es_context@lib.rs:231, which
needed the dark colour-scheme trace. Lesson: a call that completes is
not a call whose answer is used. The probe tests the answer.

[observed] One site, es_key@lib.rs:275, is refused only by a 600 s
timeout. The adapter loops while es_key yields a link, so a constant
answer never ends. A cap at the table's row count would turn the hang
into an error. It was not added, because Rust's loop has no such cap
either.

[observed] Three vendored copies had drifted from live sources that no
check compared: schema/rom.lsrk (escaping only, same bytes),
schema/common.lsrk (refactor plus a test) and plan/decode.lsrk (keeps
the cause's position). The refresh changed no style answer: 260 of 260
tests pass, one of them the vendored test.

[observed] Merging port/exact3 at 9103dc16 brought a fix to the shared
JSON reader that changes style answers: `"\u+041"` was accepted as `A`,
but serde_json refuses it. Four new Rust-recorded vectors fail on the old
copy and pass on the refreshed one. The 1.7M generated payloads of the
second pass never drew a `\u+` escape, and the generator now does. A
generator draws from the atoms it was given. It is not a substitute for
knowing the reference's grammar edge cases.

[observed] Lean on 3214567e: 1,488 approved and 869 residual, against
1,478 and 871 at 335a4d45. The new vendored sc_fits accounts for the
added sites.

[observed] Performance debt (audit F3). Row lookup is a linear scan per
key, so looking up every row of a table is quadratic in K and n log n in
Rust: 138 s against 14.6 ms at 64,000 rows (auditor's probe). A sorted
key index built once by es_install would make each lookup logarithmic.
That belongs to the separate optimization pass. The answers are the same.

[inferred] Update 7 does not change the named Rust remainders
(eval_at, Plan::decode, serde_json Value views, contract locations).
They come from other crates.

[observed] Timing under 3214567e ([oracle/timing-3214567e.txt](oracle/timing-3214567e.txt)):
nine alternating pairs of 50,000 style_property hits. Medians were
6.31 ms for Rust and 94.01 ms for K. The paired K/Rust ratio had a median
of 13.3, with a range of 9.6 to 21.0, and peak RSS was 2,228,224 bytes.
Load averages ran from 82 to 117, so the times are noisy. K was slower in
every pair, so Rust stays in place.

## Earlier experiments

The remaining sections are the historical measurements and failures
through compiler 2f0700f0. Their pins, pass counts, dependency choices,
coverage and compiler limitations describe those runs only.

### Outcomes and misses

The [evidence](evidence.json) records 172 replay tests. These include
131 generated from Rust, 39 private K tests and two tests from the
schema dependency. All ran on optimized native, ASan/UBSan, Pilot and
Wasm. Lean approved 1,233 sites and left 772 residual sites on each
target. Residual checks remain in the build.

A temporary workspace replaces all four style modules, keeps the seven
original tests, runs the five exact-engine-origin-development tests and
adds five unchanged session style_origins tests. A separate program
serializes six complete mounted traces for both implementations. These
cover a shared condition, folded state and theme mode across two
revisions. The two streams matched byte for byte. Large omissions are
exercised by the original size and deliberate scan tests up to 512
nodes or dials. Pilot gets compact compiler records, since repeated
whole-slice copies and the step budget make the largest workspace
fixture impractical there. The Rust vectors cover verdicts and visits
for corrupt records. They do not compare every diagnostic string.

The first three-arm replay of the larger batch returned 39/40. The
failure was test_es_property_3 on the misspelling opac. Inserting a
closer name displaced the first of two tied names behind the second.
Shifting the suffix on insertion restored lexical order. Seeded edits
now catch that tie, extra visits, guard disagreement, malformed range
bounds, altered bytecode decoding and incorrect acknowledgement of
read requests. No exhaustive malformed-JSON or allocation-failure
claim follows from those edits.

### Representation and dependencies

The immutable tape carries canonical token spans. Installation splits
the catalogue, checks the digest and stores each accepted omission in
25 cells with a separate key and deferred status. The private adapter
uses an empty JSON object to retain the Rust test's seed_scan switch.
Normal lookups use K. The selection continuation sends code offsets to
the engine and requests input reads only after a boolean completion.
An ancestor request advances the walk without recursive K. The file
comparison for selected token links decodes escapes before comparing
positions.

Base snapshot 002 supplies UTF-8, integer and float conversion, JSON
and SHA. The JSON tape and style writers are unchanged copies from
engine/style/api. The plan lane supplies types, reader, entry, layout
and instruction decoder. The committed layout replaces the initial
projection. The merge at dfdea9343 supplied the schema ROM and rows.
The style copy uses the upstream K data directly. Property rejection
folds both the user's spelling and the schema spelling. Applying the
previous one-sided fold to mixed-case testId produced 89/90 passes
with test_es_property_2 failing on all three arms. The corrected
version passes that case and compares the entire Rust message.

The adapter lends storage and projects K output into public types.
Selection snapshots and eval_at are external requests. The K continuation
chooses program spans, guard evaluations and input descriptors and
owns all winner decisions. Omitted records live in K's numeric index.
The Rust value map sorts text keys before numeric insertion, so a key
such as "01" loses to "1" in either encoding order. K checks prior
spellings only for duplicate numeric keys. Four Rust-derived cases cover
leading zero, plus sign and repeated keys. Lookup costs are unaffected.

The public table still exposes borrowed serde_json views, a contract
location catalogue and a decoded Plan. Trace input still requires a
Rust engine snapshot, mapped compilation and row_json. Mode lookup,
site order, context, ancestor requests and error text run in K. The
tests cover missing and unknown fields, invalid coordinates, wrong
array lengths and typed refusals. Simultaneous malformed fields and
noncanonical numeric spellings are less well tested. The checks do
not establish full equivalence for arbitrary bundles.

The generator initially reported "Lean certify gate failed on gen
(41 residual site(s))" in a probe missing base text. Supplying that
dependency fixed plan_utf8 and plan_reader_str. The first native test
failed with "ld64.lld: error: undefined symbol: printf". Removing
-fuse-ld=lld via CCC_OVERRIDE_OPTIONS for Laser commands alone fixed
the macOS SDK link. The first offline Cargo attempt failed with
"can't checkout from 'https://github.com/expo/ibex3': you are in the
offline mode (--offline)". One locked fetch populated the cache.
Subsequent oracle and integration runs used offline locked Cargo.

### Compiler and mutation audit

The initial 378c10b8 join had 446 unique declarations. The eight
eq_at needles are literals. The ROM contains text matching f32, with
no f32 arithmetic in the style implementation. No Slice[i64] or
arena_new is used. The largest fixed local is 640 bytes. The replay
uses a 1 MiB Wasm stack. The compiler rejected a tape lookup as a
range bound with "style.function 184 failed Lean cutpoint check" and
also reported its callers. Binding both offsets first cleared the
failure. Wasm replay initially reported "1383/2140 sites Lean-certified"
on a range projection loop. Writing out the three inputs fixed it.

Run kmutate FILE.lsrk --root . --run 'python3 oracle/mutate.py' from
the crate with TMPDIR set to writable scratch. Each copy joins its
own order, tests and committed vectors. Seven files at the default
seed yielded 280 trials, 204 initially refused and 76 survivors.
None timed out. [Original reports](oracle/km) retain discovery-time
line numbers. [Equivalent edits](mutation-survivors.tsv) account for
three. All other survivors led to tests. One recheck still accepted
removing the range-capacity guard. A two-record input now also tests
that the short output stays unmodified. The three repeated-operator
edits from the [original recheck](oracle/km/recheck.txt) are now in
the same 107-entry mutation list. Each uses enough context to select
the correct occurrence in the join. These trials overlap the discovery
runs and give no exhaustive mutation score.

### Baseline

The [nine alternating pairs](oracle/timing.txt) cover 50,000
valid style_property hits. Median elapsed time was 4.41 ms for Rust and
78.60 ms for K. Checksums matched. Combined peak RSS
was 2,195,456 bytes in macOS time -l. Both implementations ran
in one process, so the measurement cannot separate per-arm memory.

The repeat above ran after repository checks completed. A first run
[overlapping repository checks](oracle/timing-shared.txt) measured
6.30 ms Rust and 122.63 ms K. The shared machine showed noticeable
variance. Schema lookup now walks the full vendored schema rows.
The measurements establish a regression on this workload and do not
separate schema traversal from FFI or validation cost.


### Independent rerun preparation

The audited checkout uses the unchanged base/narrow.lsrk from the
merge at 0aeed45e1. base_extent checks the wide count and the capacity
after multiplication and addition. The replay exercises zero, u32::MAX
and the first unrepresentable values without allocating gigabytes.
Direct comparisons cover light and dark token results, a missing row,
a tuple index above u32, supplied corrupt sites and the four possible
outcomes near usize::MAX for a successful omitted lookup. Separate K
checks distinguish the first visit, test-only scan, final pair, wrapping
mode and invalid winner before guard-count errors.

The pinned baseline passed with 164 tests on each arm. A clean Git
archive at 5801c643d then ran 167 per arm, 105 directed edits and all
17 Rust tests. It observed 25 distinct native entry points over the Rust
suite, six mounted traces and the linked vector generator. Internal
calls include es_origin to es_trace and es_overlay, es_counted to
es_omitted, es_select to es_resolve and es_code, es_value to es_suffix,
and es_walk to es_reads. The diagnostics es_ranges_error and
es_selection_error have K tests only.

The second [discovery pass](oracle/km/audit) used the seven files at
47f64fcd2 with `kmutate FILE.lsrk --root . --run 'python3 oracle/mutate.py --wasm'`.
It rebuilt each copy with Lean for development Wasm and ran the local
tests and vectors in Node. Of 280 edits, 274 were refused, none timed
out, and four are [equivalent](mutation-survivors.tsv). The other two
exposed a gap in the sort and a missing cursor assertion. The new
three-name sort and derive-resumption test is paired with both edits
in the directed native check. A test helper initially collided with
es_message. Giving it the distinct name es_guard_message fixed the join.

### Compiler refresh

The compiler moved from 378c10b8 to 2f0700f0 while the final directed
checks were running. The driver rejected the changed checkout before
publishing a mixed result. The remaining carrier run was stopped.
The rerun uses a single Wasm linker argument for the 1 MiB stack.
The earlier kmutate reports are from 378c10b8. Live checks on the new
compiler include the directed regressions, generated comparisons and
a negative control for each binding reached by the linked vectors.
The generated cases reuse grammar components and boundary values.
Counts measure comparisons, including repeated inputs.

Seed 0x52ae83c6 drives 1,100,000 property comparisons and table
installations against the original Rust library. The input builder
uses a real development catalogue, fresh payloads and authenticated
bytes. It varies nested rows, missing fields, corrupt digests, invalid
UTF-8, control bytes, malformed keys and deferred refusals. There were
1,022,654 successful installations with comparisons of row lookup,
token selection, refusal text and visit counts. This samples the table
grammar and schema spellings. Arbitrary evaluator programs and scene
graphs remain outside the generated sweep.

The final source archive at 060e89019 used 453 unique K declarations.
Both clean checks left all 172 files in the two crate directories
unchanged, including modification times. The linked vector example
refused 17 individual early returns. The comparison and integration
runs were on macOS arm64. Linux x86-64 remains untested.

The 2f0700f0 rerun for style measured medians of 3.95 ms in Rust and 62.29 ms with K. Combined peak RSS was 2,211,840 bytes. The [nine pairs](oracle/timing-audit.txt) had matching checksums. These are shared-host microbenchmarks.
