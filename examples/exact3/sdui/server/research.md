# SDUI server findings

The sections through ScreenBuilder are a chronological log. Counts,
timings, dependency snapshots and ownership in those sections refer
to individual checkpoints. The later verification section and the
machine-readable evidence describe the final checkout.

## SDK URL checks

The Rust harness links the unmodified release crate and extracts all 14
calls in first_party.rs. Another 27 boundary cases and 48 seeded cases
cover scheme, authority, Unicode and loopback behavior. K walks borrowed
UTF-8 with snapshot 002 base_scalar and compares spans without allocation.
It parses only the address forms needed to decide loopback. The ordering
of character, authority and scheme refusals is observable. Lean leaves
runtime checks, so mutation refusal and all three executions still matter.
See evidence.json and oracle/vectors.txt. No network was used.

In nine alternating pairs on the shared host, 140,000 calls through the
generated binding took 15.20–16.70 ms in K and 7.67–8.56 ms in Rust.
The extra Rust control ranged from 7.70–8.63 ms. The K call includes the
ABI and UTF-8 scan. The difference cannot be assigned to one cause.
Separate invocations of the same binary peaked at 2312 KiB K and 2332 KiB
Rust. Process RSS includes startup and shared pages and does not resolve
small stack differences. Both operate on borrowed strings. See
oracle/bench.csv and oracle/memory.json. No shipping change is justified.

The workspace's Rust release profile needs panic=abort when linking the
oracle. The initial invocation reported `requires panic strategy abort
which is incompatible with this crate's strategy of unwind`. The runner
uses the matching profile. See the lane BLOCKERS.md for Wasm tool lookup.

## Diagram

K validates IDs before indexing, ranks with Kahn traversal and forward
cycle fallback, emits all three geometries, validates exact-vector records
and encodes DGL1 with exact-sdui-wire. The input carries little-endian
lengths and UTF-8. An absent edge label uses 0xffffffff. A layout result
has the status in the low word and the failing ordinal or byte count in
the high word. Only success publishes the caller's byte and label buffers.
K allocates the temporary scene on stack. Its 9,000 u32 slots cover at
most 64 rectangles, 64 dashed lines, 128 arrows and a header. Additional
label and wire output storage is caller-owned.

All five specs harvested from math_and_diagram.rs and additional tree,
cycle, Unicode, self-edge and bad-reference cases matched. The 120 cases
including URL and kind checks pass Wasm and three arms. Native totals
include five additional engine-wire tests. Six diagram mutants failed.
State coordinates use a local reflected sine series for the bounded
angle range. These byte comparisons sample sizes, without proving the
same f32 rounding for every libc. The Rust adapter translates layout
tags and spans. It has no ranking or geometry. The generic error fallback
for an unexpected vector failure omits the original vector message.

The order file joins intact dependencies. Plain integer field imports
cannot pass the edited scene or wire cursor records between functions.
Vendor copies include engine/wire, kernel/schema, plan, sdui/wire and
vector from Laser 310118ca and base snapshot 002. Only modules listed in
order are used. The native and Wasm checks need no platform shim.

## Math and diagnostics

K builds a checked MathBox tape with a fixed continuation stack. The
lexer, script and matrix ordering, text flattening and rule polylines
run without native recursion. The oracle takes the equations, negative
inputs and proportional measurer from math_and_diagram.rs. It compares
wire bytes and mapped failure classes on 36 inputs, then vector bytes at
four sizes and both weights for each equation. The adapter currently
materializes MathBox from encoded bytes with the wire dependency and
returns numeric parser diagnostics. Error wording and a matrix larger
than the decoder admits remain gaps. Internal scratch is substantial,
including 64 KiB text and 16 KiB tape, separate from the wire traversal
and caller buffers. The Wasm test stack is explicitly 1 MiB.

The matching code compares Unicode scalars, testing byte suffixes only
at scalar boundaries. It avoids Rust's temporary char vectors. It
preserves the first eligible case-sensitive candidate, even before a
later exact match. 48 diagnostic vectors cover the card, field lists,
aliases, spelling and suggestion text. Rust retains the report, dry
run and structured diagnostics. No timing result for these paths.

The first adapter build reported E0463 (can't find crate for
exact_sdui_server) because downstream test binaries could not resolve
the generated binding. Putting the rlib in debug/deps fixed that.
Then all 40 tests ran, but doc tests reported E0432 (unresolved import
ss_bindings). Setting RUSTDOCFLAGS to the same extern fixed the rerun.
The adapter is partial and the native device and browser portions are
conditional in the original tests. No separate device or browser claim.

## Session and replay

