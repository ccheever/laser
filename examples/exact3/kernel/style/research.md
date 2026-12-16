# Style port study

## Current joined status

[observed] All 16 groups are in the build. The working aggregate
contains 15 complete paths, 57 partial paths and six replayed test
files with group rung 3 evidence. Two module facades have no claim.
The ledger total is 25,674 lines for the same 80 paths listed in
the brief. The 22-line discrepancy comes from final newline counts.
Use the [group ledger](coverage.csv) for current status. The
[checked evidence](evidence.json) below describes an earlier build.
The whole-crate rung 3 flag remains false.

[observed] The clean 292e5ee115 run compared 43,798 records across
5,808 root and 37,990 group records. It found an environment adapter
call mismatch and two independent group failures. After the root
adapter fix, a continuation against the same compiled K passed
153 style and 30 SVG tests in the overlay and matched all 16 group
vector sets. The tree comparison ran 1,114,112 queries on 4,352 trees.
Every one of 367 observed bindings failed or changed the answer when
skipped. Altering the storage result also failed for capture,
projection, inheritance, delta and relative transfer.

The first skip audit failed because a replacement string in
storage/oracle/overlay.py named ks_viewport_unit_basis. Only the
replacement ks_storage_basis was live. Scanning the installed style
and schema Rust sources and the generated output removed that stale
name and added five calls for edges, segments and titlebar fields.
The required and observed lists now agree. The continuation has no
standalone success claim for the full command. See [group decisions](LEAD-NOTES.md)
for the two remaining group failures.

## Integrated run at 463ab86fdb

[observed] A clean archive tested on compiler 3214567e and Rust
1.100.1 matched 41,244 fixed records. The 1,800 replay tests
passed on native O3, ASan and UBSan, Pilot and Node Wasm. On
each target Lean approved 7,194 checks and retained 3,074. The
layout client covered 142 records and 488 fields. The source
digest in [evidence](evidence.json) matches that revision’s K input,
the separate [benchmark](baseline.json) and the K-only build.

Each of the 15 directory checks ran its own focused test and
mutation set, totaling 1,471 tests and 1,037 refusals. The root
check detected another 235 seeded faults. The combined replay
reuses group vectors, so the two test counts overlap. Independently,
11 shared import checks passed, ten intended contract failures
were observed and 55 tests passed across ten linked modules.

Both the stock and integrated suites passed 153 exact-kernel-style
and 30 exact-svg-file tests. The generated schema matched all
211,712 bytes. The public tree session comparison matched 1,114,112
queries. All 317 required runtime calls were reached and skipping
any one failed its probe or changed its output. The relative
equality fault changed diff_cases. The copy, pixel and resolved
faults were detected by relative_cases. This run also supplies
the joined verification for environment/cells.lsrk.

[limitation] The evidence establishes the listed behaviors at
rung 3. The whole-crate flag remains false. The ledgers have
11 complete files (1,817 listed lines), 61 partial files
(22,769) and six replayed test files (1,100) at rung 3. Two
module-only files (10) remain untouched at rung 0. No code
credit is assigned to their declarations. Rust still supplies
typed payload owners, captures, host synchronization, exact
diagnostics on some errors, and some parsing and projection.
See [remaining dependencies](SEAMS.tsv), [requests](NEEDS.md)
and the individual ledgers. The two cross-crate requests are
indexed in [exports](EXPORTS.md). A local client passing does
not establish that a receiving crate has adopted a call.

[observed] The clean archive of d731e088e3 also passed. It
preceded the relative work and covered 41,000 records, 1,764
tests, 221 root mutations, the same 1,037 group mutations and
313 omitted bindings. The committed reports are from 463ab86fdb.

## Reference and scope

[observed] Exact3 fa6a2bcc lives outside a Git worktree in this lane.
The stock release run passed 147 unit tests, six grammar regressions and
30 exact-svg-file tests. The full workspace requested an uncached Ibex
Git checkout even with -p. The seven-package scratch workspace keeps
the original packages, release profile and locked registry versions.
No network operation was needed. The first archive failed with
`ar: illegal option -- D`. check.sh now selects the installed llvm-ar.
The first coordinator pin was dc92ac9b. Generated bindings also stamp
an internal laserc git ID. Keep both provenance values with the evidence.

## Side permutations

[observed] The first slice checks default, validation and readback for
690 inputs. The Rust harness enumerates 5^4 side choices and adds 64
seeded full-byte cases to the default. All three K builds agree.
Four source changes to the domain, opposition, parity and identity
each produced a test failure. Packed sides need one u32 and no heap.
One approved Lean site says nothing about the intended rotation group.
No unmodified Rust case calls the constructor directly. The list test
belongs to the next slice. Timing is reserved for the whole grammar.

## Dependencies

[observed] vendor/ contains production K from color, motion, num,
kernel/schema, svg-parse and base snapshot 002. No local copy diverges
from its provider. The first slice needs no dependency body.

## Fallback lists

[observed] The harness takes all the test's quoted inputs and canonical
forms, adds Unicode White_Space and invalid forms and 96 seeded lists.
The 126 cases and 690 permutation cases passed three arms. K parses into
one byte per attempt and validates each attempt again on output. Scratch
may be touched on refusal. Only a successful prefix is published. A
capacity probe checks the exact retry sizes, attempt order and malformed
transport bytes. The writer and parser hold scalar working state only.
Ten mutations were rejected. Native and Wasm each retained 15 checks
and approved 51. Three exported tests ran in Node.

[observed] The scratch overlay replaces the non-test prefix of
position_try.rs. It keeps bytes in an opaque Rust Vec for transport.
The const getter exposes the four checked bytes without a foreign call.
K owns ordering and validation. The stock and overlay runs each passed
153 style and 30 dependent tests. The dependent exercises the style crate,
but there is no evidence it parses flip lists. Its green result only guards
compatibility. The generated laserc banner identifies the current checkout
HEAD (0f5e6314 in this build), distinct from the compiler executable pin.

## Aspect ratios

[observed] All 136 vectors, including the crate's parse, round-trip and
grammar test inputs and seeded number pairs, matched in three arms and
Wasm. Nine further changes were caught. Rust supplies the public fields
to its callers. K owns the flags, parsing, resolution and CSS, using
unchanged num for CSS binary32 and shortest decimal text. Accepted finite
binary32 syntax also passes the original binary64 grammar check. Check
signed zero separately from a negative magnitude. Zero signals an absent
preferred ratio because the domain only includes positive finite results.
The tests include manually constructed signed zeros, infinities and NaN.
The combined build approved 338 sites and retained 168. With both files
replaced, the two unchanged suites passed again. The grammar regression
suite exercises this file's inputs, but its other five cases span pending
groups and the file gets no replay credit.

## Viewport and pixel lengths

[observed] For the public oracle the Rust relative parser supplies
viewport tag and payload. For the private pixel helper the harness
compiles the unchanged function from the pinned source beside the
oracle. No Rust input is needed to build K. Name and basis vectors
cover all ten wire ordinals, with and without a screen, mixed axis
order, NaNs, opposite signs of zero and infinity. The pixel path first
checks the binary64 value against the exact binary32 limit and then
narrows. The ratio path instead rounds its decimal directly to binary32.
The half-way decimal probes distinguish the two paths.

[observed] The mutation requiring at least two bytes before a unit
initially survived. The initial set contained negative one and ten,
and no accepted single-digit value. The actual failure was

```text
laser test length_suffix.lsrk --json returned 0
{"ok":true,"passed":1,"failed":0,"arms":["native-o3","native-asan-ubsan","pilot"],"elapsed_ms":2787.029}
```

Added zero and one for every viewport suffix and tested both signs
around the exact pixel limit. No cases removed. The revised set
rejects the mutation. Combined counts are 160 basis, 197 length, 136
ratio, 126 fallback and 690 permutation cases, with 32 mutations.

[observed] Importing KsBlockTactic from types.lsrk in the native
position_try graph saves a layout copy or join. Three native modules
build with 43 approved sites and 15 residual checks. The num port
uses record results. For those calls, three-arm replay and Wasm use
a scratch join with the original records. The joined library approved
352 sites and retained 181 on both targets. There were seven replay
tests in Node. ks_word and ks_trim_start are local byte matchers for
the two whitespace rules. No CSS or numeric behavior is delegated
to Rust. Scalar and lexical slice operations require no retained K
allocation.

## Integrated evidence and first baseline

[observed] With the three completed files and the private pixel helper
replaced, all 153 style and 30 SVG tests passed. The style suite called
the four adapters 93, 108, 63,153 and 38,405 times respectively (fallback,
ratio, viewport and pixel). The SVG suite called the last two 38 and one
times. No direct evidence of dependent fallback or ratio use.

[observed] The planned fallback benchmark at 1449d6f0 used the same
seven inputs, full string outputs, warmup, iteration count and drop
behavior on both builds. Each timed call uses black_box, including the
returned String. Every process matched the seven canonical results and
checksum. Nine rotating-order triples of 140,000 calls had medians
of 20.749 ms stock, 13.374 ms K overlay and 20.898 ms repeat stock.
The median paired time change was −35.55%, with the third and seventh
ordered changes −38.94% and −33.52%. Median maximum RSS was 2,342,912,
2,260,992 and 2,342,912 bytes respectively. [First raw pairs](oracle/first-baseline.json)
include whole-process peak memory, not allocation counts.

[inferred] The K overlay changes the representation from a nested list
of string references to packed bytes and changes allocation strategy.
That difference and the foreign call are part of the measured workload.
The fixed schedule, shared machine and short samples give weak timing
evidence. This is one section, with no tuned Rust or whole-system
comparison and no recommendation to replace shipping Rust.

[observed] On merging 4c2a6677 the motion provider also supplied
path, spring and uikit. Copied all three unchanged. Compared every
vendored file byte for byte against its provider. Base 002 remains
the latest numbered snapshot in that tree.

## Stderr requests

[observed] lib.lsrk takes no host pointer. It requests a lock, the
caller’s formatted chunks, writes, one line feed and release. A partial
write advances the cursor. Interruption repeats the remaining request.
Ordinary failure ends the chunk and skips the newline. Cancellation
takes the same release path after lock acquisition. The adapter borrows
the Rust std::fmt::Arguments at the boundary and calls its formatter on
request. Rust still executes arbitrary caller Display implementations
and system I/O. The pure K port consumes chunks without allocating an
intermediate String. This is a partial lib.rs port. The remaining root
exports depend on the unfinished style modules.

[observed] Five child processes capture the unmodified diagnostic’s
stderr, including an empty message, embedded newlines and multibyte
text. A closed Unix stream checks that a broken writer cannot abort the
process. K receives the same byte sequence and processes one-byte
completions, including a split scalar. Synthetic failure, cancellation
and interruption tests exercise request order. The latter traces do
not prove that the OS will interrupt writes at those exact offsets.

[observed] In the first diagnostic replay the integrated example
matched the Rust corpus, including the five stderr captures, and
survived the closed stream. All 1,314 inputs matched across the
three arms. Nine replay tests passed again in Wasm. All 40 seeded
changes produced mismatches. Native and Wasm Lean results each
approved 354 sites and retained 183. The release library Wasm
was 42,306 bytes. The K-only build also ran without either RUST_TREE
or LANE_ROOT. Keep lib.rs at partial rung 2 because this diagnostic
has a dedicated probe and the root module is still being assembled.

## Public formatting and handoff

[observed] Opaque attempt bytes changed the derived Rust Debug output.
K now writes the same compact and alternate nested lists, including
the empty form. The adapter forwards its formatting flag and retries
with the K-reported length. There are ten paired Debug vectors. Short
buffers, malformed attempts, invalid ratio flags and invalid viewport
ordinals also have direct K probes. The Rust test file inputs for
group 01 are in oracle/harvest.rs and oracle/vectors.txt. At b35eb3e2
the separate adapter comparison still included the Rust pixel helper
in both processes. The unmodified tests already called K at runtime.
The new adapter comparison uses the same pixel forwarder as the
integrated module. Only the reference executable includes the
original helper. Both suites must also reach their pinned test counts.

[observed] PLAN.md assigns all 80 files exactly once. The 91 files
in vendor/ match the providers byte for byte at the second merge.
The integration branch supplies the plan and part of group 01.
Implementations and adapters for groups 02–18 have not yet arrived
in this checkout. The root reexports and five other cases in the
grammar and recursion suite depend on them. The integrated library
therefore retains Rust outside the measured calls. No separate test
file is marked replayed. The other groups' coverage must come from
their own checks and from another combined run after assembly.

## Repeat baseline

[observed] The [repeat](oracle/second-baseline.json) used the same 7,000 warmup
and 140,000 timed calls per process with the final K formatting code.
All 27 processes agreed on the seven results and the checksum. Median
durations were 17.203 ms for stock, 11.415 ms for the K overlay and
16.314 ms for repeat stock. Median peak RSS was 2,342,912, 2,277,376
and 2,342,912 bytes in that order. The paired median change in time
was −34.13%. The range was −47.76% to +33.37%. K took longer in
one pair. The amount of variation between stock runs and the lack of
a whole-crate workload limit what can be inferred from this result.

## Lead checkpoint

[observed] The [combined check](evidence.json) matched 1,324 Rust
vectors. All 14 tests passed on optimized native, forced-check ASan
and UBSan, Pilot and Wasm in Node. All 56 seeded changes produced
mismatches. An exhaustive check of the private representation found
15 valid one-byte attempts and 241 refusals in each of CSS, compact
Debug and alternate Debug. The boundary tests also cover exact-size
writes, invalid packed sides, a cursor past the last byte and
cancellation before requesting the lock.

[observed] Native and Wasm each approved 377 sites and retained 184.
The standalone library Wasm measured 45,175 bytes. The three native
modules for fallbacks approved 66 sites and retained 16. Both stock
and integrated builds passed 153 style and 30 SVG tests. The separate
adapter run matched all vectors, including the 197 pixel calls and
five stderr captures, and survived a closed stream.

[observed] The 80 rows cover 25,696 listed Rust lines. At the highest
rung per file, three are complete at 3 (362 lines), one partial at
3 (1,088), one partial at 2 (67) and 75 untouched (24,179). No row
is at 1 or 4. The partial counts are file sizes. They give no estimate
of how many lines of those two files have been replaced.

