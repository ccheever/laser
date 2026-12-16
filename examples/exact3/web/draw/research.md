# Drawing experiment

[Observed] The two earlier layout examples use private arenas, fallible
push and an explicit publication step. Here a synchronous job owns the
intermediate buffers. Each hook consumes the previous result so that a
hook introduced by the runtime string can satisfy or duplicate a later
anchor. The returned length commits a byte prefix. A domain error commits
only the diagnostic. Allocation refusal leaves no result. There is no
cross-call reference or outstanding job. Base 006 provides UTF-8 validation
and search. The events replacement helper is local to draw until the events
provider offers an equivalent entry point.

[Observed] The first benchmark pairs 500 viewport turns on mutation.js
per sample with exact output checks. Rust builds the reference body with
rustc -O and K uses release with Lean. See bench.json for alternating
samples. K scans and copies through four arenas, validates both inputs,
and crosses a generated slice binding. Rust accepts already valid strings.
Peak child RSS includes launch overhead. Neither figure isolates allocator
traffic. These shared-host observations establish no shipping parity.

## Layout

[Observed] Base 006 supplies JSON string quoting, unquoting, the typed token
reader and SHA-256. K stores a record header followed by scalar fields, and
uses an independent list depth. This avoids recursive calls on checked types.
The list's fixed header is eight bytes regardless of item width. Version two
uses the original signature bytes for the seal, while version three uses the
canonical declaration. The Rust oracle reads the same SurfaceType values and
projects them to a transport buffer in declaration order. It reads private
methods through an unmodified module body with a sibling test function.
The layout entry consumes Contract facts. The Rust mapped compiler and
source map remain upstream. K decodes list nesting with a frame stack, skips
unknown fields with base_skip_field and grows the skip buffer on demand.
The signature reader permits empty and colliding record fields from a
module, while checked calls reject them. Rust's Debug escapes differ from
JSON. oracle/unicode.rs generates transition points from every Unicode
scalar under the pinned compiler. The check compares that table to the
committed K literal. The audit exposed malformed signatures beyond
untagged tuples. The visitor now gives the enclosing list error for the
short record and matches the new version, variant, delimiter and escape
vectors. Typed messages and source positions can still differ. See [the witness](repro/drawing_layout.lsrk).

[Observed] The first combined mutation run stopped with AssertionError
because the mode selector also appeared in the new comparison dispatcher.
Restricting the edit to the intended hook call restored a unique target.
The rerun refused all seven edits. The initial bytes sweep survived changing
the allocation failure return. The small-budget test now covers that branch.

## Module

[Observed] 94 module comparisons include the pixel fixture from
commit-window-drawing, corrupt exports, memory declarations, custom
sections, start, active and passive data, extended arithmetic and a
signed offset interpreted as a u32. K parses core section framing, selects
ABI declarations, evaluates i32 expressions with wrapping arithmetic,
checks available space and strips custom sections into a private arena.
The type reader follows typed reference indices and non-i32 global
initializers. Two SIMD vectors initially failed because the upstream
reader rejects the opcode. K now reports the same hexadecimal offset.

[Observed] The second audit found that the reader refused valid modules
with an explicit recursion group or an `i31ref` global (the adapter then
panicked). `module::check` reads types with wasmparser 0.228's
`into_iter_err_on_gc_types`: a group must hold one final function type
without a supertype, otherwise the error names the group's offset. K now
does the same and writes the same text. Non-i32 globals are skipped over
every constant operator the 0.228 validator admits ahead of that refusal
(i32, i64 and float constants, i32 and i64 add/sub/mul, `global.get`,
`ref.null`, `ref.func`, `ref.i31`). `any.convert_extern` and
`extern.convert_any` are not constant in 0.228; a vector written with them
came back from Rust as a validator error. `wat` writes `sub final` without
supertypes as a bare `0x60`, so three vectors splice the explicit forms in
as bytes. A seeded binary grammar (oracle/module_grammar.rs) now compares
one million validated modules on every byte; on the pre-fix reader it
finds 861,884 differences.

The trial does not replace wasmparser's general validation. Calling the K
reader alone on arbitrary bytes does not certify a safe module.
Cargo panicked with “did not find features” for an isolated build of wat.
The working harness takes the exact locked dev dependencies from Cargo's
JSON output for the original commit-window-drawing test binary.