K maintains a dense slot table and a pool of string bytes. It validates
updates before committing, removes writes that revert to the prior value,
orders changed IDs, encodes X3RS deltas and compacts the text pool.
The Rust adapter holds these buffers across calls. It still builds the
screen tree, allocates the named map, looks up names and manages Arc and
mutex lifetimes. K makes replay, history, eviction and publication
decisions. Rust retains channel delivery and execution. Demo update
strings and the isolated HTML artifact are K bytes. No local substitute
for a missing workspace dependency was used in these paths.

31 additional comparisons cover session and framing operations, rejection,
retry, checkpoints, styles, replay and demo data. The ring trace extends
through 200 publications. The 259 server vectors and five dependency
tests passed all arms and the server vectors also passed on Wasm. 43
mutations failed. Both Lean runs reported 1955 approved and 1122 residual.
The 40 original tests still pass with the additional adapter replacements.

## Formula expressions

The parser consumes bytes in place. Its binding power stack preserves
Rust's grammar depth accounting separately from operator precedence.
It uses base snapshot 002 for numbers and the wire vocabulary for math
functions and formats. Cells, calcs, tables, columns and the loop variable
are input spans. K owns lexing, precedence, lookup, refusal and tape
construction. The adapter materializes the public enum from the tape.
Only unknown identifier messages retain their original spelling. Other
failures use numeric classes. No full parser equivalence claim.

48 comparisons include widget fixture expressions, escaped Unicode and
invalid names and depth boundaries. The comparison checks the full tape
and all string bytes or a mapped error class. A TeX delimiter regression
case led to keeping command tags distinct from operator literals. The
buffer now holds the worst case run of double backslashes after 1024
single-byte tokens. Both Lean runs approved 2237 sites with 1440 residual,
and 313 tests passed the three builds, including five dependency tests.

A first build reported E0464 for serde_json. Cargo produced two artifacts
so the harness now selects one. Insertion of a TeX vector shifted two
indexed mutation witnesses, giving 9 failures out of 10 in batch 10.
After correcting the indices, batch 40 had 9 failures out of 10. A
column mutation hit count() instead of lookup. It now targets the column
scope lookup expression. These runs do not establish rung 2.

## JSONL and example

The new admission path uses base snapshot 002 JSON with its text and
number modules joined. The runner omits import directives in its scratch
unit only. K validates Unicode, trims, normalizes duplicate and ordered
keys, produces a tagged value tree, guards the op and forbidden sinks,
checks field and collection limits, converts cells and encodes init.
The adapter copies that tree into the existing public-facing Rust types.
The compiler's semantic work after admission, graph and patch validation
and most diagnostic wording remain Rust. The admission vectors project
later semantic errors to admission success, without counting the
remaining operation as covered. 73 lines include standalone fixture
inputs from four test files. Seven cell cases compare decoded init values.

The example's original private query, percent decoding, host and static
file functions or expressions are extracted verbatim for the oracle.
23 comparisons cover order, duplicates, lossy UTF-8, host brackets and
route aliases. K owns these decisions and returns ordered spans. Rust
retains file access, sockets, HTTP dispatch, threads and demo state.
The first build failed with LSR0002 because move is reserved. Renamed
the local to shifted. A harness build also reported E0505 for moving a
borrowed result. The harness now reads the frame through as_ref().

The corrected TeX and formula witnesses and new mutations all failed,
71 total. 411 server vectors passed on Wasm and the three native/Pilot
arms with five extra dependency tests. Both Lean targets approved 2511
with 1668 residual sites. 40 tests passed in the partially replaced
server. No end-to-end browser or device run is inferred.

## Manifest and template

The manifest directory contains spans into an input blob and offsets to
component property lists. K validates the sections, hashes records in
manifest order with the wire FNV implementation and writes the TS SDK
using base JSON quoting. Slots use a common collision check over already
written identifiers. Rust Debug escaping of unusual controls and
invisible Unicode is not equivalent to JSON quoting. The first TS run
had 417 successes and three mismatches. A component record advanced by
four instead of five words. Correcting that stride matched all four
digests and outputs, including first_party.rs escaping and collisions.

Template rows retain the original tree shape. K lowers the fallback
before an island and its children after it. K interns styles, rejects
duplicates, assigns slot defaults and indices and emits both provisional
and sealed frames. It checks a decode budget before releasing the bytes.
Rust materializes WireNode values from the result and retains the closure
DSL and structured error display. Eight more vectors cover complete
bytes, slot locations, invalid styles, duplicates, depth and string
limits. The first Lean build reported failed cutpoint checks for functions
327 and 329. Naming the prior node count before scanning slots fixed it.

After merging a4758abd the shared sources were refreshed, including base
003 and the new wire codec. base_nibble replaces the local hex helper.
No new local dependency types. Plain record imports still do not cover
the edited record arguments. The runner uses RUST_TREE and environment
tools and requires no Rust source for a joined K-only build.