## Shared import experiment

[observed] With compiler dc92ac9b the complete frozen types file works
as a native sibling. oracle/layouts.py stages it byte for byte and emits
a second module that constructs each of 125 records, reads all 424
fields and compares distinct values including a negative i32 and wide
u64s. A third module imports both KsSpan and the scalar check. Native
Lean approved 127 of 128 sites in the initial library probe. The three
test arms accepted the positive case and refused a changed KsSpan count.
A parent-relative import failed. Group builds can stage sibling files
and use native imports in tests. For record-valued calls and explicit
Wasm targets the standalone source is still required. Names and layouts
are unchanged. See the lane blocker report for the minimal programs.

## Combined checks and refreshed providers

[observed] After merging a4758abd, the existing combined run still
passed 56 mutation probes and 183 tests in each suite pair. The
updated num uses base_validate. The earlier local Unicode matcher now
calls base_scalar and base_whitespace from snapshot 003. The handoff
retains the ASCII matcher since the comparison is against a lowercase
literal in an unallocated byte window. The unchanged native provider
includes all Unicode casing tables. For the joined build select only
the functions used. A first edit failed with
`NameError: name 'base_text' is not defined`. After the path fix the
full provider version exited 137 during ratio mutations with an empty
log. The cause of the exit was not established. No test was removed.

[observed] Group checks run sequentially in a disposable copy under
CARGO_TARGET_DIR to preserve the writers' files. The combined build
assembles their production files in GROUPS.tsv order and rejects
duplicates and unbound style calls. Each group retains its own evidence
and coverage. No other writer had landed at a4758abd.

## Schema generator

[observed] The first storage port takes the original typed rows in
declaration order. The build adapter serializes field and codec names,
lengths and flags. K selects the validation rules, derives identifiers
and storage paths, orders guards, chooses ending versus ordinary
animation validation, emits the Rust method and formats errors. It
returns the required length on capacity refusal. The generated Rust
still executes the validation at runtime in the overlay. This claim
is limited to the generator in build/validate.rs.

[observed] The stock generator produced 51 cases, covering an empty
schema, all 256 pinned rows in sets of eight, sixteen combinations
of flags, and two unknown codecs. The latter exercise both short and
long UTF-8 diagnostic messages. Initial in-process capture exited 134
with `schema: unknown codec \`garbage\`` because the release profile
uses panic abort. The final harness captures the actual panic payload
in a subprocess and requires the designated panic hook exit code.
A staging experiment also exposed `UnboundLocalError: local variable
'provider' referenced before assignment`. The imported helper now has
a separate name. The first suite run then reported both

```text
error[E0425]: cannot find type `Schema` in this scope
error[E0601]: `main` function not found in crate `schema_input`
error: could not compile `exact-kernel-style` (example "schema_input") due to 2 previous errors
```

Cargo treated a shared include as a standalone executable. Give the
scratch file the .inc extension and use it in the generator example.
All unmodified test cases remain enabled.

[observed] The first integrated generator changed style/build.rs,
which exact-schema includes in the schema digest. The unchanged wire
snapshot correctly rejected the overlay.

```text
wire::codec::tests::wire_codec_bytes_and_schema_digest_move_as_one_snapshot
panicked at kernel/style/src/wire/codec.rs:746:9:
assertion `left == right` failed
  left: 14094615511497106746
 right: 6041662791703958465
test result: FAILED. 146 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

The full log is in scratch/validate-full2.log in the lead lane.
The revised scratch manifest runs k_build.rs and k_build/ instead.
The production build.rs and build/codec.rs remain inputs to the
unmodified schema hash. No expected bytes or digest were changed.
The build driver calls K during generation. A separate example calls
the same K adapter over all test rows and failure cases.

[observed] A first output locator assumed the older Cargo layout.
It failed with `ValueError: max() arg is an empty sequence` in a
fresh target. The check now takes the active OUT_DIR directly from
Cargo's build-script-executed message for exact-kernel-style.

[observed] The first retry restored the original source bytes and
their old mtimes. Cargo reused the old exact-schema output. The same
assertion failed again with the same values. In the disposable tree,
refresh the timestamp of kernel/schema/build.rs at staging time to
make Cargo recompute the digest. It now emits 0x53d84c4c883593c1.

[observed] The successful integration retry resumed after the 70
mutation checks and Wasm run with the same K artifact. Both suites
passed (153 and 30). All 51 generator cases and the original 1,324
cases matched. The two complete generated files matched byte for
byte, 211,712 bytes with SHA-256 beginning 9242c309f80051a0.

## Codec selection and shared row generators

[observed] At the second scheduled merge no new writer had landed.
The combined command passed 2,345 vectors, 62 replay tests on each
of the three native arms and Wasm, and 88 mutations. Lean approved
523 sites and left 221 checks on each target. The native import
probe passed and rejected its additional layout mutation. The stock
and integrated suites passed 153 style tests and 30 exact-svg-file
tests each. The entire generator output matched over 211,712 bytes.
The 1,021 generator inputs include 774 codec cases, 196 row code
cases and 51 validation cases. Rust still derives the typed Schema
from JSON, supplies defaults and emits the remaining declarations.
K chooses codec expressions, grid dispatch, storage paths, copy
and inherited-color clauses. Only the validation generator has
full-file credit in this group at this checkpoint.

## Typed defaults

[observed] All 302 new cases matched, including all 256 pinned rows,
30 captured Rust panics and 16 boundary values and role names. The
private input ABI borrows already-decoded JSON values. K chooses the
branch, checks bounds, formats the number, escapes Debug strings,
selects the color role, rejects invalid defaults and reports the
required size. oracle/debug_data.rs enumerates char::escape_debug
intervals for non-ASCII characters. They are committed as K constants
so the library needs no Rust source. ASCII escapes are handled in K.

[observed] The combined run passed 2,647 vectors, 82 tests per arm
and in Wasm, 106 seeded changes, 153 style and 30 dependent tests.
The generated file again matched in full. Lean approved 671 and
retained 241 on native. The codec path header remains in the Rust
driver. All codec methods now call K.

## Storage declarations

[observed] K now produces all of build/rare.rs and build/cold.rs.
The driver lends typed values and buffers. K rejects incompatible
storage flags, computes paths, fills the copy-on-write declarations
and orders the initializers. Fixed Rust syntax from the two modules
is in build_templates.lsrk. This claims the generator only. Rust
still executes the emitted code in the overlay.

[observed] The 45 storage vectors include 32 eight-row selections
covering all styles, an empty input, three subsections and nine
captured failures. All 2,692 vectors matched in 98 replay tests per
arm including Wasm. All 120 mutations were detected. Native Lean
approved 752 sites and left 266 residual checks. Both workspaces
passed 153 style and 30 dependent tests. All 211,712 bytes matched.

## Integration at e1c90be60

[observed] The coordinator's third merge has no group directory or
type request for this crate. All 131 vendored files matched providers
byte for byte, including base snapshot 004, the updated schema image,
motion schedules, color platform code and SVG helpers. The style entry
in SILENT-FINDINGS.md lists two false alarms and no live defects.

[observed] The compiler announcement and the launcher diverged. The
launcher still exported dc92ac9b. COMPILER.md update 2 and the local
compiler-next ref both identify 378c10b8. A probe comparing ab with
a borrowed cc via eq_at passed on all three arms. An undeclared
ks_missing produced LSR0102. The compiler executable SHA-256 starts
f7255f63706ab6f3, the same executable used for the storage checkpoint.
For reproducibility, resolve the latest announcement in the checkout
and record the executable hash, rustc --version and Exact3 environment
pin. The earlier evidence named the launcher's compiler revision.

## Main generator and row grouping

[observed] An integrated preflight of ks_generate reproduced all
211,712 bytes. The first combined run failed during mutation testing.
The driver_grid mutant moved the grid decode call to the next row.
The input batches placed both rows side by side. Neither emitted
other bytes between them, so the changed source was invisible.

```text
RuntimeError: $LASER test $CARGO_TARGET_DIR/ks-build/driver_grid.lsrk --json returned 0
{"ok":true,"passed":20,"failed":0,"arms":["native-o3","native-asan-ubsan","pilot"],"elapsed_ms":6285.680}
```

[observed] Retained this mutation and added one schema per grid
field, each containing only that row. The driver cases also cover
eight-row batches, an empty schema, a missing u8 keyword and ordinary
fields using tracks, placement and two integer codecs.

[observed] At ff3c572c6 the new vendor inputs were the motion
animation parser and the schema image and emitter. None of the
fifteen other style directories had landed. There were no type
requests. The revised platform-math rule requires no substitution
in the lead group. Its floating operations use the numeric provider,
IEEE arithmetic and comparisons, with no platform trig, powers or
other math-library calls.

[observed] The rerun matched 3,896 vectors in 162 tests per arm
and on Wasm, and rejected all 148 mutations. A second standalone
build during the check re-sourced the lane settings and lost its
explicit target override. This removed the scratch stock workspace.
The subsequent Cargo phase failed with the following output.

```text
cargo test --release --offline --locked --manifest-path $CARGO_TARGET_DIR/ks-build/stock/Cargo.toml --target-dir $CARGO_TARGET_DIR/stock -p exact-kernel-style -- --nocapture returned 101
error: manifest path `$CARGO_TARGET_DIR/ks-build/stock/Cargo.toml` does not exist
```

[observed] check.sh now preserves the supplied target when the
environment is already sourced. Repeated the standalone build into
a separate directory and verified both its Wasm file and the stock
Cargo manifest survived. The retry reharvests all inputs, checks
the joined SHA-256 and compares the entire replay module before
resuming the full Cargo stage.

[observed] Recovery passed all 153 style and 30 SVG tests in
each workspace. The unmodified style tests entered SafeArea::bits
nine times. The generated file again matched in full. Among 2,484
runtime comparisons are 285 safe-area cases and 872 error cases.
The latter cover all nine style-domain conversions, 86 decode
variants, 40 value errors, the nested motion tags, all style and
property IDs and their compact displays. The adapter does not
replace Rust's derived Debug, Clone, PartialEq or Eq implementations.
The standalone K names are constants from the pinned declarations.
No claim here covers the generated Rust row runtime.

[observed] The differential holds 1,412 generator vectors, including
44 full driver cases. The main writer uses the first occurrence of
each conversion for group order and compares conversion bytes before
joining the row arms. The complete code-generation result includes
the source path from build/codec.rs. The K storage writer, driver
and formatter each build without reading Rust source.

## Raw input and build operations

[observed] The integrated build now supplies the unmodified schema
bytes to ks_build_schema. The vendored schema image compiler supplies
offsets. build_shape checks the included Schema tables. build_input
validates style fields, packs numeric and text columns and invokes
ks_generate. build_host sequences four input registrations, the read,
generation, OUT_DIR lookup and write. The Rust shim performs requests
and transports their results. The ordinary output remains schema.rs.

[observed] The stock build entry ran with instrumented host functions.
One successful trace and four injected failures capture the sequence
through the failing operation, including the path or diagnostic label.
K-only tests also check cancellation, terminal transitions, invalid
inputs, short output buffers and the maximum u32 size. In the first
130 JSON cases, 107 inputs are invalid. The comparison requires a
refusal for those and compares the complete generated text otherwise.
The reader inherits the provider's depth limit of 64. It does not
recreate serde's error text, line and column or claim equivalence on
arbitrary malformed or deeply nested data. build.rs remains partial.

[observed] ./check.sh matched 4,031 vectors in 213 tests on native
O3, forced ASan and UBSan, Pilot and Wasm, and rejected 168 faults.
Lean approved 1,222 sites and kept 519 residuals on native64.
Wasm had 1,222 approved and 519 residuals. Stock and
integrated builds each passed 153 style and 30 SVG tests. The integrated
adapter matched 2,484 runtime cases and 1,542 generator cases. Both
outputs have 211,712 bytes and SHA-256
9242c309f80051a0e40a8e45a60e17dcf48aea67e5d2df7511eb065cf31cab29.
After the check wrote evidence with no failures, the outer interactive
shell reported `zsh:76: read-only variable: status` when saving its exit
code. The next invocation runs the script as the last command.

[observed] The merge of 95645d51d brought nine new motion engine
files. Copied them unchanged. The other 132 vendored files still
match. There were no style writer directories or requests. Compiler
update 2 still applies.

## Patch storage and selection

[observed] The first overlay replaces apply_patch, clear,
clear_authored, cleared_mask and copy_rows. In scratch, 170 mask
cases and 416 transfer cases agreed with the original methods. The
first set checks both masks and representative values. The second
includes a singleton selection for each of 256 IDs plus 160 cases
crossing both ends' rare and cold states. K decides whether a block
can remain absent, selects IDs and orders the assignments. The Rust
boundary retains typed fields and the original relative-value copier.
The overlay reuses K-emitted field assignments by ID and rewrites only
the compilation copy of schema.rs.

[observed] Adding a raw u8 row to the oracle without its required
metadata failed first with ``schema: style `u` default must be a number``
at build/codec.rs:88 and then with `schema: u8 rows need keywords` at
driver.inc:306. These were invalid positive fixtures. Added a numeric
default and keyword name to the valid row. The invalid keyword-type
case still expects a refusal. The first scratch replay of the column
boundary test also failed with ``expected binding name; found `out` ``
and then `LSR1003 aliasing conflict on image`. Use a named buffer
and a second private image for the next parse.

[observed] At the five-method checkpoint the combined check passed
4,624 vectors in 237 tests on the three arms and Wasm. All 184
seeded changes failed. The stock and adapted packages each passed 153
style and 30 SVG tests. The adapter matched 3,070 runtime cases and
1,549 generator cases and preserved the generated file byte for byte.

## Row blocks and changed_mask

[observed] The K block table ran six fixed schedules for each of
Ordinary, Rare and Cold. The 18 traces contain 864 edits. After each
edit the Rust harness reads two fields of each owner, records Arc
pointer equality across the owners and checks the strong counts.
K reads the same values and checks slot identity and reference counts.
The schedule includes release and reuse, self-assignment, the first
write, a write through an alias, negative zero and a fixed NaN word
copied without arithmetic. Private misuse tests cover invalid IDs,
inactive slots, overflow, full capacity and a refused detach.
The initial shared parameter spelling drew
`LSR1003 cannot .set(...) on read-only in Slice`. Repeated edit and
the slice type separately on each mutable parameter.

[observed] A further 800 changed_mask probes include all 16 combinations
of value presence and authorship on both styles, six comparisons of
relative units and factors and three payloads. Another 512 single-ID
probes reverse the direction of the comparison. K first asks which
relative values differ and then which payloads differ. It commits
the resulting mask. Relative and payload equality itself remains on
the Rust side in this adapter. The block table has separate rung 2
evidence. No claim here replaces the full storage of typed rows.

## Mutation audit

[observed] Ran kmutate on all 27 root K files with committed inputs
and a fresh unchanged-copy test in each invocation. Constant and type
files with no eligible fault have a zero in [the ledger](oracle/sweeps.tsv).
The tool seeded 852 changes. The first runs rejected 789, timed out on
six and accepted 57. Replaying the affected cases with extra witnesses
rejected 48 of those 57. See [equivalences](mutation-survivors.tsv)
for the remaining nine. All six timeouts are loop edits. The affected
code was the scalar skip in words (three edits), binary search in debug,
trailing whitespace in generated and bit iteration in transfer. They
are excluded from the refused total.

[observed] Follow-up inputs include mixed-case ASCII boundaries,
a naked length suffix, exponents, Debug escapes, invalid UTF-8, short
row headers and payloads, the last permitted column byte, the largest
schema version, an enum decoder argument with underscores, duplicate
keys, an invalid text weight, malformed leading arrays and an explicit
null image hint. A saturated reference count distinguishes sharing
an existing hold from acquiring another. The original block case
passed four tests. Removing the self-bind guard then passed three and
failed one. When reapplying operator changes we checked each possible
operator position on the line. A first scratch script also matched
the letters or inside color and keywords, emitting invalid identifiers.
Only operator tokens count. A repeated source line in the dimension
and enum branches also required using the reported line number.

## Combined builds at d45a2a5d3

[observed] No group directories or type requests had landed. Copied
the new motion engine and gesture files and refreshed both schema
files. All 165 vendored files matched their providers. The root
consumes text from base snapshot 005. The first join with the old
list of selected functions stopped with this diagnostic.

```text
ValueError: unresolved K calls base_flags
```

[observed] Snapshot 005 implements whitespace with a lookup in its
Unicode flags and pages. Include the whole text provider in the
combined source. The pinned Rust compiler also regenerates the
Debug escape ranges on each full run. The standalone K build has
no dependency on that Rust tool.

[observed] Focused mutation replays retain the complete implementation
and transitively used definitions in declaration order. Each group
first runs an unchanged control. The positive joined replay is still
the full module. The first attempt selected declarations using only
the positive side. The length_doubleRound fault changes num_css_f64
to num_css_f32. It failed to compile, leaving the JSON reader empty.

```text
json.decoder.JSONDecodeError: Expecting value: line 1 column 1 (char 0)
[LSR0102] unknown K function `num_css_f32`
```

[observed] Include the callees of every replacement too. A repeat
ran both length tests with the fault and reported one failed and one
passed on all three arms. A scratch filename with a hyphen had also
produced `error: expected ';' after top level declarator` in the
clang link. A byte constant alone reproduces it in rom-name.lsrk.
See the lane's BLOCKERS.md. Emit identifiers as file stems.

## Repeat measurement with base 005

[observed] `./check.sh bench` with compiler 378c10b8 and rustc 1.100.1
used the same joined production digest as the new check. The outputs
of the seven inputs and the checksum of 4,200,000 matched in each
of nine rotating triples. The workload remains 140,000 calls after
7,000 warmups for position-try fallback parsing, canonical writing
and drop. [Raw samples](oracle/storage-baseline.json) preserve the host, commands,
answers and each whole-process maximum RSS. [Earlier repeat](oracle/second-baseline.json)
preserves the measurement discussed above.

| Process | Median ms | Range ms | Median maximum RSS in bytes |
|---|---:|---:|---:|
| Stock | 46.128 | 33.158–106.713 | 2,392,064 |
| Integrated | 32.930 | 16.595–81.506 | 2,277,376 |
| Repeat stock | 39.963 | 27.334–48.054 | 2,392,064 |

[observed] The median paired change was −34.39%. The eighth pair
regressed by 73.26%. Repeat stock compared with stock had a median
paired change of −19.80%. A preliminary run before switching the text
provider had a −57.46% paired change and +24.67% for repeat stock.

[inferred] Shared-machine variability is large relative to the
differences of interest. This checks the measurement path and gives
a memory baseline. It does not establish a speedup for the port.

## Typed error operations

[observed] The Rust probe for hexadecimal options produced the following
diagnostics under the pinned compiler.

```text
error[E0658]: use of unstable library feature `formatting_options`
let options = f.options();
let value = options.get_debug_as_hex();
```

[observed] K emits a request for each primitive integer, so the
boundary can call std::fmt::Debug with the borrow of the actual
Formatter. Compact Display still writes decimal digits in K. Quoted
strings in the program cannot contain literal request bytes. A probe
including those three controls, a quote, escaped backslash and braces
verified the distinction. A long message exercises both buffer retries.
A first test literal ended with an unescaped backslash, producing
`error[E0765]: unterminated double quote string`. The corrected literal
keeps the backslash before trailing text.

[observed] The release build initially stopped at
`Lean certify gate failed on style (605 residual site(s)): function
227 failed Lean cutpoint check`. A loop over 0..<as_u32(count)
had passed laser check. The existing ks_append copies the same complete
byte slice with its own checked bound. Replacing the loop let Lean
certify the library. The scratch Rust overlay then matched all 955 cases
byte for byte. These cover 874 formatting cases and 81 pairs for
equality. Rust supplied the compact, alternate, lower hexadecimal and
alternate upper hexadecimal answers. K compared every byte using a
test-only primitive callback for the hexadecimal fields. The integrated
example invokes the real formatter. No Rust enum formatter or derived
equality body is used for these three types. Their typed carriers keep
the clone derives for plain values and static borrows.

[observed] A separate run of check.sh build without RUST_TREE,
LANE_ROOT or EXACT3_PIN produced a 327,968-byte static library and
310,930-byte Wasm file at the row-storage checkpoint. Its K source
matched the full run byte for byte. A disposable integration probe
with two synthetic groups selected the manifest and default sources
in dependency order. Both checks ran on copies. The join passed all
three test arms. Two negative probes reported
`duplicate K declaration KsSpan` and
`unresolved K calls ks_does_not_exist`. These probes earn no group
coverage.

## Integration at 57ddbe47c

[observed] The merge contained no style writer directories or
type requests. Refreshed 24 files from color, schema, motion and
SVG parsing, checked all 169 vendor files byte for byte and kept
the original shared types. The provider now supplies sc_fits and a
capacity test in common.lsrk. The Wasm driver runs exports prefixed
laser_test_ so it also runs that test. The previous replay still
ran its 264 exports under the broader selection.

[observed] The error trait sweep first accepted changing the maximum
byte count test from greater-than to greater-than-or-equal. An exact
u32-sized buffer must remain valid. Extracting ks_error_too_large
permits checking 4,294,967,295 and 4,294,967,296 without a multi-GB
allocation. Repeating the sweep on that file rejected all 40 changes.
This repeat is separate from the first-pass totals in oracle/sweeps.tsv.

[observed] The row call counters in the earlier combined pass reused
the name rows for the regular-expression results from the first
package. After 264 replay tests and 199 rejected faults the runner
failed while recording the second package.

```text
File "oracle/integrate.py", line 87, in suites
    rows[package] = {key:log.count("ks-entry-"+key+"!") for key in row_entries}