## Transport and selection

[Observed] The browser templates are committed K byte literals. They
include the original pixel alternatives. Base 006 provides base64 and
byte comparison. Local K implements selection, inline script escaping,
drawer ordering, registry slots, hash composition, paths and asset
bundling. The carrier harness exercises both transports with one and
two modules, reversed order, both output modes and runtime escaping.
The first harness attempt received “Keep the drawer inside the app”
because the resolved file had a physical path under the scratch symlink.
The harness now passes a canonical app root to the stock reader.

[Observed] Loop-local arenas triggered LSR1005. Extracting a helper per
row made each scratch allocation local to a single call. The adapter
passes names and checked types, owns the host path resolution and reads,
and applies the returned deltas. It still lends manifest fields from
Value, stores Rust maps and dispatches region and census callbacks.
K selects the fields and nominated calls and checks missing and named
signatures. The route callback once ran for every node. The bridge now
preserves the original short circuit for unselected nodes.
The trial uses the original web publication owner. General Wasm validation
still precedes the K ABI reader. The original drawing hook test and all
assigned integration test sources are kept verbatim in scratch.

[Observed] Path containment formerly came from Rust starts_with. Rust now
encodes Path components separately. A length-prefixed component stream is
prefix-free at each component boundary, so web_draw_path can compare
the app stream to the beginning of the file stream. The comparison
requires resolved paths and the same host encoding on both sides.
The host constructs the provenance key from the remaining components.
Site formatting now takes u64 in both the scope and child emitters.

## File effects

[Observed] The first linked adapter dispatched both filesystem operations
itself and consulted K for individual conditions. That let it choose the
next operation. The revised adapter passes operation results to a job
in effects.lsrk. The job issues the requests and commits one read after
checking serial, epoch, slot, count and the fixed page declaration. The
output remains provisional until module admission. Its per-row serial
uses twice the slot plus the operation number. The job stores no borrowed
pointer. Domain failure leaves a diagnostic for publication. Replaying a
completion with space for that diagnostic avoids a second read. Neither
the original synchronous API nor this test bridge exposes a late OS
operation. Cancellation and duplicate delivery are exercised directly in K.

[Observed] A scratch workspace was reused by Cargo while work on this
harness continued. A hand invocation of rustc using the old flags then
reported E0463 for draw_ffi. The public oracle must acquire its flags by
building the untouched source tree before relinking the scratch adapter.
The isolated module reader could still generate the extra high-heap row
using the original private source. The vectors stage checks the whole
file against the original crate.

[Observed] A separate focused adapter check passed its Rust cases and
all skip trials, then Cargo lost the draw_ffi search path while a stock
build used the same target. The dependent exited 101 during compilation.
The [failed output](oracle/failures/overlap-dependent.txt) is retained.
Run one check at a time against a given Cargo target. Only the K mutation
workers run concurrently with the integration in the full check.

[Observed] The shared disk filled while Cargo was linking caltrain-home
during the pre-audit check. The [build log](oracle/failures/draw.txt) records
the error. The linked stage was repeated in the same scratch tree after
space was available. A documentation commit changed the first line of
the generated binding. At the time, the recorder compared the bytes
after that line, which still included the build path. The current binding
digest covers the full generated Rust body after the comment header.
The same body built in two different scratch paths gave identical hashes.
The earlier disk interruption is recorded in the history of evidence.json.

## Seams (json-value, publication-files)

[observed] The adapter used to walk the manifest `Value` and insert into
the two publication maps itself. Now it passes `serde_json::to_vec(manifest)`
and `shared/adapter/file_map.rs::flat` of each map. manifest.lsrk reads
the bytes with base_pull: the keys, then for one row the field framing
that web_draw_manifest already consumed. publish.lsrk imports `WebFile`
and `web_files_*` from shared/file_map.lsrk (not copied) and inserts with
BTreeMap::insert semantics. web_drawing_publish shares one bundle builder
with web_drawing_emit (carrier.lsrk `web_draw_emit_bundle`).