With Rust 1.100.1 the initial link gave E0463 for exact_sdui_server.
Cargo now gives each dependency its own output directory. The link
search includes proc macro directories and the scratch binding path.
The resulting run passed 423 server vectors on all four runtimes and
five extra dependency tests on the three laser test arms. 85 mutations
failed, 40 original server tests passed under partial replacement, and
both Lean targets had 2798 approved and 1844 residual.

## Contract and push

Six agent_eval.rs contracts are compiled by the reference contract
compiler. A borrowed Plan projection carries raw code, ids, order and
bindings into K. It stands in for direct Plan access until the full K
reader is available. K assigns arms, roots, sibling order, slots, styles
and handlers. One complete sealed skeleton and five refusal codes agree.
The adapter uses codes in place of full TemplateError messages. The
initial harness link reported E0433 for contract. Adding its build and
using .iter() on the node column resolved that and E0277.

The demo manifest, template, cold and warm stream choices now execute in
K. The push adapter retains locks, subscriber delivery, blocking queues,
epoch entropy and opaque frame backing storage. K indexes history, selects
frames, orders last writes by slot and batches a cold checkpoint. Four
demo and three checkpoint cases brought the replay to 436 server cases.
The epoch mutation escaped at u64::MAX because wrapping plus one and plus
two both normalize to one. Batch 80 reported 6 passed and 19 failed.
Adding the ordinary collision at 41 refused the same mutation. All nine
cases from mutation 94 onward failed in the targeted rerun.

Intermediate URL timing on Rust 1.100.1 ranged from 17.82 to 28.46 ms for K,
9.67 to 20.43 ms for Rust and 9.66 to 20.28 ms for the control. Process
peaks were 2508 KiB and 2528 KiB respectively. The earlier figures above
precede the toolchain change. Raw files hold the latest run.

## Capability extraction

The projection for EnvelopeManifest carries node wire ids, theme strings,
type rows, component names and raw fields, and action names and parameters.
K owns case folding via a table of 38 lowercase node names, stable sorted
insertion, set membership, prefix stripping, nested type rendering, schema
hashes and output layout. This checkpoint used local names pending a kernel/schema ROM.
The current build calls the vendored sc_name instead. No Rust tree is
read to construct this table at build time. Six full generated SDK and
digest comparisons passed on the three arms. The replay initially failed
with LSR0010 over sizes>>32==0. Parenthesizing the shift fixed it.

## Streaming widget compiler

The K compiler keeps a directory of high-water marks and spans over two
caller-provided growable heaps. Cell, calc, table, row, series and node
allocation, styles, formulas and node attributes, actions, chart references,
media leaves and patch edits run in K. Only the active directory publishes
committed objects. K stages new records, checks the vendored graph and
codec, then swaps the directory. A failed patch retains the line number
and releases unpublished suffixes. Superseded successful versions consume
space until compiler destruction. The adapter allocates excess capacity
on every call and converts result prefixes. Public getters and Rust
str::lines iteration remain there. Code-to-message translation, full
paths and fixes are incomplete. For example the adapter repeats the code
as the message. The K error span is valid only until the next line.

A first build reported LSR0002 for out, a reserved name. Another reported
LSR0102 for offset after a mistaken lexer change. Lean refused functions
388 and 389 until relocation and backfill had separate scalar loop bounds.
The first integration without the original compiler body passed 37 tests
and failed three in agent_eval.rs. The reported mismatches were an empty
field instead of onClick, UNKNOWN_REF instead of NON_TEXT_SINK on a patch,
and a missing budget_tbl[i].amount suggestion. After correcting these in
K, 40 passed. All 17 multi-line traces passed the three arms. They compare
every emitted frame, progress, error code, selected hints, version and
degraded count. All 25 new mutations were refused. The traces include
widget, chart, media and agent fixtures and both demo documents.

## ScreenBuilder

K returns a typed node and optional deferred slot for each operation.
The adapter materializes public fields and reads them back at seal time
so the caller can edit a node, including attributes outside the DSL.
The first integration reported 39 passed and 1 failed in agent_eval.rs.
Sealing reported BudgetExceeded for column(0). Propagating the vendored
decoder's CyclicParent made all 40 pass. The original template caller
still maps wire refusal to a template error. Four targeted mutants were
rejected. The first Lean build reported function 399 failed Lean cutpoint
check. Binding the last word index solved it.

## Dependency refresh and reproducibility

The last local merge used port/exact3 at 9a723f226. The directory
includes the available K of engine/wire, kernel/schema, plan, sdui/wire
and vector, plus base snapshot 005 and its libm. The last refresh
uses the vector library's base_hypotf and includes the additional
private schema capacity test. Only modules named in
the build lists participate. Source joining removes imports for record
sharing. The support library prefixes base text symbols locally to avoid
duplicate symbols in the static link. The vendor sources are unmodified.
The schema name ROM now supplies primitive names. Base text supplies
UTF-8 decoding, whitespace, ASCII case conversion, comparison and find.

