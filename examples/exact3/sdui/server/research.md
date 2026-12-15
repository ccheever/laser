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

The last local merge used port/exact3 at ff3c572c6. The directory
includes the available K of engine/wire, kernel/schema, plan, sdui/wire
and vector, plus base snapshot 004 and its libm. Only modules named in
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
requires rehydration in the adapter. The Rust example retains startup
and resource lifetimes. The optional browser and device branches in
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
RandomState output, owns the receiver queues and orchestrates session
installation, replacement and parts of cold stream construction.

## Evidence and failures during development

The new schema import brought two private tests. Counting public tests
alone caused an AssertionError after the tool reported 541 passes.
The runner now counts private test functions too. A full Wasm replay
then failed Lean certification at 5236/8746. Extracting the frame and
preview comparisons and using a while loop in ss_check_document fixed
the replay. The separate scope replay failed at 305/434 until moving
its comparison and copy to helpers. All verification runs use Lean.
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
misuse checks to cover those boundaries. The remaining same-behavior
three-word tape guard is explained in mutation-survivors.tsv. The
sample cannot establish complete branch coverage or exhaustive parity.

## Timing baseline

Nine release pairs on the shared Linux host used 140,000 URL
validations per sample. K took 24.57 to 59.05 ms with median 34.75,
Rust 17.39 to 48.32 ms with median 26.55, and the repeated Rust
control 17.37 to 44.09 ms with median 24.24. Process peak RSS was
2652 KiB for K and 2796 KiB for Rust. The URL corpus exercises only the admission routine. RSS and
timings include runtime and host costs. See oracle/bench.csv and
oracle/memory.json. No inference about performance of the entire
server follows.

## Remaining boundaries

The error renderer compares 18 TeX refusals and four expression
refusals to the Rust strings, including a command after a numeric
token and an unknown identifier. These comparisons exercise the
translation from an internal refusal status and position. The parser
comparisons in the primary suite check how statuses arise. Those two
checks do not prove end-to-end string identity for arbitrary input.
Unsupported TeX environments, detailed formula syntax errors and
some graph and Plan failures can still lose the original context.
Large inputs that require more space than the adapter reserves can
also fail differently. See the directory and heap limits in the
source. No general bounded-memory theorem is claimed.

The missing dependent is structural. At the Exact3 pin, the only
Cargo.toml that mentions exact-sdui-server is its own manifest. The
example and the crate's integration tests do not supply a downstream
crate. Even with a dependent, the remaining Rust data access, error
mapping and host control mean the adapter is partial.

## Final verification

The joined server produced 535 Rust comparisons plus seven dependency
tests. The support library produced 132 comparisons. All 674 passed
on each of native O3, native ASan/UBSan and Pilot. Node ran the 667
Rust comparisons on Wasm. The two libraries refused 152 and 64
targeted mutations respectively. On each target Lean approved 4,459
sites in the server with 3,348 residual, and 363 in the support unit
with 167 residual. The arithmetic baseline compares 4,160 individual
trigonometric results inside 64 of the main test cases.

The independent kmutate run sampled 31 implementation files, excluding
only the shared declarations. It refused 30. A changed command-word
terminator passed until a private cursor check required the second of
two adjacent commands to be reachable. The one equivalent survivor is
documented. A rerun of the support unit after this private test matched
its recorded sources, vectors, counts and mutation outcomes.

The earlier nine-node threshold gap produced 8 passes and 19 failures
in a mutation batch expected to contain 7 passing dependency tests and
20 rejected mutants. The changed HTTP insertion offset initially left
one pass and 53 failures. All tests were retained. The final runs
rejected both faults. An independent reharvest matched the updated
committed vector file byte for byte.

All 40 original server tests passed in the scratch integration, with
2,931 calls to 47 distinct generated binding functions from 28 named
tests in that run. Counts may vary with scheduling. In five test files
all 22 cases reached K. The other five files contain six observed
callers and twelve cases without observed calls. The latter include
wire and chart tests, source and bridge checks, contract compilation
and a conditional browser path. Calling K in one part of a test is
weak evidence for the rest of that case. The Rust test rows are
conservative, and the test files themselves are unchanged.

The checkout covers 22 Rust files and 13,905 lines. There are 17
rung 2 rows, comprising one complete implementation, eleven partial
implementations and five replayed test files. Five test files remain
at rung 0. No row is assigned rung 1, 3 or 4.