TypeError: list indices must be integers or slices, not str
```

[observed] The counter is now row_counts. Repeating both Cargo suites
for that checkpoint gave 153 and 30 passes each in the stock and
integrated workspaces. The style tests entered apply_patch four times
and copy_rows sixteen times. The SVG file tests entered them twice and
four times. The dedicated examples exercise the other mask methods.
The ordinary suites alone would miss those bodies.

## Measurement with error traits

[observed] [Raw triples](baseline.json) use the same 140,000 calls,
7,000 warmups and nine rotating process orders. The production digest
matched the combined source. All seven output strings and the checksum
agreed. Peak RSS measures a whole process.

| Process | Median ms | Range ms | Median maximum RSS in bytes |
|---|---:|---:|---:|
| Stock | 38.307 | 32.531–47.136 | 2,392,064 |
| Integrated | 20.996 | 13.949–29.569 | 2,244,608 |
| Repeat stock | 26.676 | 18.313–45.626 | 2,359,296 |

[observed] Paired time differences ranged from −64.74% to −24.04%
with median −54.46%. The median repeat-stock difference was −29.84%.
[inferred] The repeat-stock change alone is large. Use these as
baseline samples for this fallback-list workload only.

## Schema reader boundary

[observed] An isolated Cargo example supplied the pinned schema
to the original build.rs definitions and the integrated raw input
adapter. Immediately after the first brace it inserted an extra
member whose key is "extra", with n arrays around the scalar 0.
The Rust reader ignores this member. The K provider constructs an
image for all fields before selecting the ones the generator uses.
An initial direct rustc experiment with an existing archive gave
``error[E0514]: found crate `serde` compiled by an incompatible version of rustc``.
The probe used a fresh target, Cargo offline and locked with rustc
1.100.1 and the K library from the benchmark.

```text
0 nested arrays: Rust Ok(211712), K Some(211712), same true
62 nested arrays: Rust Ok(211712), K Some(211712), same true
63 nested arrays: Rust Ok(211712), K Some(211712), same true
64 nested arrays: Rust Ok(211712), K None, same false
65 nested arrays: Rust Ok(211712), K None, same false
126 nested arrays: Rust Ok(211712), K None, same false
127 nested arrays: Rust Ok(211712), K None, same false
128 nested arrays: Rust Ok(211712), K None, same false
{: Some(Error("EOF while parsing an object", line: 1, column: 1)) K None
{}: Some(Error("missing field `schemaVersion`", line: 1, column: 2)) K None
{"schemaVersion":null}: Some(Error("invalid type: null, expected u32", line: 1, column: 21)) K None
```

[observed] The 64-slot stack includes the root object. Both
implementations reject the three malformed schemas, but only Rust
returns the reason and position. This out-of-suite probe is a known
disagreement. It is excluded from the passing vector count. Leave
build.rs partial until the shared reader supports those inputs and
diagnostics. No changes were made to the vendored parser.

## Combined check with row diffs and error traits

[observed] At integration ref 57ddbe47c, `./check.sh` completed
with no failed checks. The lead compiled with 378c10b84def and
harvested the pinned Rust sources with rustc 1.100.1. Native64 and
Wasm each had 1,416 approved and 593 residual sites. The standalone
record probe constructed and read 125 records and 424 fields. Its
changed expectation failed on all three arms.

[observed] The 3,971 runtime inputs, 1,557 generator examples and
five build operation traces give 5,533 vectors. All 279 tests passed
on native O3, forced checks with ASan and UBSan, Pilot and Node Wasm.
All 211 seeded changes were refused by laser test. The Wasm count
includes test_sc_capacity. Stock and integrated builds each passed
153 style tests and 30 exact-svg-file tests. Patch and copy entry
counts were again 4 and 16 for style and 2 and 4 for SVG. The other
four mask methods depend on the dedicated examples for direct coverage.
The original schema and the adapter output both have 211,712 bytes
and SHA-256 9242c309f80051a0e40a8e45a60e17dcf48aea67e5d2df7511eb065cf31cab29.

[observed] The production source SHA-256 in the full check,
benchmark and Rust-free build is
9bc11d789e076bbbcebd6a55c4faf69d3caeab60d8406f12164d949b2c310f60.
The standalone build wrote a 331,056-byte archive and a 314,203-byte
Wasm module. Its Wasm bytes matched those of the full run. The
offline repository check passed 22 of 22 budget tests, issue format
and 1,538 references across 271 LLP documents.

[observed] The ledger matches all 80 paths, kinds and listed line
counts in the assignment. Rung 3 covers eight complete files (1,553
listed lines) and three partial files (1,572). Rung 2 covers one
partial file (67). The 68 untouched files account for 22,504 lines.
No complete test-file replay or crate-wide integration is claimed.
The remaining 15 groups have published interfaces and no landed
directories here. The generated methods need their typed row operations,
storage lifetimes and relative values. Full diagnostic and grammar
coverage still needs the reexports and unported CSS parsers.

## Update 3 and the environment group

[observed] At 2f0700f0 direct imports in the provider and consumer
allow typed arguments and results in both backends. A first probe
still asserted `built["modules"]==3` and raised AssertionError after
adding the echo module. Four modules now exercise all 125 shared
records. Sibling staging is still needed for parent-relative paths.

[observed] See environment/research.md for the two failed checks and
their corrections. The generated parser comparisons cover 15 entries
and separately one million raw schemas. In the first passing standalone
run the schema example accepted 165,718 and refused 834,282. Skipping
each reachable binding individually distinguished 64 entries. This
extends the previous differential controls to the actual adapter paths.
The iterator in build_skip.lsrk uses base 005 for unknown values. The
63/64 ignored-member boundary in the earlier probe now matches.

[observed] The scale-cell version of the depth experiment failed
earlier than the ignored-field one. At 62 nested arrays Rust returned
Ok(211712) and K returned None. The new pull reader visits every
retained token, counts the typed ancestors and validates numbers and
escapes before compacting. The scale probe now agrees at depths 0,
61 through 65 and 123 through 128. Both refuse starting at 125.
The expanded stress run accepted 163,221 schemas and refused 836,779.
The K failure for {} still lacks Rust's missing-field detail.

[observed] The first 40 mutations of the skipped-member walker
left nine survivors. The new direct checks probe the exact-sized
destination, root arrays, preservation of typed fields and container
selection. Five previously accepted mutations fail. The remaining
four concern guards after whole-document validation. See
mutation-survivors.tsv.

[observed] The retained-value sweep initially refused 23 faults,
timed out twice and accepted 15 changes. Removing the sticky error
exit causes the two timeouts. Direct probes of the value reader
check destination length, the input extent, parent depth, scale row
types, overflow and unchanged scalar contents. These catch twelve
changes. The other three have explanations in mutation-survivors.tsv.
The new direct reader probe was added after the first joined run
harvested its cases. Count it only on subsequent joined runs.

## Combined storage and environment check on 2f0700f0

[observed] The whole check passed with 5,564 storage and 3,804
environment vectors. All 341 joined tests ran under native O3,
ASan with UBSan, Pilot and Node Wasm. All 221 storage and 27
environment changes were refused. Both architectures recorded
1,781 approved sites and 772 residual sites. The separate layout
comparison exercised 125 records and 424 fields and its negative
control failed. The two stock suites and the two integrated suites
passed 153 style and 30 SVG tests apiece. Each of 64 skipped bindings
changed output or failed. This run includes the two skipped-member
tests. It predates the direct retained-reader test added during the
mutation sweep.

[observed] The joined build had SHA-256
8e977f52999ac6d5619f128011c14fd2744326f24590f9742a7ef9c1844fc7b6
in both the full check and the new paired baseline. Nine samples
after 7,000 warmup calls gave median stock 17,587,875 ns, control
17,678,917 ns and K through the adapter 12,961,375 ns for 140,000
position-try parses, CSS writes and drops. The corresponding peak
RSS medians were 2,310,144, 2,310,144 and 2,260,992 bytes. The paired
median change was -27.00%. This does not measure the new groups.

## Shapes integration

[observed] The group at 98aeaf07e reproduced 1,183 shape results
and ran the original corner tests through K. See shapes/research.md
for the platform math discrepancy, proof failure, reruns and mutation
inventory. Integration ref aa1a78cb3 introduced base 006. Refresh
the entire copied snapshot together. Its JSON readers use
base_hex4_strict so that a sign cannot enter an escape. Its six
libm sources used by this build and the text table match 005.

[observed] On compiler 2f0700f0 and Rust 1.100.1 the combined
check at 6ff02d0e5 passed 399 tests on native O3, forced ASan
and UBSan, Pilot and Node Wasm. There were 10,551 fixed vectors,
19 million generated comparisons, 221 refused storage mutations
and 27 each from environment and shapes. Both targets reported
2,247 approved and 1,001 residual sites. The original and
integrated suites both passed 153 style and 30 SVG dependent
tests. All 73 skipped binding calls changed output or failed.
The assignment table contains a provisional timelines row.
No timeline code entered this run.

## Timeline integration

[observed] The additional source-only check produced the same
native archive and Wasm bytes as the timeline build with the Rust
tree available. See timelines/research.md for the signed-zero
counterexamples, the seeded change that survived its first replay
and the added generated probes. The repository check passed 22
budget tests, issue format and 1,674 references in 271 LLP files.

[decision] Allow two independent negative tests to run at a time
under KS_FAULT_JOBS=2. The default remains one. All controls run
before negative tests, and each fault must have a distinct file.
The runner checks results in input order and still requires every
negative test to report failures on the standard three-arm run.

[observed] The root check after 98f916448 on 2f0700f0 with
KS_FAULT_JOBS=2 compared 12,703 vectors and 29 million generated
inputs. All 491 tests passed on the three native arms and Wasm.
Storage refused 221 seeded changes, environment and shapes 27
each and timelines 25. All 85 binding skips changed output or
failed. The stock and integrated trees each passed 153 style
and 30 SVG tests. Both production targets had 2,451 approved
and 1,101 residual sites.

## Colors integration

[observed] The source-only build produced the same native archive
as the group build. Provider declarations come from the vendored
color, SVG and num sources. The Rust color dependency uses libm
0.2.16 directly for conversion. The color library selects all the
transfer helpers from the provider's own source, without adding
any local platform math. See colors/research.md for initial build
failures and mutation outcomes. The repository check passed all
22 tests, the issue check and 1,674 references in 271 LLP files.

[decision] Retain the Rust mutex, text index, Arc storage and
thread registration in the overlay. K owns the commands and
persistent counters, slot generation packing and mark and sweep
decisions. Rust retains the process availability callback,
declaration guards and public snapshots. The color visitor can
classify all row codecs before the remaining row types have K
owners. Traversing and settling those Rust types stays partial.

[observed] The root run after 235f6b8b9 compared 13,904 fixed
vectors and 34 million generated cases. Each native arm and Node
Wasm passed 547 tests including the empty-name color probe. All
331 seeded changes across storage and four group runs were
refused. All 101 skipped calls failed or changed output. Both
trees passed 153 style tests and 30 SVG tests. The two library
targets each reported 3,261 approved and 1,295 residual sites.
The pending roles directory had only its initial ledger during
this run. Its sources enter the next check.

## Roles integration

[observed] The published schema ROM supplies the catalog. Selecting
complete functions and the ROM constant from the unchanged vendor
files kept a single sc_eq and a single copy of the catalog. No
local replacement for the color or SVG parsers was needed. The
Rust comparison uses the stock reference, and captures arguments
at the scanner sink to distinguish repeated canonical names.

[decision] Apply changes to a table of input indices before
filtering unknown ids and direct self references. On duplicate
keys only the first position is rewritten. The replacement may
point at another role. Resolve one additional hop, including
cycles, as in the reference. The host holds the Rc, maintains
TLS visibility, obtains a wide Keep before releasing the previous
one and reserves the session counter.

[observed] All active base files already came from snapshot 006.
Removed unused copies of 002, 003 and 004 and checked every file
against the published bytes. The isolated build checks the same
SHA-256 values even without a neighboring base directory.

[observed] The combined root check on 2f0700f0 compared
14,504 fixed records and 41,000,000 generated inputs across entries.
All 575 tests passed on native O3, forced ASan with UBSan,
Pilot and Node Wasm. The check rejected 368 seeded changes
and distinguished all 113 skipped binding calls.
The stock and integrated builds each passed 153 style tests
and 30 SVG tests. Native had 3,439 approved and 1,397 residual
sites. Wasm had 3,439 approved and 1,397 residual sites.

## Gradients integration

[observed] The schema line and color interpolation method are
available from the providers already on disk. Their dependencies
join the shapes provider before declaration selection. The
gradient grammar also uses ASCII classification from roles.
The fixed tests store each token sent to the color owner and
compare its exact spelling. The cursor-based replay keeps color
resolution failures ahead of position errors on the same stop.
See gradients/research.md for the zero-box abort and early build
diagnostics.

[observed] The combined root check on 2f0700f0 compared
16,216 fixed records and 47,000,000 generated inputs across entries.
All 653 tests passed on native O3, forced ASan with UBSan,
Pilot and Node Wasm. The check rejected 410 seeded changes
and distinguished all 128 skipped binding calls.
The stock and integrated builds each passed 153 style tests
and 30 SVG tests. Native had 3,835 approved and 1,553 residual
sites. Wasm had 3,835 approved and 1,553 residual sites.

## Calculation integration

[observed] Both hashed inputs remain unchanged. The integrated
crate selects k_parse.rs and k_wire.rs by path. The stock private
observer exercises the original raw reader and decimal scanner.
The checker now includes the inline binding names in the calc
overlay when enumerating skipped-call experiments. The fixed
records include weak key retirement, signed zero, clamp masks,
truncation offsets and mismatched tree and author limits.
See calc/research.md for the initial bounds trap and diagnostic.

## Compiler 9d7587d8

[observed] The compiler pin changed after the preceding calc run.
The assertion checking the report against the live pin caught it.
The first merge at 2cd2451f3 reorganized motion into groups.
The 39 moves had no content differences. The new compiler built
the benchmark and matched the answers. For 9 pairs of
140,000 position-try calls the median paired change in elapsed
time was -26.61%. Median peak RSS in bytes was 2,342,912
for stock and 2,260,992 for the overlay. These measurements
were taken during a parallel check on the shared host.

[observed] The two production assemblies through calc both hashed
to 176e3e5cf8b38eeebbf125a1221a7ed37146dab44fe5d9567b868d6fa1a3a28a.
The native result changed from 3,960 approvals and 1,639 remaining
checks to 3,958 and 1,641. Comparing the detailed residual list
against the old diagnostic for the same numeric prefix locates
one more missing arithmetic certificate on each of the nb and mb
width expressions in num_exact. Each reads the high limb at the
used count minus one. The checked operations stay in the unchanged
numeric provider. The diagnostic predates the last calc writer
and cannot serve as a comparison for that writer.

[observed] The combined root check on 9d7587d8 compared
17,303 fixed records and 51,000,000 generated inputs across entries.
All 708 tests passed on native O3, forced ASan with UBSan,
Pilot and Node Wasm. The check rejected 457 seeded changes
and distinguished all 143 skipped binding calls.
The stock and integrated builds each passed 153 style tests
and 30 SVG tests. Native had 3,958 approved and 1,641 residual
sites. Wasm had 3,958 approved and 1,641 residual sites.

## Grid integration

[observed] The two hashed files stay on their original paths.
A sibling module and its parser carry the overlay. The skipped
binding audit now includes the calls in the Rust fragments and
in all the group overlay scripts. In grid this covers the token,
template, validation and line bindings in addition to the entries
in edges.rs. See grid/research.md for the generated counts and
the three timed out changes in the sweeps.

[observed] The combined root check on 9d7587d8 compared
18,735 fixed records and 58,000,000 generated inputs across entries.
All 775 tests passed on native O3, forced ASan with UBSan,
Pilot and Node Wasm. The check rejected 500 seeded changes
and distinguished all 153 skipped binding calls.
The stock and integrated builds each passed 153 style tests
and 30 SVG tests. Native had 4,194 approved and 1,701 residual
sites. Wasm had 4,194 approved and 1,701 residual sites.

## SVG integration

[observed] The same shared provider now supplies transform length
and view box parsing. The build found 19 exported SVG bindings
and a corresponding forward in the bridge or overlay for each.
The original shape and gradient references supply libm to the
SVG comparison, which also tracks the single-precision square
root against the system result. The temporary crate keeps the
two command carriers distinct. See svg/research.md for scope
and the additional comparisons on path prefixes and points.

[observed] The combined root check on 9d7587d8 compared
20,340 fixed records and 72,000,000 generated inputs across entries.
All 850 tests passed on native O3, forced ASan with UBSan,
Pilot and Node Wasm. The check rejected 566 seeded changes
and distinguished all 172 skipped binding calls.
The stock and integrated builds each passed 153 style tests
and 30 SVG tests. Native had 4,410 approved and 1,826 residual
sites. Wasm had 4,410 approved and 1,826 residual sites.

### Effects

The [effects results](effects/research.md) include a signed-zero
width counterexample and the corresponding fix. The color
protocol compares every requested slice on successful and failed
parses. Wide color publication and scoped reference lookup are
still external to that protocol. The shared schema rotation
provider and the existing SVG lexical and cell-width helpers
supply their decisions without new local copies.

[observed] The build through SVG reached K in five cases in
grammar_and_recursion.rs. The font-stretch case did not reach K
until the effects dispatch landed. An isolated run of every case
after 33d225c5b passed and rejected a binding skip in each case.
The root check now records the trace and the skip per case.

[observed] The combined root check on 9d7587d8 compared
23,796 fixed records and 85,000,000 generated inputs across entries.
All 996 tests passed on native O3, forced ASan with UBSan,
Pilot and Node Wasm. The check rejected 627 seeded changes
and distinguished all 184 skipped binding calls.
The stock and integrated builds each passed 153 style tests
and 30 SVG tests. Native had 4,687 approved and 2,027 residual
sites. Wasm had 4,687 approved and 2,027 residual sites.

### Properties and text

See [the property and text results](properties_text/research.md)
for the signed zero counterexample, the ordered map test, public
panic checks and the treatment of text runs. The generated
oracle uses two streams, advancing the map once per grammar
iteration. The integration copy keeps the original inputs to
the schema digest unchanged.

## Compiler 91ed8193

[observed] The combined run through properties and text began
on 9d7587d8. It exited successfully with 707 changes refused,
210 binding skips detected, 153 style tests and 30 SVG tests.
The validation of the pin after the run failed. The installed
compiler had changed while the suite ran. Its binary digest
no longer matched the one in the report. The run is excluded
from published evidence. The new check includes lengths.
The first fetch at 0b618a2e6 had the new compiler commit on
the compiler branch only. The test reads the commit by pin
and uses the installed tools. No local compiler was built.

### Lengths, scales and themes

The [group findings](lengths/research.md) cover scale fallback
after a missed theme lookup, CSS and Unicode whitespace, and
comparison requests in relative rows. The integration build
selects sibling modules for relative units and the wire reader
to preserve the input to the schema digest.

[observed] The benchmark on 91ed8193 matched all position-try
outputs. Across nine pairs of 140,000 calls after 7,000 warmups,
the median paired time change was -16.39%. Median peak resident
bytes were 2,326,528 for stock and 2,211,840 for integrated.
Other jobs were active on the shared machine and individual
samples varied widely. See [the raw values](baseline.json).

## Compiler 335a4d45

[observed] The joined check through lengths passed on 91ed8193
with 809 fault rejections. The installation changed after the
last Wasm build and before the end of the Rust tests. The
new binary was available locally after merging b6a8643bd.
The published evidence comes from a full rerun. The unchanged
repository gate also passed on retry in 19.93 seconds with
22 cap tests and 2,169 references.

[design] The newer shared record and arena support can pass
formatted numeric rows across modules. It still does not
make an arbitrary closure with captured state, an Arc with
a Rust destructor or a reference to a Rust enum into a Copy
row. These boundaries remain explicit in group ledgers.

[observed] The combined root check on 335a4d45 compared
30,619 fixed records and 120,000,000 generated inputs across entries.
All 1293 tests passed on native O3, forced ASan with UBSan,
Pilot and Node Wasm. The check rejected 809 seeded changes
and distinguished all 244 skipped binding calls.
The stock and integrated builds each passed 153 style tests
and 30 SVG tests. Native had 5,439 approved and 2,445 residual
sites. Wasm had 5,439 approved and 2,445 residual sites.

### Wire and row JSON

[observed] The benchmark including wire on compiler 335a4d45
matched all position-try outputs. The median paired time
change over nine pairs of 140,000 calls was -26.15%. Median
peak resident bytes were 2,342,912 for stock and 2,277,376
for the integrated build. Concurrent work on the shared
host limits the interpretation of these timings.

See [the findings](wire/research.md) for the difference between
structural acceptance and evaluator validation, the new
intrinsic size and keyframe probes and the treatment of floating
point numbers in row JSON. The unchanged codec path remains
available to the schema digest in the private workspace.

[observed] The combined root check on 335a4d45 compared
38,111 fixed records and 135,000,000 generated inputs across entries.
All 1609 tests passed on native O3, forced ASan with UBSan,
Pilot and Node Wasm. The check rejected 883 seeded changes
and distinguished all 251 skipped binding calls.
The stock and integrated builds each passed 153 style tests
and 30 SVG tests. Native had 5,666 approved and 2,538 residual
sites. Wasm had 5,666 approved and 2,538 residual sites.

### Rows and shorthands

[observed] K scans shorthand values and top-level slashes across
arbitrary byte boundaries. Tests include UTF-8, nested expressions
and a cursor crossing 2^32. The [group findings](rows/research.md)
cover CSS integer projection, signed zero in pointer extents,
NaN comparison and the bounded schema iterator. The original mask
sequence also runs directly against K in the generated comparison.

## Shared comparison pool

[observed] Compiler 335a4d45 checked shared/records.lsrk and
shared/comparison.lsrk through a separate consumer. Both tests
passed on optimized native, ASan with UBSan, Pilot and Node Wasm.
Wasm approved 27 sites and retained 30. These probes use a full
u64 identity, immutable pairs and a movable live prefix. The
shared/ comparison sweep refused 39 of 40 seeds with one equivalent
minimum-length guard. The record declarations had no eligible fault.
The first joined production build without Rust also passed.

[limitation] The pool is local to a resolved environment. It
cannot replace the weak process-wide interner or store a text
fallback before substitution. See [the contracts](EXPORTS.md)
and [provider requests](NEEDS.md). Publication alone does not
change coverage.

### Style tree

[observed] The [tree results](tree/research.md) cover the generated
graph comparison, typed query examples and refusal cases. In
particular a failed batch keeps earlier edits and skips relative
resolution. The graph owner returns growth requests before applying
the next edit. Its node and child storage has u32 slice limits.
The initial joined check through rows and the first isolated tree
run were interrupted before publication. The last complete joined
result at the interruption was through wire. The standalone rows
comparison had also completed.

### Snapshot 007

[observed] All vendored K files matched snapshot 007 byte for byte.
Only the copied index changed. This crate has no TOML dependency.
The build checks all published hashes and the latest snapshot
directory. The combined check also recomputes each waiting total
from the group ledgers and requires every partial row to appear.

[observed] A new steering request interrupted the combined check
during properties_text. It also interrupted the separate color
run during calc. The completed standalone tree comparison used
base 006. It passed 1,714 replay tests, 101 seeded changes and 287
skipped binding checks. Neither interrupted run is joined evidence.
The color publication and probes are in gradients/research.md.
The stale outline coverage path now refers to base 007.

## Contract interfaces

[observed] Separate importing K modules passed with compiler
335a4d45 on O3, checked ASan with UBSan, Pilot and Node Wasm.
The table records the first successful builds with each consumer.
These are importer tests. The upstream contract leads determine
whether their rows can be marked adopted.

| Entry | Tests | Wasm checks elided | Wasm checks retained |
|---|---:|---:|---:|
| value | 5 | 391 | 662 |
| tree | 1 | 73 | 81 |
| scale | 3 | 163 | 266 |
| mono | 1 | 132 | 58 |
| theme | 1 | 0 | 1 |
| shadows | 2 | 241 | 316 |

[observed] The first style importer had unresolved motion_finite
and spring configuration calls. Selecting whole declarations from
the existing motion, schema and libm copies fixed this. LSR1003
rejected a local fixed array of an imported record. The public
value table instead takes three words per value. Two first-run
test failures found incorrect Display and Animation IDs in the
consumer and a missing light-dark pair of legacy colors. The
separate ordinary pair reader now precedes the wide parser. The
first tree consumer had read-only second buffers in a shared edit
declaration. Each parameter now explicitly says edit.

[limitation] Scope, unsupported codecs and payload lifetimes are
documented per entry in EXPORTS.md. An atomic tree batch returns
its new topology and edit sequence on success. The original
style_tree.rs applies edits sequentially. Its adapter keeps this
behavior and does not promise rollback.

### Contract comparisons

[observed] At 6e0ee0b247, the build with no Rust tree emitted a
native library and a 1,217,936-byte Wasm module. The stock Rust
oracle in shared/oracle/client.rs linked this native library.
Seed 517a30e5 produced one million input sets. The five ordered
scale evaluations matched up to and including the first refusal.
603,226 sets succeeded in every column. The shadow checks agreed
on every color, CSS byte and refusal reason. 571,765 box cases and
428,821 text cases succeeded. Property validation accepted 666,594
values. For each one Rust decoded K's CSS to the same row value.
These four counts exclude the explicit nesting and grammar probes.
The same comparison is now part of the full check. It does not
test a consumer crate or cover every generated codec.

## Property snapshots

[observed] Two importing tests exercised the 256-bit set and written
masks, clone independence, limits, defaults and absent rows on O3,
ASan with UBSan, Pilot and Node Wasm. Lean approved 14 sites and
kept 36 checks. The first negative fixture left three imports unused
(LSR0202). Adding short-buffer probes for set, remove and next made
all seven misuse cases fail with the required contract violation on
all four targets. The source retains the original KsStyleProps layout.

[limitation] Storage here covers an indexed snapshot of projections,
including both kinds of presence. Composite values still borrow the
original owner. A full port of generated storage also needs to own
the typed values behind those references.

[observed] The first seed-1 sweeps accepted 23 of 40 value edits and
two of 40 tree edits. Added the missing property limits, malformed
color and table state tests, nonempty graph copy, exact root capacity
and index range checks. Reran the edits with private copies of the
changed functions and their clients in one K test module. Each copy
used the same provider declarations. For ambiguous repeated operators
on one line every location was tried. All 25 changes are now refused.
The value retest also exercises both role colors and display-p3.

[observed] Of 117 changes to scale, theme and paragraph measurement,
108 failed immediately. New checks for unknown functions, truncation,
the failing byte offset, theme identity and sequence, and definite
width caught seven more. An initial theme replay changed part of
the hex prefix, producing "a number cannot touch a name". Rerunning
only whole numeric tokens refused all three surviving theme faults.
Two equivalent guards in the scale parser remain documented in
[the sweep notes](shared/mutation-survivors.tsv).

[observed] For shadow rows, 37 of 40 edits were refused immediately.
A two-item case with exact capacity and a truncated final color
span refused two more. Changing the destination offset comparison
at equality writes the same value. The regular root run now also
changes one expression per public linked module, runs its importer
again and checks for an actual failed test in the three native and
Pilot arms. Compiler errors and fuel exhaustion cannot pass it.

[observed] The wider value validator passed ten importing K tests on
O3, ASan with UBSan, Pilot and Node Wasm. Lean approved 541 sites
and retained 932 in that Wasm importer. The joined build without Rust
emitted a 1,224,913-byte Wasm library. Against that native library
the four million comparisons above passed again along with extra
cases for CSS math, clamps, containers, environment references, font
lengths, z-index and shadows. The validator requests a separate
codec on unresolved math. The fold never guesses a scale column for
a base name which has yet to be substituted.

## Dimension and linked imports

[observed] Before the SVG viewport switch, seven separate importers
passed 30 tests on native O3, ASan with UBSan, Pilot and Node Wasm.
The six consumer modules accounted for 28. Two exercised typed
dimensions, including invalid variants and the maximum indices.
Each importer detected its own seeded mutation. The dimension
Wasm probe retained eight checks and discharged eleven with Lean.
The staged property integration also matched all 1,697 row vectors.

## Compiler 3214567e

[observed] The compiler changed while the joined comparison and tree
run was still executing. I stopped that run in the lengths mutation
phase with exit 143. It cannot certify a single pin. The isolated
compiler and Lean checker for the rerun match the supplied binaries
byte for byte. The merge added no changes to the motion sources used
by the validator. The last bulletin still names 335a4d45.

[observed] The updated value sweep began on 335a4d45 or the replacement
3214567e during the transition. The final retest on 3214567e rejected
all nine surviving edits, including both possible boundary operators
on the ambiguous line. Dimension rejected 36 changes initially on
3214567e. A field-by-field test caught the other four. The earlier
value sweep remains documented above. The linked tests now total 32
including three for dimension. The combined result is pending.

[observed] The upstream merge e8e8008207 updated the vendored
motion playback/engine_timeline.lsrk outside the wire and linked
closures. I copied it and the clock and timeline rows unchanged.
Every motion K source in vendor matched its provider. Reassembling
production after the refresh produced exactly the same style.lsrk
as the build from 1b833ef6de. The compiler digest for the new run
is 831042dc085cfce907e04baa807a417e388d91a514e6abae69d55e71b9a39abe.

[observed] On 3214567e the build without a Rust tree emitted a
1,220,344-byte library and 1,227,285-byte Wasm module. Integrated
examples linked to this archive matched 1,973 SVG, 1,718 gradient,
3,881 environment, 1,697 row and 420 tree records. All 1,000,152
new mask comparisons agreed with Rust, including the 262,653 with
no nonfinite row. All four million linked comparisons passed.

[observed] The position-try benchmark on this pin processed 140,000
parse, canonical CSS and drop calls after 7,000 warmups. All seven
answers and the checksum matched over nine paired samples. The
medians were 29.990 ms and 2,342,912 peak resident bytes for Rust,
19.731 ms and 2,260,992 bytes for the integrated build, and 35.129 ms
and 2,326,528 bytes for the repeated Rust control. The median paired
time change was -37.90%. This is one workload on a busy host. The
difference between the two Rust series shows why the result is only
a baseline. The [raw samples](baseline.json) preserve the order.

[observed] The first two repository checks on this pin reached
"LLP references and metadata: spawnSync python3 ETIMEDOUT" at the
60-second deadline. The standalone reference check passed with 337
documents, 2,288 references and 58,266 files. All 22 cap tests and
the issue check passed in each invocation.

[observed] The third offline npm run check completed in 39.87 seconds.
All 22 budget tests, issue format and the reference check passed.
The reference check counted 337 LLP documents, 2,288 references and
58,266 files with no errors or unchecked references. The lane branch
was unchanged.

### Consumer combinations on 3214567e

[observed] With RUST_TREE and EXACT3_BASE unset, the independent
[import check](shared/oracle/bundles.py) ran each requested subset
through the vendoring command from outside the crate. It combined
only the import lists. The same client functions and tests ran in
both checks. The lower module passed 21 tests on all three native
arms and Node Wasm. Lean elided 581 Wasm checks and retained 952.
The CLI module passed eight tests with 258 elided and 142 retained.
These 29 cases repeat the corresponding importer tests from the root
check. They exercise coexisting declarations without adding to the
number of distinct tests. They do not establish downstream adoption.
The request ledger uses the six original requests and their file
lists. Subsequent contract/lower needs also mention theme role
resolution and a different set of StyleValue consumers.

[observed] A separate instrumented adapter run against the clean
archive matched all 35,115 group records, 3,971 root records and
1,588 generator records. The generated schema matched in all 211,712
bytes. Stock and integrated builds each passed 153 style and 30
dependent SVG tests. Skipping each of the 296 traced K calls changed
the result or failed. All ten new bindings for cells, gradient
publication, property snapshots and SVG lengths were among those
detected. Coverage updates await the full combined check.

[observed] Counting the last entry for each implementation file in
the 17 sweep tables covers 109 paths, including files with no
eligible changes. The 4,007 seeds include 3,721 initial refusals,
15 timeouts and 271 survivors. Added cases rejected 187 survivors.
The remaining 84 have equivalence explanations in the corresponding
mutation-survivors.tsv files. The group notes describe the timeouts
and separate cursor probes. Two repeated timeline sweeps supersede
their earlier counts. These totals span compiler updates and exclude
the deterministic changes run by check.sh.

[observed] The [CLI comparison](shared/oracle/cli.py) used the
stock Cargo workspace and the instrumented native archive on
3214567e. For seed 7d08b3355512a7c9, the one million
[atomic batches](shared/oracle/batches.rs) produced 460,589
successes, 405,013 unknown nodes and 134,398 unknown roots.
Of the failures, 247,312 occurred after earlier edits. For each
trial Rust first reapplied the operations from the last published
snapshot. The first error, operation index, ID, diagnostic bytes,
node fields, root order, child lists, payload actions and preservation
of the old snapshot agreed. The test checks action destinations
without storing typed patches in K.

[observed] The [paragraph comparison](shared/oracle/offers.rs)
used 120 text pairs and 8,400 layout variants. Each width, height,
baseline presence and baseline value matched the stock Rust bits.
There were 604,800 definite offers and 201,600 each for max-content
and min-content. Of the 1,008,000 results, 964,320 had a baseline.
Both extra checks are outside the root count. Cargo warned about
unused helpers from the shared property examples and missing
documentation on test accessors.

### Update 7 report format and proof comparison

[observed] The 16:23 merge was already up to date. The bulletin
now describes the pinned compiler's version 2 test reports.
Each existing invocation passed exactly one file. Positive runs
required a successful exit and ok. Negative tests required failed
tests or specific contract violations. No earlier invocation
relied on a second path. The new reader also checks the entire entry
list, statuses and counts. A two-file run on imported KsStyleOp
arrays completed one successful case and one altered case. An empty
test entry was rejected alone and following a valid entry. The reader
also detected six damaged reports with an invalidation, rejection,
unrun test, missing entry, wrong file or wrong total. Both combined
import examples passed again with the new reader.

[observed] To separate compiler effects from changes to style,
I reverified the previous wire library with SHA-256
35922b114d2687f9e3cbaddbfc895f8448169bda807b38949488db2d78ecd01a.
On both native64 and wasm32 the count went from 5,666 approved and
2,538 residual sites on 335a4d45 to 5,672 approved and 2,532 residual
on 3214567e. Each report counted 995 functions, 575 verified.

[observed] Passing all twelve completed group controls at once
gave twelve complete entries and 1,025 passed tests. The first
mutation from each group's manifest, in a second multi-file call,
gave twelve complete entries with 151 failures and 874 passes.
Each changed file had a failed test. Both runs had zero entry errors.
The main gate already running on the frozen snapshot still uses
one file per invocation. Its per-file checks preceded the extra
reader assertions. The K code and command lines are unchanged.

### Scoped theme conversion

[observed] The refreshed requests cover 14 distinct consumer
files and 9,504 listed lines. The StyleValue list now covers
5,254 lines. The table in shared/consumers.tsv follows the
consumer totals, which overlap for scale and shadows. The earlier
StyleTree and Monospace entry points remain available.

[observed] The first seven scoped color cases passed on all three
native arms and Node Wasm. The Wasm build elided 280 and retained
348 checks. The first K build needed parentheses around the shift
in the fixed-color fallback (LSR0010). The first importer used
the reserved word out (LSR0002), then lacked explicit imports of
KsThemeScope and KsThemeBinding (LSR0203). All three were entry
errors. The corrected importer reads the returned buffer sizes
and checks that a failed color lookup restores the enclosing scope.

[observed] The seven computed-row import tests passed on all three
native arms and Node Wasm, with 124 checks elided and 97 retained
in Wasm. The caller's two-positional-argument reproducer reported
LSR0108 on both arguments. Its copy with labels passed unchanged
otherwise. The first test import had an unused ks_style_op_set
(LSR0202). Removing the required KsTreeBatch type as well caused
LSR0203. The final test imports the type and only the calls it uses.
The layout helper preserves every byte except the strut size and
reruns neither the style cascade nor a string conversion on read.

[observed] Each new implementation sweep seeded 40 edits. Each
refused 37 immediately and timed out on none. In resolve, three
survived. The new test for a synthetic-looking query beginning
with a hash refused the changed branch. In computed, the first
one-node malformed-parent test still accepted a removed range
check because traversal ended before it could read that slot.
The new case has two live nodes and a third slot beyond that
prefix. It detected the skipped check. Giving the cycle a bare
text fallback detected the other changed termination test.
Both controls passed eight tests and each targeted change made
one test fail. The two redundant role guards and one redundant
direction check are in [the survivor table](shared/mutation-survivors.tsv).

[observed] The 17 sweep tables now list 111 implementation
paths and 4,087 edits across pins. There were 3,795 initial
refusals, 15 timeouts, 190 later refusals and 87 equivalences.
The nine linked APIs still use the published names and layouts.
The combined lower import passed 29 tests with 665 elided and
1,049 retained Wasm checks. The CLI import passed 16 tests with
319 elided and 160 retained. These counts repeat the constituent
tests. The new build without a Rust tree produced a 1,230,656-byte
archive and a 1,237,903-byte Wasm module on 3214567e.

[interruption] The previous check on the same compiler was
interrupted during the rows mutations after thirteen focused
groups. Its independent build was also interrupted. Neither
contributes to the counts. The replacement check started on the
same compiler before the two new modules were added. All fifteen
focused group inputs are independent of shared/linked. The
combined driver reads those modules and their import checks
after the focused groups have finished.

[observed] On the clean native build, seed 1e7a53c1 in
[scope.rs](shared/oracle/scope.rs) matched the stock APIs on
one million inputs per entry. The 636,977 admitted colors
matched variant, raw fixed or pair value, role ID or profile
source index as applicable. The read filter and enclosing scope
matched too. The 714,290 recognized role keys matched the
canonical names. Every computed direction and raw font size
matched Rust. An ancestor supplied the font size on 342,941
of the million nodes. The graphs in this stream use View nodes.
Separate importer tests cover platform starts and bare text.
The profile ordinal is checked against exact_color::PROFILES.
The original comparison identified profile variants only. The
stricter repeat gave identical totals. Both clients are in the
root check.

[observed] At 5c6b2a4690 the nine individual importer runs
passed 48 tests and rejected all nine deterministic importer
faults. The clean build and the repeated benchmark emitted
byte-identical production archives. On 3214567e, native Lean
approved 7,057 sites and retained 3,043. Of 1,261 functions,
718 verified. The nine [paired samples](baseline.json) passed
the output and checksum checks on 140,000 position-try calls
following 7,000 warmups. Median stock time and peak RSS were
44.121 ms and 2,408,448 bytes. Integrated medians were 29.515 ms
and 2,244,608 bytes. The repeated Rust control measured 76.212 ms
and 2,392,064 bytes. The median paired time change was -35.01%.
The two Rust runs disagree considerably on this shared machine.
This measurement cannot establish a speed advantage.

## Handing off the group ledgers

At d7c4a69d35 the fifteen groups other than tree became open and
ready. The merged Motion clock source was refreshed byte for byte at
6218703ba9. The combined run started before handoff on 3214567e had
eight finished focused reports through svg before it was interrupted
during gradients. No whole-run result was collected. The preceding
interruption had reached wire. Neither run replaces a passed report.

The repository check on 7fb55dbc17 timed out with “caps tests:
spawnSync /opt/homebrew/Cellar/node/26.9.0/bin/node ETIMEDOUT”,
“issues: spawnSync /opt/homebrew/Cellar/node/26.9.0/bin/node ETIMEDOUT”,
“LLP references and metadata: spawnSync python3 ETIMEDOUT” and “Gate
exceeded its 60-second budget. 4 check(s) failed in 60.39s.” Separate
checks passed 22 caps cases and issues before the interruption in
reference checking. The timeout remains a failed run.

The first new handoff is Env and Rect. Direct imports rejected a
symlink. The sibling snapshot now uses the identical Git blob and
the join checks for drift on every build. Three importing tests
passed optimized native, sanitized native, Pilot and Node on Wasm.
Lean approved 19 sites and retained 7 checks on Wasm. These tests
cover initialization, replacement and refusal at grid capacity,
single-viewport reset, coordinate bounds and hostile dimensions.
Keep the full file partial until its writer handles the other methods.

The next publication lists 111 local type uses by waiting lines.
The frozen 125 records remain unchanged. The declaration-only
supplement holds the two comparison records and fourteen new owner
and payload records. A five-module client on 3214567e passed 141
records and 486 fields through imported typed calls. Native and
Wasm Lean each approved 144 of 145 sites. Optimized native, ASan
plus UBSan, Pilot and Node returned true. Separate changes to first,
column and letter were each detected by all native arms. The ledger
counts 114 published entries including three earlier callbacks.
The waiting files remain partial until their owners replace their
stand-ins and pass the applicable checks.

The first environment sweep refused 33 of 40 edits. One-axis limits
of 255 were missing from the fixture. A second sweep refused 37
after adding both axis limits. A single function with two 255-record
arrays failed with LSR1003, “local record arrays exceed 4096 bytes in
this function (4080 requested, 16 left)”. Pass the source slice into
a helper with a local destination. The new explicit reservation query
also lets a writer check lengths before allocation. Five tests passed
on all native arms and Wasm, with 19 of 28 Lean sites approved.
The final sweep refused 37 of 40. The other three changes are
equivalent for the reasons in shared/mutation-survivors.tsv.

On 1650aec883 the repository check passed in 52.68 seconds. It
passed 22 caps tests, issue format, and the LLP check of 337 documents
and 2,305 references in 60,873 files with zero errors or unchecked
references. The earlier failed run remains above.

## Requested callbacks and tree client

The 2,989 lines requested by lower span theme.rs (1,227),
theme/bind.rs (459) and theme/scan.rs (1,303). They use the
published theme::resolved callback in shared/linked/resolve.lsrk.
The 632 CLI lines in bake/layout.rs use the published
ks_style_node_ref_computed_row in shared/linked/computed.lsrk.
SEAMS.tsv also includes local waiting rows. Commit 71e0f2ab2c
indexes both public calls and their vendoring commands in EXPORTS.md.
No published signatures or layouts changed.

The first rerun of the importer bundles passed 29 lower and 16 CLI
tests with all three arms and Wasm. The control lookup added a
seventeenth CLI test. On the next shared tree sweep 39 of 40
mutations failed. Removing the child-range check survived. The new
test_tree_child_windows includes an empty range at the end, a valid
suffix, an offset beyond the buffer, and a count past the end.
All six standalone tree import tests passed on native O3, ASan and
UBSan, Pilot and Wasm. Rerunning the same removal now fails, with
Pilot reporting “slice.tail(3) out of bounds (len=2)”.

The final bundles including child window checks passed 29 tests for
lower and 18 for CLI on all native arms and Node. Their Wasm proofs
elided 665 and 331 checks and retained 1,049 and 161 respectively.
The repository run at f70677d1e7 passed 22/22 caps tests and issue
format, then stopped at “LLP references and metadata: spawnSync
python3 ETIMEDOUT” and “Gate exceeded its 60-second budget.”
It reported “2 check(s) failed in 60.02s.”

An independent run of shared/oracle/consumers.py read lower's
design/oracle/private.jsonl and CLI's bake/oracle/vectors.tsv.
The 176 role cases checked the packed ID, count and canonical
bytes or absence. The 68 admission cases checked their role IDs
or absence. This does not claim the subsequent lower policy check.
All 244 passed on optimized native, ASan and UBSan, Pilot and Wasm
(1,071 of 1,471 Lean sites approved). Reversing the bare-key
condition caused 37 failures.

For CLI, the three-slot graph supplies direction from the root
and font size from the middle slot. The leaf uses the published
loan. The 48-byte header starts with all four font bytes set to
255. The test checks both properties and restores the header
through ks_style_node_ref_layout. It then calls the actual
cli_layout_text from the consumer's join, with the consumer's
providers, and checks every output byte and one guard byte.
All 96 cases matched on all arms and Wasm (586 of 790 approved).
Changing the direction shift and the header offset separately
caused 96 failures each. The helper used the local integration
tree at 03cc742837. These are supplier tests, independent of
the consumers' adoption decisions.

The new Rust-free eleven-module build produced a 1,243,432-byte
archive and a 1,247,305-byte Wasm module. The repeated repository
check at e0a52301a0 passed in 56.83 seconds. It checked 22 caps
cases, issue formatting and 2,305 references in 337 LLP documents.

### Integration at aa4e82d684

The consumer check still passed against the new design and CLI fixtures,
with the same 244 lower and 96 layout results. The three mutation runs
failed 37, 96 and 96 cases respectively. The motion publisher supplied
four new K files and a libm notice, copied unchanged under
vendor/motion/shared. The upstream sibling clients passed four style
tests and three slot tests on native O3, ASan and UBSan, Pilot and
Node. Their Wasm builds approved 518 of 945 and 154 of 248 sites.
The linker's existing calls use the original vendored parser bodies.
The new sibling APIs supply parsing and row projection. They do not
settle the open storage and sampler lifetime requests in NEEDS.md.

The numeric provider changed piece.lsrk and added NumAction to
records.lsrk. The link does not use piece.lsrk. The only difference
in the joined source from the running integration is the additional
NumAction declaration. Both provider files are byte-identical to
the merged copies.

## Relative row ownership

The stock fixtures in oracle/relative_cases.rs record 64 masked
copies, 100 relative equalities and 80 resolved writes. The full
256-bit inputs also check that the unselected source remains
unchanged. Distinct units identify which side supplied the row.
The setter probes include rejected pixels, opposite zeros, NaN,
infinities and an unchanged value. The first fixture draft used
the parser's ordinals for equality. The committed fixture uses the
published KsRelativeEntry order and the same Rust comparisons.

The copy plan keeps a destination slot or requests a source clone.
It consumes the two sorted row lists together. Resolving pixels
uses a separate value transfer so it never drops and reacquires the
authored expression. This preserves the original final state. The
lifetime of an intermediate Rust clone is outside the comparison.
The typed codec, equality of interned expressions and typed payloads,
and final ownership of their Rust references remain external.

The first imported short-buffer test returned false on every arm.
num_bytes emits a whole suffix or none. A five-byte buffer for
1.25px lost the p. The writer now stages the whole spelling and
copies the exact available prefix. The first replay also used the
reserved name out (LSR0002). Two retained immutable slice loans in
the refusal tests blocked edits with LSR1003. The probes now lend
a separate empty buffer and use temporary mask loans.

The first sweep disabled the arm advancing the old table. The
mutated native process stopped making progress and I terminated
that run with exit 143. The merge now stops after at most 256
distinct schema bits. The fresh sweep refused 39 of 40 changes
with no timeout. The remaining change is equivalent because of
the absent-tag return immediately above it. See the shared ledger.
All 36 focused tests passed on optimized native, ASan and UBSan,
Pilot and Node. Lean approved 287 of 420 sites on the Wasm test
module. All 14 deterministic changes were detected.

Before the explicit iteration bound the disposable adapter matched
244 relative rows, 800 change masks, 741 tree cases and 3,478 lengths
cases. It passed 153 style tests and 30 dependent SVG tests. Skipping
the copy plan or equality changed the output. Skipping the pixel
writer or resolution protocol aborted the fixture. See the joined
check for evidence on the final source.

[observed] In the first generated comparison, the stock setter
rejected calc(1em + 2px) with WrongKind for FontSize and expected
“nonnegative number”. The fixture checks both rejected em forms.
For admitted font expressions it uses calc(50% - 7px) from the
tree suite and the same formula with 8px. Seed 5e1ec7ed supplied
one million inputs to each operation on the bounded merge. There
were 777,761 nonempty copy results, 109,756 equal option pairs,
701,326 changed rows and 249,526 explicit LineHeight spellings.
The public iterator, equality, setter outcome and spelling agreed.

## Position-try measurement on 463ab86fdb

[observed] The clean benchmark on compiler 3214567e used nine
rotating, reversed pairs of 140,000 parses, canonical writes and
drops after 7,000 warmups. All seven answers and the checksum
4,200,000 matched in Rust, the K adapter and the repeated Rust
control. See [raw samples](baseline.json). Median elapsed times
were 19.313 ms in stock Rust, 14.706 ms in the adapter and 19.917
ms in the control. Median peak RSS was 2,244,608, 2,260,992 and
2,293,760 bytes respectively. The median paired time change was
−23.70%. The first Rust sample took 33.905 ms on a shared host.
This measurement covers only position-try and says nothing about
the cost of copying a relative table or traversing a tree.

## Callback consumers after the storage integration

[observed] At 88467f33c8 the aggregate includes 16 groups. Four
completed rows left the waiting ledger. The root evidence and timing
above refer to the earlier 463ab86fdb tree. The current full check
encountered both the environment zero Counter mismatch on Python 3.9.6
and a calc input digest mismatch. See [group decisions](LEAD-NOTES.md).
Neither group check has been skipped. This run cannot certify the crate.

[observed] The inset consumer passed four tests on optimized native,
ASan and UBSan, Pilot and Node after Lean verification. One of 40
changes survived. An inset never executes the segment-only link check.
A non-segment dimension in the CSS writer distinguishes the other
initial survivor. The role consumer agrees with 48 live Rust results
for the empty session, 44 single-role sessions and three combinations.
A first sweep accepted printing wire text in place of a platform
color's web appearance. A new case expects the web spelling. All 51
tests passed through both targets and the selection fault failed 48.

[observed] Six validation tests passed on the same targets. Reversing
the six-component matrix guard failed one. The checks distinguish
validity from finiteness. A negative animation duration returns status
6 and is finite, even if a later keyframe contains infinity. Moving
the infinity into a value in an otherwise valid animation returns
status 24 and fails finiteness. This follows the validation order in
the vendored motion functions. These import tests exercise the shared
API. The group adapters still determine the per-path rung.

## Clean validation at 292e5ee115

[observed] The archive passed 2,187 tests on each native arm and in
Node. Lean approved 8,474 sites on each production target and retained
3,870. The root detected 235 targeted changes. The stock suites passed
153 style and 30 SVG tests. The integrated compile then failed E0061
at the two environment calls to calc::bridge::flattened. The K-only
build cannot see that Rust error. See the [integration requests](LEAD-NOTES.md).

The stock scratch crate accumulated generated examples during input
collection. The pinned style crate has no examples directory. Cargo
test rebuilt the generated examples after removing the temporary
stock accessors. The next check moves that scratch directory aside
during the stock tests only. Four staging probes covered both normal
return and an exception, with and without a pinned examples directory.
The original command and test filters are unchanged.

## Retained colors and motion validation

[observed] At the 22:11 Pacific fetch, 31a620780c remained the
integration tip. A native and wasm32 Lean build including the
wide_values client implementation took 271.69 seconds on the shared
host. Four import tests passed on the three native arms and Node.
The stale generation mutation failed one. A retained value survived
slot reuse, two separate capacity failures preserved both arrays,
and settling twice reported two changes and then zero.

For the validation sweep, `shared/oracle/isolated.py prepare` splits
the actual imported API once around a unique, exact copy of the
changed file. It checks byte identity before kmutate copies the small
directory. The fast stage assembles each fault in place and runs only
the K vectors. The survivor stage builds Lean wasm32 and runs Node.
The receipt includes the script, module, client, vendor, compiler and
source digests. Of 40 changes, 39 failed and one exchanged identical
list validators. See [survivor notes](shared/mutation-survivors.tsv).

## Gradient appearance and segment tests

[observed] The existing gradient provider selects the grammar for
interpolation. The ramp additionally needs color_mix. The checked
selection in shared/oracle/color_api.py draws 15 private declarations
from the unchanged vendor/color types, hue and mix files. The join
compares their text with the selector on every build. Keep one
definition of each. When the group provider includes color_mix,
remove this generated selection after comparing both closures.

The fixed cases compare all 250 positions and RGBA values from 12
Rust gradients, including two appearances, stale wide handles, a
missing red component, repeated stops, coincident positions and the
longer hue path for equal colors. The selector also passed two
bounds and link tests. Halving the interior weights failed eight
cases. The new grid UTF-8 case checks a split scalar, a following
enum byte and atomic failure for every shorter output. All 40 grid
and 40 role changes failed. The five wide tests detected 37 out
of 40 changes. The three equivalent bounds appear in the survivor
ledger.

The first sweep left 18 of 40 changes alive. The additional Rust
vectors bring the total to 30 gradients and 556 samples. Authored
hues just outside a half turn exercise the distinction between a
written hue and one reached by conversion. The tests also move
missing components among sRGB, linear sRGB, Lab, LCH, Oklab, Oklch,
HSL and HWB. All 33 client tests pass on native and Wasm. Changing
the interior weights fails 26 cases. Of 40 mutations, 39 fail.
Changing a strict sign comparison is equivalent because the enclosing
guard already requires a difference close to a half turn.

## Scale words and theme measurement

The stock generator writes seven expressions under each of five
columns. It also measures a two-entry alias with and without permission
to read varying values. It asserts the four distinct recorded names,
including two with the same filter bit. The first K replay missed two
terminal expressions because radius values were tagged as pixels.
The schema returns tag 5 for all terminal rows, including the zero
radii. Mapping that tag to ch fixes both expressions. All 35 agree.

The five scale tests and 43 substitution and theme tests pass under
native O3, ASan and UBSan, Pilot and Wasm. The latter include malformed
pool spans and capacities, name collisions, a nested recorder and the
depth-eight alias cutoff. Removing the last column fails seven cases.
The initial 40-fault sweeps left four scale and six variable changes.
New cases reject unitless and unfinished expressions, a mismatched
recorder, the last kind with both flags and a missing fallback after
an unrelated row. Both final sweeps reject 37 changes with no timeout.
The three equivalent changes per file are in shared/mutation-survivors.tsv.
The Rust scope and storage remain live until the lengths group replaces
those call sites. Publishing the operations changes no coverage row.

## Wire mask handoff

The pinned schema uses all 256 bits. The Rust reserved-mask test
therefore exits early. The shared consumer verifies mode 5 against
the all-ones mask and then marks each position reserved separately.
It checks both intersecting and disjoint values. The wire path uses
the landed op 8 decoder for the complete and 32 truncated prefixes.
All three client tests passed on each arm and Wasm. A forced success
on intersection failed two. The first sweep showed that invalid
mask storage needed a short input case to distinguish a late check.
That case now asserts the cursor remains unchanged. The final sweep
rejected 36 mutations. The other four modify parameters unused by
these operation codes and are recorded in the survivor ledger.

## Timeline grammar

The client links one session and verifies another remains unlinked.
It rejects an anonymous-only provider slot, malformed UTF-8 and short
value storage. Its generator runs 30 cases in a new Rust process before
and after linking twice. K matches both states, the CSS and the length
request for each successful parse. The 31 tests passed native O3,
ASan and UBSan, Pilot and Node Wasm. The targeted removal of view
insets failed four cases. All 26 possible selector mutations failed
at the fast stage. The owning session serializes link edits.

The first selector name sorted between calculation and computed.
Three existing documentation lines then appeared in the timeline
import instead of the calculation import. The module digest caught
the difference. Selecting `animation` orders the new source ahead
of both files and restores the original calculation bytes. The
expanded 32-case client also parses the same anonymous view in two
independently linked sessions. It rejects all 26 changes.

## Clean archive at dfb49c93b9

The complete check ran to the final group gate. Style and SVG passed
153 and 30 tests each on stock and on the integrated overlay. All 16
provider comparisons, 1,114,112 tree queries, 367 forced call skips
and five changed storage answers passed. The 43,798 vector run passed
2,187 tests on each arm and Wasm. Lean approved 8,773 sites and retained
3,928 on each target. The failed environment and calc receipt checks
still prevent aggregate publication. LEAD-NOTES.md gives both actions.

## Calculation table owners

The calculation key is the encoded byte sequence in an Arc. The shared
implementation uses the group's six-word index and its checked growth,
new identity and retirement operations. The FNV-1a declaration is taken
from the vendored base 007 checksum source. The test harness compares
its declaration and body byte for byte before the consumer checks.
Equality compares every byte after matching hash and length. The table
owner supplies synchronization and stable storage for keys and payloads.
The API covers byte keys. Other Rust types with custom Eq and Hash
still need a canonical encoding or those operations at their boundary.

Twelve stock sequences of 48 operations compare identity, first payload
and Arc strong count through acquisition, duplicate insertion, release
and stale lookup. The client checks empty indexes at the end. Separate
tests exercise delayed cleanup, slot reuse, a forced hash collision,
saturated counts, capacity and truncated owners. The first sweep
exposed missing checks on growth with a live duplicate and the slot
zero sentinel after a full-table refusal. Both are now tested.
All 17 cases pass on the three native arms and Wasm. Resurrecting a
zero-count entry fails 13 cases. The final sweep rejects 37 changes,
with three redundant guards in shared/mutation-survivors.tsv.

## Border colors and helper imports

The border selector owns the inset choice and the table result. It
preserves a profile handle, resolves ordinary fallback colors and uses
the effects shade on each half. For live wide colors it converts the
unrounded components to linear sRGB and formats both appearances with
the vendored color writer. The reader checks for stale generations
before accessing the payload. The shared wide table decides whether
a hit, sweep, insert or refusal follows. The group still owns the
persistent table, borrowed slices and diagnostic path.

The 24 Rust top and right colors match the K output and its canonical
reparse. Tests include extended-range values, missing components, dark
and light pairs, a stale slot, a full table, invalid spans and both
legacy sides. Flipping the shadowed side fails 25 of 28 tests. The
first sweep identified the missing last-space boundary. The final 40
changes include 38 rejections and two equivalent writer bounds.

Selecting a declaration by name in an exports list pulls in its body
but leaves a private K function private. Six helper names for lengths
and gradients had that limitation. Select grammar_ops with the owning
module. Its public API forwards the verified K implementations and
rejects bad scanner modes, invalid UTF-8 and unknown property rows.
Both independent import tests passed on native and Wasm.

The parser helper client checks property 255 as well as the first
invalid row. It caught 22 of 23 changes. Kind seven is already
refused by the underlying length selector.

## Form controls and effects

The control-size reader resolves each axis independently using the
vendored schema and the lengths group's column policy. The public
Rust method matched 12 controls in six columns at three font sizes,
216 pairs. Switching width to height failed 17 of the 19 client tests.
The 40-fault sweep rejected 38. Two edits affect the missing metric
name branch. All four names are present in this schema.

The effects selector preserves the timeline flag. Native parsing
works before linking. An unlinked web read leaves the buffers intact.
The 24 stock cases compare admission, filter count, clip kind, path
segment count and URL size. A separate test covers short buffers.
All 25 cases pass on native O3, ASan and UBSan, Pilot and Node Wasm.
Testing the timeline flag instead fails all 25. The fast sweep
rejected all 40 changes.

## Text inheritance and build requests

The Rust generator captures the callback masks for text and paragraphs
and applies two ancestor selections in order. K matched 36 cases across
both directions, six text alignments and three height forms. Own rows
also exercise unitless height. A missing row outside the requested mask
was added after the first sweep. All 38 cases pass on native and Wasm
and all 40 final changes fail. The physical alignment declaration
is copied from the vendored schema enums and checked at replay time.

The build selector packages a request and its path in one step. A short
buffer can be retried without advancing the state. Both request tests
passed under native O3, ASan and UBSan, Pilot and Node Wasm. They cover
the four registrations, read, generation, environment, publication,
all four diagnostic paths, stable terminal states and cancellation.
Of 38 faults, 35 fail and three have equivalent path bounds.
The host adapter still executes filesystem and environment operations.

The clean combined run at 3948ffc5c0 passed all 22 shared clients.
Native and Wasm Lean approved 8,837 sites and retained 3,974 each.
Both stock and integrated suites passed 153 style and 30 SVG tests.
The 235 root faults, 367 skipped calls, five changed answers and
1,114,112 tree queries passed. The final result remains a failure
because environment and calc still reject their local receipts.

## Remaining web grammar registrations

The shared CSS selector dispatches both shadow and both rotation
grammars, corners, backdrops, palettes and strokes. Native parsers
accept input before linking except for the backdrop grammar.
Each client first checks refusal in an unlinked web session.
Forty-eight stock cases check counts, angles, axis components,
roundness, stroke width and failed parses. The extra guard case
checks preserved session bits and invalid color spans. Native O3,
ASan and UBSan, Pilot and Wasm passed all 49 tests. Confusing
palette registration with stroke failed four cases. The fast stage
refused all 40 changes without a timeout.

## Measurements for SVG properties and paths

The shared selector combines the viewport stage with calculation
substitution and evaluation. Local percentages and window units use
separate bases. Six measurement declarations come from the same
svg-parse snapshot used by the path grammar. The check compares them
against that snapshot after removing host exports and trailing comments.
Seventeen Rust rows cover attribute text, four dimensions on five
bases, and five paths at six authored lengths. An additional K case
exercises comparison, viewport, inset, absent segment and short stores.
Native O3, ASan plus UBSan, Pilot and Node Wasm passed all 18 cases.
The ratio reversal failed five cases.

Five of the first forty faults survived. A capacity test now uses
exactly six calculation words and three stack slots. A short segment
and an exact fit exercise both bounds. The cubic from zero through
(1,0) and (0,0) to (1999998,0) has polygon length 2000000 and chord
1999998. Its difference is exactly the subdivision tolerance.
The fast stage refused all forty on the revised vectors.

## Named ranges and zero signs

The range client records the Rust resolver's call sequence as well
as both output bit patterns. The first generator refused every parse
until it linked the timeline grammar. It now links before parsing.
Ten declarations with four presence masks exercise no names, one
name on either edge, two names, repeated names, different answers
to the same name, absent answers and end clamping. The default K
resolver takes measurements by call number and uses the timeline
group's range math. Applications with a custom resolver can still
respond separately to the two requests.

Two extra cases check all sixteen sign masks, valid and invalid zero
probes, truncated replies and absent measurements. All 42 tests pass
native O3, ASan plus UBSan, Pilot and Node Wasm. Always using the
first geometry failed eleven. Dropping the second input bound check
survived with nine words because the inner function also checked
its input. An empty measurement slice with only the second name
available exposed the bad slice start. All forty faults now fail fast.

## Bound family entries

The lengths group's member scanner and key writer now feed a shared
stack table. Quoted generics remain family names. Unquoted generic
names fold ASCII and normalize the Apple system alias. The type path
keeps the exact bytes between size and family. The 24 Rust comparisons
include stack IDs 0 and 65535, Unicode spacing, internal spaces, a
quoted comma, absent stacks and unchanged values of other kinds. One
extra test checks withheld publication after failure, slices, invalid
UTF-8 and corrupt rows. All 25 passed on native O3, ASan and UBSan,
Pilot and Node Wasm. Incrementing the stack ID failed 15 cases.
The fast stage refused all 40 changes.

## Clean check at 76aa43df4e

All 29 shared clients passed. Lean approved 8,939 sites and retained
4,010 per target. The 2,187 tests on four execution paths, 235 root
controls, 367 skipped calls and five altered storage answers passed.
The overlay matched 153 style and 30 SVG tests and all 1,114,112
queries on 4,352 trees. The combined run exited 1 at the final group
gate for environment and calc. The same two receipts remain outstanding.
The K-only build with both geometry and ranges at 0f534a6494 passed
in 46.93 seconds.

## Diagnostic formatting and transport

The generator captures the actual pinned diagnostic function's stderr
in child processes. Its three format literals are checked against the
role and wide color call sites. A fourth case accepts arbitrary borrowed
UTF-8. Thirty-two captures cover empty and multibyte strings, line breaks,
u32 coordinates and padded lower-case hexadecimal IDs. The K client
delivers three bytes per write and interrupts each one, including the
newline. A separate test covers failed lock acquisition, zero progress,
over-reporting, cancellation and invalid UTF-8.

All 33 passed on native O3, ASan plus UBSan, Pilot and Node Wasm.
Changing the newline decision failed all 33. The fast stage refused
all forty mutations. This covers all three internal format sites.
A caller with its own opaque Rust Display implementation still needs
the chunk interface in lib.lsrk. Only the host can perform actual I/O.

At f2b8af1173 the native and Wasm joined build passed in 43.81 seconds.
The repository check passed in 18.71 seconds with 337 LLP documents,
2,475 references and no errors.

## Typed equality for inherited child rows

The stock generator projects the twenty inherited child fields into
ordered scalar loans, with discriminants and lengths. Eighty row pairs
cover default, changed, equal-to-self and reverse comparisons. Rust's
RowValue equality agreed with the original InheritedStyle mask on every
case. K compares both individual projections and the complete 63-slot
compact view. The storage group's existing comparison still handles the
other 43 inline values. K distinguishes absent arms and actual colors,
compares both signs of zero as equal and reports NaN as changed even
against itself. No source-column number is a proof of equality.

Native O3, ASan plus UBSan, Pilot and Node Wasm passed all 82 tests.
Accepting matching payload handles failed 54 cases. Six initial faults
survived. New cases include asymmetric bounds, unequal field counts
and the last variant. Of forty changes, 39 now fail fast. The remaining
offset comparison rejects the same end position as the next guard.

The style ledger now publishes 111 shared data entries and 63 named
callback entries. All 31 open entries concern dependencies in NEEDS.md.
These counts describe the interface. The integrated group adapters
still retain child values, comparisons, callbacks and direct writes.
No file advanced in the aggregate from publication alone.

## Reference counts on typed block edits

The hold_rows selector composes the existing scalar block functions
with KsRows child holds. A physical column owns one reference. Sharing
a block leaves its children alone. A detach stages all replacement
holds and undoes the prefix in reverse on refusal. Releasing the last
owner checks repeated handles before dropping any of them.

The reference model uses Rust Arc arrays containing optional Arc
children. Twelve runs of 48 edits compare selected values and all
block and child reference counts after every operation. These are
ownership model tests. The original generated style still uses its
host Arcs. Two additional tests cover invalid owners, stale slots,
overflow, insufficient free blocks and repeated children. All 14
tests passed native O3, ASan plus UBSan, Pilot and Node Wasm.
Disabling detach failed 13. Three bounds and error priority changes
survived the first sweep. The additional stale-slot cases refused
all 40 changes on the fast stage.

## Immutable field storage and comparison ownership

The K field pool uses first fit over stable, nonmoving descriptors.
Each advance crosses an occupied range. One descriptor must be free
at entry, so the table length bounds the search. A zero reference
count leaves the occupied range reserved until its nested comparison
holds are retired. A failed acquisition unwinds the earlier holds
before any payload word changes. The interner and child table remain
exclusive across retirement. Kept color owners are independent.

Native accepted the original loop. Lean rejected the Wasm cutpoint in
ks_row_payload_create and then in the test client. Separating rollback,
field copy checks and the per-step count checks preserved the guards.
The original Wasm failure is recorded in the lane's BLOCKERS.md.

Eight traces of forty edits compare K counts with Rust Arc snapshots
of the pinned comparison table. Three additional tests check missing
or repeated identities, bad indices, late release and exact capacities.
All 11 tests passed native O3, ASan plus UBSan, Pilot and Node Wasm.
Retiring a live payload failed nine cases. Of six initial survivors,
the added index checks caught three. The other three are equivalent
under the documented exclusive index contract. See mutation-survivors.tsv
under shared for each proof.

## Typed comparison in the joined adapter

The combined scratch overlay projects all twenty inherited child
fields and calls ks_style_props_typed_equality. The schema template
still transports changed bits to ks_storage_delta. The StyleProps
patch path uses the same loan for 13 matching RowValue variants.
Unsupported variants keep the previous Rust fallback. The standalone
group and the frozen record declarations are unchanged.

With bindings from the clean 78d85939e5 native build, the generator's
80 child pairs reproduced the stock vector bytes through the adapter.
The generated schema contained twenty child calls. Substituting the
default answer for the K equality call aborted the example at its
first disagreed row with an assertion failure. The full root gate
also compares the bytes and includes that example in the skipped-call
audit. The typed field buffers are temporary Rust transport. The
source objects and their lifetimes remain the group's responsibility.

## Retained relative allocation

The font_math selector uses storage's sorted merge, packs its raw
factors in the field pool and pins comparison identities before
publication. The storage and lengths codes for Em, Viewport and
several text units differ from Rust declaration order. EXPORTS.md
records both. A retained FontMath slot yields a 64-bit identity.
The original input's loan position is no longer needed.

Forty comparisons with Relative::copy cover two sorted sources, mask
boundaries, removal on a selected absence, signed zero, infinity and
NaN. K preserves the original factors bit for bit. The owner tests
compare reference counts after publication and retirement, including
refusal on a short scratch buffer and an unknown ID. The first Wasm
client needed a separate validation helper to pass Lean's cutpoint
check. All 43 cases passed native O3, ASan plus UBSan, Pilot and Node
Wasm. Zeroing the factor failed all forty stock comparisons.
The first sweep missed three faults. A full 256-row allocation with
argument 255 caught two. One equivalent end guard remains.

The isolated integrated run of the typed child adapter passed
153 style and 30 dependent SVG tests with the unchanged suites.
The negative comparison probe failed as expected.

## Style ID and mask queries

The field_ids selector reaches sc_style, sc_mask, sc_has, sc_set and
sc_next in the existing schema snapshot. No schema file changed. The
block filter uses the storage group's slot and width tables. Of 256
slots, 128 are ordinary, 69 cold, 58 rare and one animation. The
schema ordinary mask also includes the cold and rare slots, so its
population is 255. The sole separate field is at bit 111.

The Rust comparison reads the codec and five flags of all 256 IDs.
It enumerates ten masks and checks all four block intersections in
schema bit order. Native O3, ASan plus UBSan, Pilot and Wasm passed
27 tests. Using the animation block's width everywhere failed eight.
The initial sweep missed three redundant guard changes. The provider
already checks sc_child bounds before indexing. Dropping the duplicate
outer range check made its sentinel the single failure path. The
new client also probes 0xfffffffe. It refused all forty faults.
The Rust type and public schema import requests remain in NEEDS.md.

The clean build at c7201725e6 passed in 58.21 seconds. The repository
check passed in 33.39 seconds with 337 docs, 2,475 references and no
errors.

## Callback index verification

Five earlier callback entries already had documented K providers
but were missing from shared/callbacks.tsv. The index now lists all
63 operations, including theme resolution, scale, computed node rows,
control starts and resolved property installation. The joined check
matches each published callback to one public function in its named
selector. A scratch copy accepted the complete mapping and rejected
a removed row, a duplicate row and an entry pointing to a missing
function. The aggregate still matches the 80 paths in the group ledgers.

The clean 1e3b39e8e9 joined build passed in 55.99 seconds. The
repository check passed in 21.80 seconds across 337 documents and
74,593 files with 2,475 references and no errors.

## Ledger consistency after the last three group merges

The published data index had 111 entries and 130 record links.
Twenty-five totals still described the earlier handoff. Six totals
in NEEDS.md also changed, including the completed substitution file.
The refresh in oracle/style_ledger.py now takes those numbers from SEAMS.tsv
after resolving paths against the individual group ledgers. The
assignment, usage notes, record declarations and claim strengths
are unchanged. An immediate repeat produced identical output.
Simulated completions removed the finished file from both tables
and required review of a provider losing its last caller. The check
also refused a nonexistent record and an unrecognized index entry.

All 122 vendored K files from schema, color, motion, num and svg-parse
are byte-identical to the upstream copies at 31a620780c. The separate
shared/oracle/consumers.py check replayed 244 role and admission cases
and 96 CLI text cases on native O3, ASan plus UBSan, Pilot and Node
Wasm. Lean approved 1,071 of 1,471 and 586 of 790 sites respectively.
The three changed providers failed 37, 96 and 96 comparisons.

## Combined timing at ead0dc7224

The clean native and wasm32 Lean build took 35.89 seconds. A fresh
`./check.sh bench` used the release production library without tracing.
All seven outputs and the checksum of 4,200,000 matched the earlier
run. See [baseline.json](baseline.json) for the raw measurements.
Each sample covers 140,000 position-try parse, canonical display and
drop operations after 7,000 warmups. These are median wall times and
median peak process RSS across nine matched triples.

| Path | Time (ms) | RSS (bytes) |
|---|---:|---:|
| Stock Rust | 15.305 | 2,228,224 |
| Integrated K | 10.119 | 2,211,840 |
| Repeated stock control | 15.301 | 2,228,224 |

Per pair the median time change was −34.65% with a range from
−41.44% to −24.86%. Repeating stock gave −1.63% with a range
from −4.50% to +2.75%. The full verification job was active on the
same host. These samples describe the fallback parser, its ABI and
the returned Rust string. They cannot establish timing or memory
parity for the rest of the style crate.

## CLI loan at 2eb275736a

The request for 632 lines of contract/cli is already served by
[computed.lsrk](shared/linked/computed.lsrk). The published operation
is unchanged since 024f582ee6. The 1,684 waiting lines include the
local style tree. After the storage handoff the first consumer run
stopped at `AssertionError: storage` during source selection. The
writer had moved twelve ledger rows to the root. Matching those
assignments there and keeping aggregate.csv separate restored imports.
The same consumer command replayed all 96 CLI layout fixtures and
244 lower fixtures on native O3, ASan plus UBSan, Pilot and Node
Wasm. The two incorrect computed loans failed every CLI case. No
change to caller sources, layout or producer operation was needed.

The shape group completed three more files. Six published operations
or records have no remaining waiting path. The parent now installs
the storage continuation after the relative overlay and references
the group's basis trials from the parent inventory. The num text
provider was copied unchanged from the merged numeric crate.

## Integration checks at 35e5e6c07e

The archive passed `./check.sh build` in 53.03 seconds. The paired
Rust overlay passed 153 style tests, 30 SVG tests and 80 inherited
comparisons. Skipping typed equality failed on a changed pair. In the
first additional setter experiment Cargo refused to change the stock
lock file. Preparing the stock generator as in harvest() fixed the
scratch setup. With offline locked builds, the 256 IDs and seven pixel
values produced identical output for all 1,792 cases. Skipping the
new storage resolver changed the output. The repository check passed
22 capability cases, issue formatting and 2,549 references across
337 documents.

The new join invalidated the original script and vendor directory
digests. The only change to the old sweep drivers was the assignment
lookup in groups.py. The receipt now also covers style_ledger.py.
The [comparison](shared/oracle/sweep-rechecks.tsv) names the previous
and current receipt digests. All thirty originals verified in the
clean ead0dc7224 tree. Twenty-two emitted API files matched byte for
byte. The font_math difference was only comments and blank lines.
These 23 retained the original trials. All clients, vectors, selector
bodies, records, compiler digests and pins matched.

Seven emitted K programs changed in executable code. Replaying those
programs with kmutate --fast, two jobs and 40 faults each refused 273
of 280 faults. The seven existing equivalences in insets, variables
and scale recur at the same sites. The isolated programs reproduced
the full selector bytes. Scale used the focused source builder. The
unchanged programs passed first, and no fault timed out. Recomputing
all thirty inputs and trial digests then showed zero differences.

## Reusing byte-identical fixed controls

The full run at 6ab7165a73 repeated negative controls even for a
group where every generated input was unchanged. The numeric provider
changed the directory hash. The earlier controls still matched the
complete programs for properties_text, lengths, wire and tree. I
stopped that run during properties_text. It had already passed nine
group checks, and environment and calc had reported their failures.

For the next run, oracle/refusals.json records the nine finished
group results (413 named faults) from their joined logs. For 660
other controls the exact generated positive and negative units,
vectors, scripts, verifier, names, test arms, compiler and pin all
matched the measured earlier input. Their original source commits
are retained. The new vendor digest and former vendor digest are
both recorded. The 107 rows controls and 59 controls in six root
sets had different inputs and were left out for a new comparison.
No environment or calc result was carried. The refusal verifier is
unchanged. It always runs a fresh positive control before checking
the complete input digests, and requires a fresh negative comparison
on any difference.