The server needs lower-level operations than the available Plan ABI
exports on an existing Rust Plan. contract_screen.lsrk and
capabilities.lsrk use local projection layouts, including raw type rows
and field and theme spans. The adapter reads these from the public and
accessor-based Rust API. Both translations make their own decisions in
K. There is no separate K loader for an arbitrary Rust Plan. Other
local helpers include loopback address parsing, sorted span tables,
language-specific escaping, the fixed JSON object vocabulary and
decimal emission. Dynamic Rust vector growth is represented by
capacity checks, offsets and commit points. K never calls serde_json.
The public Rust adapter still needs serde for user-facing data types.

## Diagram arithmetic

Replaced the early bounded sine series with the vendored base libm
implementation of sin and cos. Bound all diagram scale and offset
literals to typed f32 constants after the coordinator identified eight
expressions subject to unintended widening. The state angle stays f64.
The platform comparison for 2,080 inputs per function counted 49 sin
and 59 cos results differing from Rust libm 0.2.16. Both maxima were
one ULP. None differed after narrowing to f32. The 64 angle replays
compare all f64 bits against libm before narrowing. The ordinary server
oracle still checks final diagram bytes against the platform build.

A changed radius comparison survived an eleven-node example. Its
radius of 264 already exceeded both caps. Nine nodes give 216, where
the correct result is unclamped and the mutant selects 220. Added the
nine-node Rust spec to exercise this branch while keeping the original
examples.

## Preview, batch calls and demos

The K compiler accepts a sequence of lines or a full buffer. Batch mode
handles LF and CRLF, publishes frame ends and per-frame degradation and
returns the first refusal. The Rust adapter allocates working buffers
and materializes the frame vector. Streaming preview uses the vendored
graph evaluator in K. It checks visibility and text, and publishes
spans after the graph, skeleton and counts. The differential covers
17 whole documents with per-line progress as well as preview fields.
The schema card and common diagnostics have independent comparisons.
An error that lost its field or token during lowering can still have
only the code as its detail. This affects exact Display parity even
though formatting itself and wire-error selection are in K.

The demo now owns quiz and mortgage JSONL, manifest names, screens and
slot assignments, stream framing, artifact bytes, the measured formula
and diagram and their JSON payload in K. The math JSON traversal is
specialized to the demo's tree. Returning a serde_json Value still
requires rehydration in the adapter. The Rust host retains resource lifetimes and the static web build. The optional browser and device branches in
the original tests cannot be inferred from the Cargo pass count.

## Host interactions

Transport tests extract the request and response functions of the Rust
example. In-memory readers and writers replace stream cloning and
socket IO. Header duplicates, case, Unicode spacing, colon handling,
malformed input, EOF and partial lines matter. Starting sorted header
insertion at zero instead of two initially survived. A case with an
empty header name now distinguishes the method and target from the
header map. The K handler also chooses routes, negotiates resume fields,
performs the action transition, frames chunks and selects the response
to data, disconnect and timeout. This does not test real socket failure
or concurrent network schedules.

The scoped template builder stores its forest as twelve-word rows.
The Rust closure supplies operations to that builder. The fallback
comes before regular children and is excluded from their count. K
checks the number of pending nodes and adjusts every string offset
before publishing the forest. A nested scope is copied on close, so
the byte work grows with depth. The compiler validates depths at seal
time. Rust still materializes raw recursive enum inputs and returns
the public compiled type.

The channel directory is a dense array of UTF-8 keys with stable
one-based handles. Channel names are searched linearly. Replay uses
the bounded ring. Each broadcast requests a send by ordinal, consumes
success, full or disconnected, then instructs the host where to keep
the handle. The differential drives creation, repeated subscriptions,
closed receivers, full queues and a second send after eviction. Rust
retains a mutex and typed channel objects. It supplies clock and
RandomState output, owns the receiver queues and installs K-selected sessions
and cold stream components.

## Evidence and failures during development

The new schema import brought two private tests. Counting public tests
alone caused an AssertionError after the tool reported 541 passes.
The runner now counts private test functions too. A full Wasm replay
then failed Lean certification at 5236/8746. Extracting the frame and
preview comparisons and using a while loop in ss_check_document fixed
the replay. The separate scope replay failed at 305/434 until moving
its comparison and copy to helpers. Both production units are verified with Lean.
Residual sites still rely on runtime checks.

The initial HTTP translator exposed an unresolved __multi3 for a
checked u64 multiply on Wasm. A prechecked radix bound permits wrapping
multiplication. Rust initially reported E0463 when the support oracle
only supplied the crate directories to rustc. Passing all dependency
directories from Cargo's JSON artifact stream fixed resolution.