[observed] Evidence: 199 harvested vectors (185 manifest, 8 input, 6
assets; commit de6e57aa3f's message said 223, which counted the 24
private tests of that replay) on the three native arms and on wasm32,
where `wasm.mjs` makes 223 manifest, 16 input and 12 assets calls with
short-buffer retries; the
generators compared 1,000,000 manifests (2,353,036 rows), 1,000,000
inserts and 1,000,000 publications with 0 differences (448 s, 3 MB, of
which publications take 0.45 ms each, dominated by rebuilding the carrier
script); focused rung 3 passed draw 21/21 and dependent 7/7, and the
skip trial of each of the four new entries failed a test.

[observed] Number tags: serde_json writes a nonnegative integer Value
as digits, a negative one with a sign and any f64 with a fraction or
exponent, so base_pull tag 9 is exactly the case where `as_u64` answers.
The generator includes 2^32, u64::MAX, -0.0 and 1e300 to hold that.

[inferred] Cost: each insert now copies the whole held map out and back
(flat, K, unflat), O(map) per drawer instead of O(log n). The maps hold a
handful of files per app; this was not measured against the Rust insert.

Friction: a named argument must repeat the parameter's name exactly
(LSR0109: `v:` for `version`), `out` is reserved, and `as_slice` needs a
local owner (LSR1003), so helpers take slices rather than arenas.

## Tests and controls

[Observed] The first complete linked run exercised 86 integration targets,
the library and doctests. It recorded 1,033 passed, 51 failed and 250
ignored. The separate focused run included the ignored drawing publications.
The 50 failing test names in the lead's stock exact-static-web control are
all present in the linked failures. That comparison uses the final failure
list from each Cargo target, excluding nested browser processes. It compares
names only. A matching name cannot prove the failure has the same cause.
The remaining world-bundle assertion rejected the scratch symlink. The
same linked binary passed the same test using the physical directory.
The earlier commands and rerun are retained in integration.json as historical
output only. The new comparison and per-target logs come from the full
run in evidence.json.

[Observed] The historical run used the first file dispatch bridge. It has a separate
source digest and join order. The current bridge evaluates the stylesheet
constant with K, checks it against Rust, and passes file operations through
web_draw_file. The focused run logs completed calls, including
short-buffer retries. In a separate process per entry, the generated
binding returns an error before invoking K. The harness requires an
unmodified Rust test that passed normally to fail and checks for the
skipped entry's marker. All 18 entry trials in that revision failed as required. This
control proves the dependency on each entry. With the new path
comparison, all 19 skip trials failed on Update 5, including web_draw_path. A caller could still ignore
a particular field after a successful call.
The dependent is a real Cargo consumer. Its tests do not establish which
drawer operations it reaches.

[Observed] The independent oracle copy logs layout reads, module checks
and hook turns at the original Rust boundaries. It saves inputs and
answers in scratch and deduplicates identical pairs before replay. Some
compiled fixtures carry the physical source directory in their bytes.
Those inputs are regenerated on each host and compared byte for byte
without rewriting their paths. oracle/vectors.tsv contains the portable
corpus. The first capture stopped at the 21-case count assertion. The
hook test lives in drawing in the original tree and drawing::hooks in
the adapter. The common filter now matches the test's own name.
The original native map-body check stays native. Its source is also
compiled inside the drawer Wasm fixture. It has no test of its own.

[Observed] A mutation command launched while the effect file still lacked
a return type reported “the command does not pass on the unchanged copy”.
Another run mixing the earlier joined unit and later tests stopped at
JSONDecodeError on empty compiler output. Both runs were discarded.
The small deterministic kmutate sample is three edits per local production
file, with a fourth in signature and effects. The [initial misses](oracle/mutation-history.tsv) include two test
subset errors. Runtime quoting and template selection share assets.lsrk,
so both groups have to run for each of its mutants. The sweep samples
only a fraction of the available edits. Unexamined branches remain a risk.

[Observed] The first Update 4 sweep found two misses, one in the
string type diagnostic and one in the enum field path. The next signature
sample found a third. The outer decoder masked a successful item read
on a non-pair. See [the recorded edits](oracle/failures/mutations-first.tsv).
The new cases compare Rust's debug strings after JSON unescaping, include
two records differing only in an enum field, and inspect the private
item return. The string mismatch was real. K printed additional backticks.
The new guard also checks the position of missing tuple elements. The
previous short tuple nested in a list has a new Rust vector. The K reader
uses base_ignore to find the outer end when its typed visitor fails.
The Update 5 sample also exposed an untested lexer error path and two
manifest tag and key branches. The new private tests check the saved
lexer error, its position and failure return, and reject tag 3 while
ignoring a numeric extension field with the same length as memory_pages.