The separate kmutate audit tries one seeded fault per implementation
file. This is a sample of the candidates. Hand-chosen faults in the two
TSV files additionally exercise the individual behavior paths. Mutants
are cloned with the chain of functions leading to a specific witness.
The positive suites run against the complete units. Mutation checks
remove unrelated functions to limit build time. A buffer-size guard
and a corrupt directory check both initially survived. Added private
misuse checks to cover those boundaries. The equivalent three-word tape guard is explained in
mutation-survivors.tsv. The
sample cannot establish complete branch coverage or exhaustive parity.

## Update 2 and the compiler audit

At this checkpoint the lane environment supplied the Update 2 compiler
and rustc 1.100.1. The pinned Rust and the K build are separate inputs.
Cargo runs offline and locked. The harness takes its link paths from
the artifact stream and uses an explicit output path for the generated
bindings. A fresh source checkout needs no target/profile/deps layout.
The reference fixtures come from Exact3 at
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.

The preflight examines each joined unit for duplicate declarations,
nonliteral eq_at calls, arena_new, signed 64-bit slices and scalar array
sizes. The compiler resolves calls on the joined units. Literal checks
alone cannot establish the arithmetic type of a subexpression. I read
the eight diagram sites separately and used typed operands. The main
suite compares the five scale cases and 64 batches of trigonometric
results. The replay binaries have a 2 MiB Wasm stack. The harness also
compares the Rust whitespace predicate for every Unicode scalar and
regenerates the Debug escaping ranges from the pinned toolchain for
comparison with the committed K data. No table is read from Rust by
the K build.

The formula tape now returns the offending word, token tag, expectation
and auxiliary span on rejection. The K formatter reconstructs Rust
token diagnostics. The TeX parser keeps the rejected environment and
materializes matrices from its tape even when a decoder would refuse
the encoded size. The rule path checks the vector limits before emitting
drawing commands. K owns demo initialization, negotiated framing, slot
updates and stream decisions. The contract lowering path retains the
failing Plan entry for error messages, and the builder publishes both
node and deferred counts through its directory. K assigns push commands
under the channel lock, interprets completions, accepts or rejects raw
patches and selects replay or checkpoint. The shim retains public
objects, lock guards and resource handles.

The JSONL stream initializes its directory, reads its counters and
selects the next line in K. The rejection path keeps enough tape data
to compare thirteen more field and message cases exactly. The remaining
loss is observable. An unterminated object and an invalid literal can
both return 1 without an offset. Visibility errors lack a node index.
No amount of formatting can recover the original text from those tags.
The count of diagnostic construction sites still needing context is
51 of 66 in jsonl.rs and 17 of 24 in diagnostics.rs. This estimate
uses the source ranges in the lane blocker report. The adapter also
uses bounded staging buffers, including a 1 MiB frame buffer. The
checks do not establish parity on arbitrary batch and heap sizes.

The template forest has explicit preorder indices, style names and
slot ordinals. A closure can supply rows without K retaining a borrowed
Rust reference. Duplicate and unknown slots, style-specific hints and
session errors now carry K-rendered messages. The public Rust derives
for arbitrary serde serializers and deserializers still require an
open caller interface. The demo server has K requests for arguments,
binds, accepts, staging and asset publication. Contract replacement,
MIME selection, frame policy rewriting and extraction of the policies
object run in K. The exact-static-web dependency has no build entry
in the available K checkout. The Rust host still performs the site
build, directory walk and integrity calculation, assembles the shared
application context and constructs some response bodies. The HTTP
oracle compares extracted Rust code using in-memory streams. It
cannot measure contention or real network failures.

## Mutation review and failures

The earlier nine-node threshold gap produced 8 passes and 19 failures
in a batch expected to contain 7 passing dependency tests and 20
rejected mutants. The changed HTTP insertion offset initially left
one pass and 53 failures. The corrected witnesses retain the earlier
cases. Other work exposed a template slot search and coordinate scan
that needed separate Lean cutpoints. A mixed shift and comparison in
the site test needed parentheses. The first full run after the listener
changes stopped at the support vector equality check. Regenerating
the support answers from Rust added the missing startup cases.

The wider development sample in oracle/kmutate-review.tsv records
105 mutations. Of 23 initial survivors, 19 led to regression tests.
Two changes to one rank guard, one exhausted parser cursor and one
empty channel directory had no observable effect. The explanations
are in mutation-survivors.tsv along with a prior equivalent JSON
tape guard. Further single-file trials exposed the deferred Plan
case, preset suggestion and inclusive JSONL limits. The guards
exercise the adjacent counts for all six operation limits. The
separate one-per-file sample uses seed 1 with the focused differential
suites in the copied directory. It excludes types.lsrk, which contains
only record declarations. These are sampled faults. They leave the
possibility of untested boundaries.

## Integration limits

The pinned root workspace lists sdui/server as a member. Cargo metadata at the pin has 203 members and zero reverse
dependencies for this crate. Even with
the server integration passing, there is no real downstream suite
for rung 3. The adapter also still exposes the partial paths described
above. The original test sources are unchanged. The calls table counts
entries from named test threads and may vary with scheduling. A call
from one part of a test is weak evidence for the rest of that case.
Optional browser and device branches can return without launching
external tools. Five test files have incomplete call coverage and
remain untouched in the ledger.

## Update 3 and integration controls

The lane compiler changed to 2f0700f0 during verification. The earlier
run still named the Update 2 compiler, so it was superseded. The new
compiler diagnoses missing writeback and duplicate names and checks
the Wasm stack bound. It also fixes intermediate f32 rounding. Both
units now pass one -zstack-size=2097152 argument. The typed diagram
constants stay in place. The scale and angle expectations still come
from Rust. Float fields in shared records and imports of the shared
library modules keep this crate on fixed-order source joins.

The adapter previously observed entry into the generated wrappers.
Now the trace is written after the native function returns. The check
runs the unchanged Rust bodies first, before replacing anything in the
scratch tree. This negative control shows why an ordinary Cargo pass
cannot establish that K ran. The positive run requires every binding
in oracle/adapter/observed.txt and at least one call from each case of
each replayed file. The host's test declarations and Cargo results
determine the count. The first site adapter build diagnosed E0425
because the retained end of main still moved built_tmp into the guard
that keeps the site alive. Preserving that binding fixed the build.

The seeded grammar harness calls the original Rust release crate and
native K. It reuses the adapter for ASTs, URL results and query
materialization. It compares the other results directly. The first
long-title probe returned status 8. Its test heap had only 1,024 words,
less than the eight words per byte plus 64 required by ss_feed. The
harness now supplies 3,072 words for that bounded corpus. The tests
include every possible byte at the end of a header, truncated request
lines, UTF-8 and controls, nested expressions, empty strings, JSONL
length limits and policy duplicates. The JSONL line oracle checks wire
errors, and whole-document comparisons use valid sealed documents.
The generator samples those grammars with replacement. Its results
do not establish exhaustive error reporting or memory bounds.

The benchmark measures peak resident set size using a separate child
for each mode. It includes process startup and may reflect memory
inherited at process creation. It is not a K allocator measurement.

## December 15 reviews and compiler updates 4–6

Both audits concern f80f3cf76. AUDIT-RESPONSE.md maps their findings
to tests. I added the mixed comparisons and exponent forms to both the
fixed and generated grammars. The zero-sequence resume and math
validation priority have fixed two-sided tests. The earlier Rust
control could bypass the formula adapter. New public probes require
observations from the appropriate test thread after each native entry,
including error rendering. Generated formulas check counters per input.
The isolated release directory addresses the concurrent rlib replacement
reported in the earlier review. Release LTO is off for these links.

The initial snapshot comparison caught eight stale files, including
five in the join. All vendored base files are now compared byte for
byte on every run. Update 6 landed during verification. I dropped
the earlier attempts, merged the new compiler and refreshed the Plan
and vector copies before restarting. An early diagram test used the
reserved local out and hit LSR0002. Renaming it to render let the
replay compile. The per-file mutation sample exposed the missing
emphasis hint check. The replay now distinguishes a close emphasis
name from the same invalid padding name.

### Changes in partial modules

Before the syntax change, 82 of 104 focused line tests passed.
The 22 new cases require details that the coarse failure status lost.
On JSON rejection the K reader now uses base_pull to retain the reason
and position. The diagnostic and description calls consume that data
before reuse of the line buffer. The preview output stores node and
cause for visibility and text failures after preceding text spans.
The graph error carries its cause too. The visibility and syntax
reproducers now pass. The subsequent ownership pass below covers the
rejected cells.x path and the inner series and calc ParseError.
Template error codes and Display moved to K. The adapter retains serde
derives and external Rust closures. Update 6 can specialize private
function parameters to known functions. An external visitor still
fails with LSR0105.

The web port now supplies web_sha256_b64 and web_inline_digest. The
support join imports those two definitions from unchanged copies of
web/surfaces/stream.lsrk and web/chunks/chunk_policy.lsrk. The base
digest module uses spaces. Joining it to tab-indented K initially
failed with “K line 812: mixed indentation”. The join normalizes leading
pairs of spaces in memory. The vendor files remain byte-identical.
ss_site_integrity checks the output capacity and emits the prefix and
padded hash. The Rust oracle uses the original sha256_b64 with its
pinned base64 and sha2 crates on eight sizes, including 55, 56, 63,
64 and 65 bytes. It also checks a one-byte-short destination.
At the Update 6 checkpoint the publication ledger listed web/src/lib.rs
as untouched. The merge of aa4e82d684 adds a partial publication entry.
It requires the host to supply the compiled and rendered output.