## Differential results

[Observed] The unmodified crate reproduced all 583 portable rows.
There are 28 hook, 92 layout, 32 writer-set, 306 difference or seal,
94 module, 6 carrier, 8 runtime, 5 child, 3 request and 9 path rows. The three-arm run adds
21 tests for private state and misuse. All 604 passed on native O3,
ASan/UBSan and Pilot. See evidence.json for the native and wasm32 Lean
counts and short-capacity calls.

[Observed] Generated native comparisons used paired Rust and K calls on
the same input. A refusal here means equal error output. All comparisons
matched. Several operations share inputs. The table counts calls.
The generated valid modules vary a signed heap initializer, expected
pages and the bytes of a discarded custom section. They cycle through
eight templates including passive and explicit-memory data, wrapping
addition and multiplication, a global reference and a start function. They exercise the
drawer ABI under a narrow valid core grammar. The signature generator
mixes valid descriptors, old versions, nested lists, missing fields,
unknown variants, bad trailing bytes and truncated objects. The selection
generator presents both a skipped name and two matching calls. Each
successful generated layout also compares Rust declaration bytes.
These are additional assertions on the layout input. They do not add
a second case to the layout count. Carrier, projection and typed manifest
framing have a smaller fixed corpus. There is no million-case validation
of the full Wasm instruction grammar or arbitrary serde JSON.

| Operation | Success | Refusal |
|---|---:|---:|
| Hook replacement | 272,400 | 727,600 |
| Layout | 1,000,000 | 400,670 |
| Signature | 235,199 | 764,801 |
| Selection | 923,365 | 477,305 |
| Module | 132,469 | 1,268,201 |

[Observed] The separate signature edit study starts from the Number
signature. It uses xorshift32 with seed 0x7d1a96b5, applying one to
three inserts, removals or replacements per input. The alphabet includes
invalid UTF-8. Both implementations accepted 6,693. Of 993,307 refusals,
960,472 had identical bytes and 32,835 had different messages or error
positions. There were no differing decisions. [Observed, 2026-12-16, compiler
3214567e] After the ignored-field and legacy-array fixes found by the
mutation sweep, the same stream gives 980,317 identical refusals and
12,990 different messages, still with no differing decision. This is a different stream
from the reviewer's 38,122 mismatches. The full check records the first
difference and fails on diagnostic disagreements. These inputs are
excluded from the strict table above.

[Observed] In the final seven pairs, median wall time per 500-turn sample
was 203.29 ms for K and 13.94 ms for Rust. K took about 14.6 times as long
on this run. Median peak RSS was 12 MiB for K and 11.25 MiB for Rust. The
process peak gives no evidence that the underlying allocations are equal.
Raw observations are in bench.json.

[Observed] The corrected capture ran all 21 focused Rust tests and
collected 435 calls from 20 tests. These comprised 281 layout reads,
92 module checks and 62 turns. Replay used 113 distinct pairs plus the
same 21 private checks and passed 134/134 on each arm. The second Wasm
pass made 226 calls, including insufficient output space. Each regression
and both commit-window cases supplied at least one captured call. The
two fixture rows refer to their use in those tests, including their
compiled module bytes. The browser, native drawing behavior and entire
outer publication pipeline have no separate K parity claim.

The [three open checks](repro/README.md) run separately from the
portable corpus. All three failed on all three compiler paths. The
large read uses a simulated completion. The other two expected
diagnostics came from Layout::verify and module::check in a private
copy of the pinned Rust modules. The assigned source rows stay partial.

## Compiler audit

[Observed] The pre-change joined source passed laser check with the
Update 4 compiler. The silent findings list did not name this group.
No duplicate declarations, f32 arithmetic, Slice[i64] parameters or
exported arenas were found. The largest local production array in draw
was the 135-word pull reader. The six dynamic comparison sites now use
a bounded loop, including unequal windows and offsets near u32::MAX.
The additional private test passed with the prior corpus on all three
arms. The build compares each vendor file with the latest numbered
snapshot before copying it into the build directory.