## Rust ownership pass on Update 6

Before editing, I merged origin/port/exact3 and reran the full check on
335a4d4504eec71fe52b2eec6c4cfcbad0c7b039. Commit abbbfdb08 records the
baseline of 898 native, 890 Wasm, 269 targeted refusals, 14 million
generated comparisons and 40 original tests. No row changed rung or
status during this pass. The following changes reduce the Rust portion
of each partial row.

* In src/jsonl.rs, K measures documents and sizes all line and batch
  buffers. The rejected JSON cursor identifies patch keys, group errors,
  mismatched kinds and nested node edits. For a bad series or calc patch
  expression, the parser's error words, key and source survive in the
  unused part of the arena. The published graph and version remain
  unchanged. Tests submit another valid update after each refusal.
* In src/template.rs, lowering retains the initial slot values in its
  own output. K builds a reverse index from the public, editable name
  map, then seeds the immutable and current value tapes in ordinal
  order. The two private Rust maps for initial values and reverse lookup
  are gone. The generated session test compares complete wire frames
  and sequence numbers on repeated values and signed-zero changes.
  The generator includes both infinities, NaNs and subnormals.
* In src/diagnostics.rs, K compiles every preview line and records
  failures in order, copying borrowed bytes before rollback storage
  is reused. K also performs the final evaluation and encodes its error.
  A single call to ss_preview_scan now contains ss_line_span and
  ss_dry_run_widget. Both internal operations still have direct K tests.
  Field lists, URL refusals and template codes use static lifetime
  views of the exact returned bytes. The three Rust caches are gone.
* In examples/sdui_demo_server.rs, the two BTreeMap caches for static
  files and policies became K sorted directories with binary search.
  K normalizes path separators, replaces duplicate rows, applies the
  parsed policy table, checks UTF-8 and injects assets. An extra example
  test uses a temporary directory and the original policy loop as its
  control. The K variant must call store, lookup, parse and apply.
  It counts separately from the original 40 test cases.


## December 15 audit fixes and additional port work

The stale TOML reader was replaced with the exact base 007 file. The
independent audit found no differing result on the unmodified port.
The new vectors check hostname parsing, signed exponents, cyclic
flowcharts and numeric emphasis. The first run of the additional
threshold mutations reported nine passes and three failures in its
last batch. The change hit the spacing comparison rather than the
caption comparison. Ten additional gap sizes and separate edits at
the two guards now test both. AUDIT-RESPONSE.md lists the witnesses.

The URL loop now checks the native status and message independently
of the public projection. For each adapter function shared with
the differential program, the check changes an argument inside the
native binding and requires the answer to that other input. Each
negative variant calls the native function and returns the original
Rust answer. Every variant must exit with its named rejection.
The selective production-only bypass from the audit was also compiled
into a disposable copy of sdk.rs. It exited 41 with
`discarded native result for validate_first_party_url`.
The Cargo overlay has separate test-thread observations. Its original
bodies are replaced before compilation.

K preserves node text, label and visibility parser errors through
rollback, including the field and the cause. K now distinguishes a
missing series expression from one with a mismatched type, in the
same order as Rust. The demo's action counters follow the chosen
overflow policy and retain the first increment if the second panics.
The check compiles the original update twice with opposite settings
for overflow checks and debug assertions. Output growth saturates
at the last u32 extent. Aggregate fields or buffers larger than that
extent still require segmented storage. No multi-GiB input was tested.

The first refreshed kmutate pass found a surviving edit to the
series hint writer's final error check. A regression now checks
the exact-size destination and one byte less. The same mutant was
refused on the rerun. The first compile of a differential control
inferred an i32 array and failed with E0605. Typing the first byte
as u8 corrected it.

## Boundaries and remaining work

* JSONL still loses context for some node, graph, media and limit
  errors, including unknown node references and malformed diagrams.
  The formula cause buffer handles up to 8 KiB. Some suggestion paths
  and larger inputs remain unproved.
* Diagnostics still have incomplete missing-field, type and decode
  errors. JsonlDiagnostic and DryRunReport keep their Rust serde traits.
* The template surface retains open serde visitors for StyleSpec and
  ScreenNode and invokes caller-provided FnOnce bodies. The compiler
  rejects a function parameter on an exported K entry with LSR0105.
* The example still calls exact_static_web::build, traverses the OS
  directory, uses TcpListener, threads and streams, and constructs
  parts of the context and response bodies. The merged web port supplies a
  publication attempt. Its web_build entry returns PREPARE and relies on
  the caller for compilation and rendering. The example probe exercises
  collection and policy application without starting a server.
* Five test files have cases that do not reach this crate's K entry
  points. The gaps involve native bridge tooling, host charts, contract
  compilation, wire versus JavaScript parity and conditional Chromium
  execution. The tests remain unchanged. See the per-file source spans
  and runnable probes in the lane's BLOCKERS.md and repro/ directory.
  There is no direct dependent to supply the other rung 3 test.

## Checks that exposed gaps

The first focused mutation runs allowed changes to the rejected fmt
value, a template error branch, the capacity for a final preview error
and a style hint vocabulary. Each got an additional test. The first
directory fault run reported `passed: 1, failed: 84` because reversing
both insertion and lookup preserved the returned bodies. The replay
now checks ascending row order independently. The corrected run
rejected all 85 faults before the later diagnostic additions.

The first calc-patch fixture reported `MISSING_INIT` on line 3. I added
the missing init operation to the fixture. The next support build got
`[LSR0102] duplicate function test_ss_exprmsg_0` and the same for
index 1. The series vectors now have a separate name. The rerun
passed 206 support tests and rejected all 90 targeted faults.

## Verification on Update 7

The clean run used the crate and base snapshots archived at
382dc9a940. All tested source, vector and harness files matched
the checkout after the merge of aa4e82d684. The run used Laser 3214567e49a7c269f30b969994aa3e2fde1541a2 and
rustc 1.100.1 (20ddd0171 2026-11-25). The Exact3 input was fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The snapshot comparison matched all 33 vendor files against base 007.
The full run took 24 minutes 39 seconds on the shared host with warmed
Cargo dependencies. The Rust vector harvest matched both committed files.

* Native O3, ASan/UBSan and Pilot each passed 1,038 tests,
  including 810 main and 228 support cases. Wasm passed
  1,030. The eight additional native tests come from dependencies.
  The check examined 1,112,064 Unicode scalars and regenerated
  the pinned Debug tables.
* On each of native64 and wasm32, Lean approved 5,096 main
  sites with 3,704 residual and 873 support sites with
  346 residual.
* The main suite refused 235 targeted mutations and support refused
  98. The per-file kmutate ledger records 31 refused samples.
  This pass refreshed 9. The other 22 retain the Update 6 pin. The
  program and vendor hashes for those rows come from the archived tree
  at 4056a2ef4d. The historical review ledger is separate.
* The generated comparisons ran 1,000,000 cases per entry for
  22 entries with seed 316132094. Inputs can repeat. The native result
  challenges rejected 9 of 9 substitutions of an unmodified
  Rust answer in shared projections.
* Stock Rust passed 40 tests and lacked all 59 required observations.
  The partial adapter passed 40 unchanged tests. Of these,
  28 named cases made 5,928 calls to 62 distinct bindings. Every case
  entered K in five files. The public probes compared 70 additional results
  with 484 calls to 45 entries. The example probe compared
  5 file and policy results with 17 calls to 4 entries.
  Cargo metadata found 0 dependents.
* K matched libm at all 2,080 angles. The platform comparison
  differed on 49 sine and 59 cosine results by at most 1 ULP,
  with 0 differences after f32 conversion.

## Timing and memory

The 9 alternating samples of 140,000 URL checks had medians of
13.52 ms in K, 7.62 ms in Rust and 7.60 ms in the repeated Rust control.
Peak process RSS was 11,944 KiB in K and 12,048 KiB in Rust.
The measurements cover URL admission on a shared Linux host.
See oracle/bench.csv and oracle/memory.json.

Five-run K medians follow. Lookup and duplicate checks are outside
the channel insertion interval. Each size has its own output checks.

| Items | Binary chain (ns) | Channel inserts (ns) | Reverse theme keys (ns) |
|---:|---:|---:|---:|
| 100 | 11,211 | 28,403 | 18,485 |
| 500 | 52,709 | 150,614 | 137,449 |
| 1,000 | 105,939 | 308,531 | 313,169 |
| 2,000 | 210,516 | 636,958 | 680,671 |
| 5,000 | 528,303 | 1,618,796 | 1,851,172 |

## Independent builds and repository checks

Both standalone release archives built with Lean from a directory
containing the K source, vendor files, the order file and Python
join helpers. RUST_TREE and EXACT3_BASE were unset. Both joined inputs
compared byte for byte with the full run.

Before the merge of aa4e82d684, npm run check reported `Gate exceeded its 60-second
budget. 4 check(s) failed in 64.14s.` The retry also exceeded the
limit at 60.05 seconds. All four commands passed
separately. Seven cap categories were within budget, 22 of 22 cap
tests passed, and the issue format passed. ref-check inspected
337 LLP documents and 2,305 references in 60,867 files with zero
errors and zero unchecked.

The whole check exceeded the 15-minute review budget on this host.
