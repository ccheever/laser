# Data seam trials

The latest results follow the historical checkpoints below. See the
[independent audit response](AUDIT-RESPONSE.md) and the section on
compiler 3214567e for the current code and test boundaries.

## First slice

The harvested manifest case gives eleven names. Another 32 use seed 42.
Changing the leading character check admits a digit and fails the replay.
The optimized, sanitizer and Pilot results agree, as does Node running the
freestanding module. Lean approved the one site on both targets.

[Paired samples](oracle/bench.txt) give round, Rust ns, K ns for 550,000
preload validations with identical boxed name replacement per arm.
Round zero warms the process. Order alternates. Counts must agree.
Rust was faster in all nine measured pairs. Peak RSS was 2,162,688 bytes
for the combined process. This includes the driver and gives no per-arm
allocation delta. Neither integrated parity nor adoption is established.

The full workspace tried to resolve an unrelated ibex-bc Git checkout
offline. The isolated workspace links the original crate directories
and prunes a copy of Cargo.lock offline. Builds and tests use locked
resolution. Thin LTO consumes Rust bitcode before the Apple link step.
Apple ar rejected rcsD and ld64.lld rejected the SDK's arm64e.x1.
The runner uses llvm-ar and drops the lld selection for Apple clang.

## Request policy

The first wider replay covered 400 observations, including mixed work
flags, repeated names, empty options, deadlines, path boundaries, all six
failure kinds and u64 upload counters. All 23 individual mutants failed
at runtime. The K declaration slicer keeps the transitive callees for each
mutated case to reduce repeated native builds. The main replay uses the
entire joined module. Lean left 267 of 982 sites checked on each target,
including vendored code. Static messages cross as tags. The ABI still
needs a Rust facade for the original Vec, String and closure signatures.

The first vendor inputs were base snapshot 002, canvas, grants, js/value, num and
plan from the lane checkout. Shared types are byte copies. The join uses
grants' Unicode-aware whitespace, UTF-8 validation and parsing helpers.
Nested records and edit parameters still need a join at this pin.

## First integrated run

The scratch overlay replaced 34 method bodies. The seam passed 60 unit
tests, two integration tests and a compile-fail doctest. The dependent
exact-logic-abi passed 31 tests including cache spelling over the module
codec. The adapter checks that test sources remain byte-identical.
Rung 3 on a partial row applies only to the selected decisions. The
rest of the original crate still participates. At that point Failure::error still had
its Rust constructor. The later overlay calls seam_failure_new.

## Boundary parsers

662 comparisons passed in 56 groups. Exact3 accepts unpadded final
base64 pairs and triples. The local decoder validates these with a padded
four-byte loan to base snapshot 002. The seam's permissive field parser
and the strict decoded duplicate detector need separate handling. The
base JSON reader handles serde-style validation. The grants snapshot
supplies origins and IP predicates. Its own coverage lists incomplete
WHATWG and IDNA parity. The launch trace exercises misses, hits and
negative caching. Process-wide races remain unverified. At that stage these rows had
build evidence pending their mutation runs.

The overlay now replaces 60 bodies. All 94 integration checks passed
and all 46 seeded edits failed. Closed identifiers use binding tables
when a Rust signature requires static text. The launch shim holds one
mutex across a K lookup and any requested environment read. K chooses
the row, retention, miss caching, growth request and publication.
The single-threaded oracle does not establish cross-thread scheduling.

## State traces

The store replay records occupancy, publication, durability, revision,
copy charge and read outcome before and after two operations, restore
and read. It covers a single pre-indexed key at a time. The K log uses
offsets in an unpublished slab and restores the high water mark on
rollback. Tests include refusal under a missing capability and plaintext
discard on locked open. The socket traces compare sticky errors, code
and byte limits, mapper identity and stale tickets. Full canonical
projection, kept records, undo across other collections and host sharing
are still outside this comparison. An initial WebAssembly Lean failure
in the transaction replay cleared after extracting the iteration.

## Authentication

1004 observations, 84 replay groups, 71 mutations rejected and 88
integrated replacements. URL boundaries are indices. Percent decoding
uses base_scalar to replace malformed subsequences. Carrier selection
and callback comparison operate on the original UTF-8 bytes. The
diagnostic vectors check exact refusals and distinguish a fixture from
another URL carrying an id_token_hint. The equality fold has no
data-dependent exit in source. Timing properties of generated machine
code are unverified. An early link failure, redefinition of
laser_rom_replay_SEAM_AUTH_URL, was a duplicate constant in the join.
The existing request constant is now the only definition.

## Fetch and typed values

The hosted join includes the unmodified js/value graph, JSON pointer,
GraphQL, projection and encode paths. The shared DAG and both 64-field
orders come from the test's own PlanBuilder setup. The harness transports
rows and typed values as little-endian payloads. A synthetic root record
contains the variables. K validates and sorts those rows and converts
number tokens to ECMAScript output with the num dependency. The portable
visitor counts values, including containers and excluding object keys.
An adapter binding name collision (word) was fixed with le_word.

The hosted ABI assumes well-formed topologically numbered plan rows.
Non-topological user-built plans, depth limits on invalid requests and
field-specific diagnostics on bad arguments still need parity. Rust
retains header iteration, secret callbacks, serving-origin lookup and
conversion of Plan rows and owned Result values. The read side uses
jv_project_source for valid plans. Only basic projection, JSON pointer
and GraphQL outcomes are differential here. The js/value Arena backend
cannot build on wasm32 at this pin. The portable part runs on both
targets. The hosted test count includes two unchanged dependency tests.

The original Plan value writer has two numeric policies for negative
zero. Mode 1 preserves shortest output, mode 2 maps negative zero to
zero. The seam's local event reader substitutes for unavailable plan
value traversal. Num and base supply number and JSON text primitives.
The preload adapter builds the marker in K. Opaque parser identity and
actual lookup still use the host callback.

## Dependency refresh and replay failures

Merged origin/port/exact3 at a4758abd. The vendor tree now holds
base snapshot 003 and the K sources of canvas, grants, js/value, num
and plan. A byte comparison against the merge found zero differences
across 318 K files. The join elides import syntax. Snapshot 003's
private base_nibble(u8) in codec and public base_nibble(u32) in radix
have the same spelling. The generated join scopes the private name
as seam_codec_nibble. Neither vendor file is edited. Public integer
imports at dc92ac9b help with field-only records in isolation. The seam
still passes nested records and edit loans across joined sections.

An initial refresh missed base/fields and produced
`[LSR0101] unknown type base_Width`. Another missed radix, which
surfaced on the escaped owner key as
`FAIL test_seam_816: pilot=Err("Trap(Unsupported(\\"binary operand type mismatch\\"))")`.
Native arms returned true. Including radix exposed
`[LSR0105] argument b of base_nibble: expected u8, found u32`.
The join now checks for duplicated definitions and unresolved calls
under all seven module prefixes before invoking the compiler.

The new hosted Plan value path first passed canonical wire bytes to
plan_value_decode. Hosted replay reported four passes and one failure.
The ABI returned 4294967295 for infinity where Rust produced null.
The transport decoder intentionally rejects nonfinite values. The
postorder importer retains in-memory numbers and also preserves the
difference between Some and None. The hosted seam now calls the
vendored importer, plan_untyped_json and plan_value_release. The
original nonfinite vector passes. The event reader stays on the
portable path because Plan uses Arena. Mode 1 also handles the distinct
value_json rule. The JS value port supplies pointer, GraphQL, typed
encode and projection. Native-only operations stay out of the Wasm
count.

Cargo began reporting dependency artifacts in per-crate build paths.
The old deps-only lookup failed with E0463 and unresolved imports.
The harness derives the search list from Cargo's JSON messages. An
early overlay edit matched ScopeReader::read and failed with E0425
and E0609. Its replacement now starts at impl Store. The overlay
leaves unused imports and unreachable helpers in the copied Rust.

## Reach and remaining work

K decides store access, state changes, durability, revision bumps,
locked-byte removal and socket budgets. Integration applies these
commands to the existing Rust maps. The K transaction slab runs
independently in differential tests. These traces do not establish
the full Store's memory behavior, dynamic snapshots, grants narrowing,
undo with nested side effects, canonical sink output or kept entries.
Source integration checks native key selection, table routing and
handler precedence. Atomic wake races and callback unwinding are
unproved. The preload trace records URL parse calls before lookups
and stops on invalid authority or first absent secret. The facade
still iterates parts, caches acquired secrets and applies callbacks.

Canvas frame bytes, causes and limits use num and canvas. Replies use
canvas_reply's tagged wire format. Capture conversion decodes JSON in
K. Origin, grant, path and number edge cases inherit the vendor limits.
The seal is FNV-1a over the exact browser text including the closing
brace before the seal field is added. Normalization uses the vendored
line parser. Full native-module and method-conjunct grammar, browser
URL parity and all diagnostics remain unverified. The adapter still
uses Rust for the parsed Grants collection. Portable entry points use
temporary buffers sized by their callers. Oversized inputs or
untrusted lengths beyond this harness need an explicit retry policy
where the facade currently assumes sufficient space.

The dedicated test files are represented by the harvested methods and
flags, request field combinations and refusals, preload and cache
differences, reply lifecycle and actual DAG setup. Each also runs
unchanged in the integrated workspace. Inline tests still exercise
Rust in the unreplaced areas. There is no full differential oracle
for all 60 unit tests. Trait-only SharedSecrets has a serialized
lease protocol and no concrete provider in the Rust crate. Its
evidence remains build-only.

## HTTP setters, upload messages and protocol errors

The previous gate rejected 108 seeded edits on 1,193 observations.
The subsequent run covers publication of the checked preload bytes,
the prefetch and upload flags, and all three fields of each upload
event. In particular the one-byte NUL id differs from an absent id.
The first adapter build produced `error[E0308]: expected Box<str>,
found String` for preload. Converting the published UTF-8 result to
the request's boxed field resolved it. The public request remains
Rust-owned. The static refusal strings attached to K statuses are
binding tables in the integration layer.

Protocol checks run on both targets. Exact errors also run through the
native Plan debug writer, including duplicate tokens, combining marks,
ASCII control characters and non-BMP input. This uses the vendored
Unicode escape table. The generic IntoIterator collection and the
ordered Vec on the public Request remain Rust. There is no equivalent
Wasm writer in this port. The static stock diagnostics serve as the
oracle.

## Reproduction and limits

The runner accepts RUST_TREE and stages everything below
CARGO_TARGET_DIR/seam-check. After Cargo tests the same collector is
linked against the integration overlay. Byte equality of the resulting
records can catch binding and conversion mistakes that a direct K
comparison misses. Since the overlay still contains Rust logic this
is evidence only for the selected runtime substitutions.

I also joined just the 61 portable inputs and the additional 44 hosted
inputs in a scratch directory with no Rust files or Rust tree variable.
Both joins matched the check's K source bytes. Release builds with
Lean produced a 644,976-byte native hosted archive and a 412,903-byte
freestanding portable Wasm module. These file sizes are specific to
this build and say nothing about runtime memory. The separate benchmark
above is the memory baseline.

The dependency audit compares base against the frozen snapshot/003
directory. The development version of base/codec already has a renamed
helper. Using it would have mixed two revisions. The remaining vendor
inputs match the corresponding K paths under examples/exact3 at the
merge. Git's whitespace check reports new blank lines at EOF in six
copied files under vendor. Their contents remain byte-identical.

## Compiler refresh

The first expanded run completed all 115 mutation trials during the
rollout from dc92ac9b to 378c10b8. The final assertion comparing the
compiler pin failed. That run produced no evidence. The new run uses
378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe and rustc 1.100.1. System
ar now works, so check.sh no longer shadows it. The pin and binary
checks remain in place. The release notes flag unresolved names,
budgeted arenas, eq_at needles and f32 arithmetic. The shared findings
did not list data/seam. There is no f32 arithmetic in the local seam
files. The prefixed name check remains an independent join guard.

With compiler update 2, the same isolated K inputs built a 644,984-byte
native archive and a 412,903-byte portable module. The public ABI
uses primitive arguments and slices. The
retained Arena signatures still disagree, and the Wasm reproducer
still fails at the LaserArena declaration. Callable types, atomics,
retained views and the project parameter reproducers also still fail.

The [second paired run](oracle/bench-378c10b8.txt) used a separate
temporary directory while the main check ran. Median batch times for
Rust and K were 6,477,625 and 7,081,292 ns. Rust won six pairs and K
won three. Combined maximum RSS was 2,113,536 bytes. Both baselines
measure preload names only. Shared load and compiler changes preclude
an attribution of the difference between the two runs.


## Verified checkpoint at 378c10b8

All 127 stock checks passed. The overlay substituted 119 distinct
bodies across 22 source files and ran the same 127 checks. The seam
passed 60 units, two request_class cases and its compile-fail doctest.
The real dependents passed 31 exact-logic-abi tests, five caltrain-data
tests and 28 exact-plan-analysis tests. The collector linked against the
overlay reproduced all 1,290 stock records.

The direct K replay passed 1,242 portable comparisons in 104 groups
and 48 hosted comparisons in four groups on optimized native, sanitizer
and Pilot. Two unchanged dependency tests also passed in the hosted
join. Node ran all 104 portable groups on Wasm. The 115 single changes
each reached a failing replay. This is a sampled mutation set. It
leaves branches and combinations outside the tested cases.

| Lean join | Functions | Approved sites | Residual checks |
|---|---:|---:|---:|
| Portable native64 | 450 | 3,045 | 1,521 |
| Portable wasm32 | 450 | 3,045 | 1,521 |
| Hosted native64 | 802 | 4,549 | 2,266 |

The two portable counts describe the same source. The hosted count
includes the portable input and the vendor graph. The counts do not
add. Approval applies to the checked sites and leaves execution,
bindings and host behavior subject to the limitations above.

Coverage totals are 25 rows at rung 3, two at rung 2 and one at
rung 1. Three source rows are complete, 22 partial and three dedicated
test rows replayed. Public Rust storage, collection construction, trait
callbacks and cross-call lifetime requirements still prevent a
whole-crate rung 3 claim.

## Second pass on 378c10b8

Merged ff3c572c6 and refreshed the dependency copies, including base
snapshot 004. Its renamed codec helper removes the need to edit a
private name in the join. The new origin reader needs a separate scratch
loan. The js/value projection header now starts with a type id and a
length-prefixed mode instead of a GraphQL flag. The initial replay with
the old header failed two hosted groups. The adapter now transports the
mode verbatim. The Rust expectations are unchanged.

The previous four joins had no duplicated names, Slice[i64], dynamic
eq_at needles or local arrays above 4 KiB. There is no local f32
arithmetic. The new Unicode reader has a 16,000-byte scratch array.
The Wasm build now reserves a 1 MiB stack. Joined builds check unresolved
calls. The compiler pin comes from the active pin file, and the runner
compares it and the compiler digest again after mutation tests.

## Request HTTP

K now writes both static preload and prefetch refusals. The Rust shim
binds the emitted bytes to a static lifetime and reboxes the bytes K
published. Mode, name, error, field and admission operations use the
same calls in the overlay and direct replay. Added ASCII endpoints,
adjacent invalid punctuation, non-ASCII tails and small output loans.
The enclosing request object belongs to request.rs.

The first HTTP mutation run accepted removal of the UTF-8 guard. The
eight-byte output also refused the longer diagnostic. A 96-byte loan
now isolates that failure from the small buffer case. The integrated
collector matched 1,316 records with 119 replacements.

## Upload

K supplies exact wording for all six refusals. A static lookup in
the facade binds those bytes to the Rust lifetime. The trace now also
includes relative scheme candidates, mixed case, missing counters,
numeric overflow, malformed suffixes and zero remaining capacity before
the event, id and data writes. Fields become visible together.

## Socket offers

An iterator is marshalled as bytes and cumulative ends. K now commits
the ordered protocol table and text together, after validation. The
facade materializes Vec<String> only from those output spans. Duplicate
vectors include the first and second tokens repeated at position three.
Private tests cover corrupt ends, trailing bytes, short tables, short
outputs and exact fit. The native Plan encoder writes the error strings.

## Local network

K requests the prompt callback, release store, acquire loads and
acquire-release exchange separately. The host runs those operations
on the original two atomics and uses Once for exclusion and poisoning.
K decides when to request each operation, the next value and whether the
fact moved. The collector runs launch_once twice, refuses a second
callback, and compares all sixteen ordered report transitions. This
tests the serialized protocol. No scheduler exploration was performed.

The first network fault run hid a missing prompts load because the
simulated prompt bit was false. The command trace now asserts the load
itself. An empty WebSocket offer with an HTTP address separates an
absent offer from a bad address. A full one-byte cache can publish the
negative row for a one-byte setting without asking for more storage.
Native diagnostic checks include invalid UTF-8, invalid status, exact
fit and both short prefix and short quote destinations.

## Retirement

Each host handle holds a K slot table for its current generation and
immediate successor. K controls the reference count, failure bytes,
publication, generation switch and stale or exhausted slots. A fresh
window detaches the successor from retired data so the last handle can
free a retired window. Rust leases the immutable prefix through OnceLock,
provides the synchronization and passes opaque Arc identities to K for
comparison. Additional traces retain the old loan through a second
retirement, clone both before and after retirement and drop in varying
orders. Empty text remains distinct from an active generation.

The first integrated retirement build failed the Rust missing_docs
lint. Restoring module, type and method docs kept the lint intact.
The overlay then passed 94 checks and matched 1,468 records with 139
substitutions. All 40 seeded retirement faults were refused after tests
for undersized and exactly full metadata, invalid high water marks,
a full data slab with an empty message and an unknown operation on a
retired instance. K lifetime checks use one-based slots.

## Process requests

The process constructor now publishes method, target, raw bytes,
independent limit, stream and socket flags. K emits ProcessOp names,
sizes and declared kinds. The facade supplies the empty fields of the
enclosing Request. The clock trait has no implementation here. K issues
requests for advance, due and owed and verifies the completion identity.
This last interface has private tests for stale completions, busy clocks
and lost presence bits. It makes no claims about any host scheduler.

## Lease defaults

The reference declares three host traits. Its only concrete bodies
are the two default hooks. The collector implements a provider that
panics if either default reads or writes. Both hook success results
come from the unchanged trait defaults. K also tests a private trace
of wake, one-shot transfer, repeated take, error, cancellation, late
grant, persist, fence, finish and release. The latter trace has no
concrete Rust provider in this crate to compare it with.

### Listener

Each step of admission returns a span or requests one prefix resolution.
The driver borrows the corresponding slice and returns the resolved bytes.
The default, spellings and all refusal text come from K. Reader replies use
a ticket and triples of unsigned counts. The source declares a reader alias
only. The K protocol also tests stale replies and malformed or short rows.
The integrated collector matched 1,601 records after 149 substitutions.

### Manifest filling

The driver lends cumulative secret name and value ends with their bytes.
K selects the last match, as collecting repeated keys into a BTreeMap
does. It makes the placeholder, tracks the first insertion point, asks
for the environment or parser as needed and renders fields in order.
The launch entry point is a host callback held by slot. The Rust source
provides no implementation of the external launch context. The integration
run with both constructors replaced matched all 1,610 records.

### Drawing

K builds a list or object from argument and name spans, including empty
objects, then writes Plan events and frame data with causes, optional
currentColor, P3 and direction. The host adapter supplies the Frame and
Value loans and materializes the reply. Capture helpers have moved into
canvas_capture.lsrk. All 1,612 records matched after the change.

### Store sockets

K starts the call, selects the mapper, checks ticket, close and quota
precedence and commits the payload and resource from the accepted row.
The parent Store owns the separate queues across calls. A named mapper
overload overrides the result once and clears the call. Tests include a
full queue and a second resource. With 162 replacements the integrated
collector matched 1,675 records.

### Store presence

The K policy index returns a row, a boolean for a reserved key, or the
snapshot inclusion decision. K issues marker and write receipts against
the surrounding store, including whether an optional backend copy is
needed. The integrated collector with 177 replacements matched 1,696
records. Full Store retention and checkpoint storage are separate work.

### Authentication

The refreshed grants vendor supplies origin processing. The adapter
calls K for URL scheme and authority, query iteration, callback selection
and origin admission. Only the environment reads and materialization of
borrowed fields stay on the host. The truncation guard and a cursor test
address nontermination observed in mutated programs. Neither hang was
observed in the unchanged implementation.

### Request construction

Ten tags produce method, URL, header, payload and scheduling fields.
Empty storage differs from no storage and zero continuation differs
from no continuation. The integrated replay including the auth changes
matched 1,750 records after 192 replacements. Subsequent arbitrary work
and callback retention remain outside this slab.

### Encoding

The Display and Piece implementations now use the same K number writer
as positional Plan JSON. Fourteen Rust outputs include the two zeros,
nonfinite values, the shortest subnormal and large integers. The replay
also distinguishes escaped form feed, high surrogates with bad low halves,
truncated output and duplicate names following a nested container.

### Template reexports and snapshot 005

The hosted join now calls js/value's pointer and GraphQL implementations
through a seam ABI. The pointer result is a preorder node id. The facade
keeps a list of borrowed values in the same order while the call runs,
so even two equal subtrees have distinct return addresses. A GraphQL
error publishes two lengths and concatenated message and code bytes.
Plan numeric conversion mode is irrelevant to the identity of a finite
JSON value selected by path. The parser itself still needs native Arena.
The portable template writer and encoder consume flat events and loans.

After the merge at d45a2a5d3 all vendor K copies were refreshed, keeping
base at snapshot 005. The first integration with these copies matched
1,764 vectors through 196 substitutions and passed all 94 main checks.

### Grants

The K scanner retains the next byte, source line, two loan endpoints,
validator phase, diagnostic length and error count. It requests one link
operation at a time. Success emits a source span. Refusal strips only
the exact line-one prefix, adds the source position and continues. At
EOF K checks duplicate process names before either releasing the accepted
spans or discarding the set. The facade lends storage, invokes the supplied
link function and collects the selected slices and diagnostic bytes.
The linked parser, presence policy and process check use the unchanged
grants port. The K list writer emits ordered refusals and first-occurrence
plan origins. It also appends missing declarations to a verbatim spec.

The 34 additional records include no link, default validation, a rejecting
validator, malformed declarations, duplicate names and grant word offsets.
Integrated replay matched all 1,798 records across 205 substituted bodies.
The validator scanner test first failed on process.spawn diagnostics. The
process parser names the target for that error. The scanner now selects
the target span. K tests additionally distinguish a raw error with no
prefix, comment-only lines, scoped Unix admission, short output loans,
out-of-range scan offsets, and invalid list endpoints.

### Compiler boundaries after snapshot 005

The open rows are capture jobs, declared fetches, the crate root, retained
request work, dynamic data sources and the main store. The source probes
in repro isolate weak foreign handles, a retained callable, reentry,
typed interfaces, portable Arena emission and loans. A closed action
table works for local permission, generation and lease policy. It cannot
intercept writes via a previously exported weak mutex handle. An index
can replace a loan inside the store but it does not supply foreign code
a borrow rooted in the original map. Native Plan and js/value import
still need a portable allocator for the shared graph. The root reexports
also depend on the open provider interfaces. These six rows include
further implementation work beyond the individual probes.

The portable and hosted orders have no duplicate or missing prefixed
declarations. All eq_at needles are byte literals. The two f32 thresholds
in the number vendor are typed local bindings. There is no Slice[i64].
The Wasm stack allowance is 1 MiB for the joined replay. There is no
source transcription from Rust to K in the build.

### Replaying the second pass

The stock and integrated runs each passed 127 checks across seam,
logic ABI, Caltrain data and plan analysis. The final committed join
uses 1,748 portable and 50 hosted records. Node ran the 149 portable
groups. Optimized native, checked native and Pilot agreed on those
groups and on the seven hosted groups. All 134 selected edits failed
at runtime under the three-arm test runner. The two isolated release
builds used only the joined K sources. Lean leaves dynamic checks
in both libraries. See evidence.json for the per-target counts.

The separate kmutate pass uses seed 1 and up to 40 changes per file.
Run oracle/audit.sh from a checkout with kmutate on PATH. Each trial
rebuilds from relative paths in the tool's copied root. The dependency
walk in oracle/fault.py selects committed vectors that reach the changed
module and includes K-only guards. The script uses laser run for a fast
focused comparison and laser test on native64 for the modules listed in
its case statement. This sampling is independent of the 134 edits above.
The lib sample also runs two extra copies with a renderer or release
failure injected. Both copies must refuse publication. The original Plan
calls still run for every unmodified comparison.

Early samples used snapshot 004 and earlier vector sets. The implementation
lines in the recorded samples are checked against the final files. The
unchanged focused checks ran again with 005, along with the full three-arm
replay. The text helper's final focused replay also passed on all three
arms with 1,302 vectors and 34 guards in 112 groups. A changed loop
condition can make the compiled test nonterminating. The native runner
bounds each child to 30 CPU seconds. Such an exit rejects the changed
program, just as a nonzero test result does. The sample results include
the file, location and source in oracle/kmutate.tsv. Related equivalence
arguments refer to the copied program and its input representation.

The final sample totals 937 changes across 24 files. There are 40 per
file except the reexport bridge, for which the tool found 17 possible
changes. It refused 920. The remaining 17 are accounted for individually
in mutation-survivors.tsv. This includes three changes to an early
invalid-tag check. The Plan release routine independently rejects tag
255 before any caller output is written. The other cases involve capacity
checks, overwritten initializers, fixed ASCII names or unused information
in the representation. This sample cannot establish exhaustive coverage.

## Clean checkout audit on 2f0700f0

The new run uses the Rust toolchain selected by the environment. The compiler
pin advanced during a check on 378c10b8. The check stopped at the pin comparison
and the next run used the new compiler throughout. The contents of base remain
at snapshot 005. The other libraries are copied at 9a723f226 except grants,
which is copied unchanged from 57ddbe47c. The new grants parser in e86a7aec9
failed the Lean cutpoint check in gr_origin, including in focused builds. This
also stopped verification of its callers. I restored the last verified copy as
a unit. Newer grants fixes are therefore outside this result.

The first instrumented overlay matched all 1,859 records while recording zero
successful K calls. Cargo had reused a shared target. In particular, an
environment setting alone did not isolate it when the cargo launcher sourced
the shell environment again. The check now creates independent target trees
and passes --target-dir on the command line. The generated bindings increment
a per-thread counter only after the K ABI returns success. At exit a Rust
method records its identifier if the counter advanced during that invocation.
This includes nested calls, and does not imply the whole method runs in K.
The check requires every identifier in oracle/observed.txt and checks each
rung 3 source file against the actual observations. Only observed method
names count in rung3.replacements. Missing observations remain visible.
The standalone Rust tests and inline test text are checked against the
original files. All generated work stays under a fresh temporary directory.

One generated case changed the K port. At round 298 the stock loose JSON
reader decoded a backslash-u escape with the four bytes +061 as the letter
a. The strict four-hex-digit decoder rejected it. Rust hex4 calls
u32::from_str_radix and accepts that sign. The loose K field reader now
accepts the sign followed by exactly three hex digits. The duplicate-key
reader retains strict JSON semantics. The collector carries both cases,
invalid digits in each place and a minus sign. A dedicated mutation flips
the sign. The seeded comparison uses stock Rust and the portable native
archive directly for one million rounds, including discarded base64 bits,
surrogates, malformed strings, whitespace and control characters, damaged
percent escapes, URL components, signed zeros, exponents and cache errors.
Its scope is listed in README.md. It does not exhaust every parser.

The fetch adapter asks K to select a declared row. Two separate subprocesses
exercise the missing-source panic for request and reply against both stock
and overlay. The replay compares selection indices including the missing
sentinel. The size test covers the last ordinary u32, the reserved maximum,
2^32 and u64::MAX. Adapters use checked conversions for table lengths.
The replay also compares numeric field results bitwise, treating NaNs by
class. Sun path limits come from the target. The local machine was macOS
arm64. Linux results still need a run on that platform.

The file totals use newline counts. Each of the 28 source and test files
was one line shorter by that convention. Static call analysis found all
222 local functions reachable, 203 through vector calls and the remaining
19 through K guards. That analysis tests connectivity only. The runtime
claims here come from replay, mutation and the narrower overlay trace.

### Results at 34d2bac36

I ran ./check.sh in an extraction of git archive HEAD. The archived
crate had 741 files before and after the run, all with unchanged
modification times and SHA-256 digests. This includes the previously
committed evidence and vectors. I copied the new evidence to the branch
only after the check finished and compared the regenerated vectors with
the committed records. The K-only builds used that extraction with both
Rust source variables unset. The local checkout audit matched all 643
vendored K files against the revisions above.

Both the stock and integrated builds passed 127 checks. The three-arm
replay passed 164 portable groups and seven hosted groups, covering
1,916 portable and 51 hosted records plus guards. Node ran the 164
portable groups. All 140 deliberately changed expressions failed at
runtime. The collector linked to the overlay emitted identical bytes
for all 1,967 records. The trace covered 183 methods in 24 Rust source
files. The remaining 24 installed names are excluded in coverage.csv.
The two missing declaration cases panicked with the same public text in
both executables. See evidence.json for Lean counts and command lines.

The focused audit now extends to all 30 local implementation modules.
The first sample on the partial parents exposed missed state transitions,
overflow and capacity checks. The first new capture tests still missed a
short single buffer and an exponent marker. I added individual loan
shortages and both exponent cases. A header test had supplied an already
set Accept bit, hiding a changed Content-Type flag. The new test starts
at zero. The loose reader needed a backspace case. The unpadded base64
decoder needed an input with both a complete group and a partial tail.
These additional focused tests live in oracle/audit_guards.lsrk and run
in oracle/audit.sh. They are separate from the main replay counts.

The sample has 1,177 changes, 1,154 refused and 23 surviving. The reasons
in mutation-survivors.tsv apply at the public boundary. For instance the
private path helper is reached only with inputs bounded by its callers.
The hosted fetch rewriter scans finite decimal numbers and quoted strings
emitted by the validated value writer. Its defensive checks for missing
closing quotes and malformed numbers cannot fire on that representation.
The focused runner rejects traps and CPU-limit exits as well as different
results. A refused sample does not by itself establish which mechanism
stopped it. The separate 140 edits require a positive failing-test count.

## Independent reviews and compiler 91ed8193

The dependency baseline is 513a16a27, including base 006. The previous
grant fallback is gone. The current compiler accepts the upstream
Unicode and origin code with Lean. All twelve base directories are
checked before either build. The original first-slice timing and RSS
measurements above remain the baseline.

The old adapter transformed a parsed JSON value into text and then
called the shared text reader. That imposed a limit Rust did not have.
Both sides now walk the same existing typed value. A heap stack lends
nodes to K in preorder and retains their borrowed references on the Rust
side. The K reader reconstructs parent links and child counts, retaining
integer tags. It can reject a malformed loan without interpreting it as
a new JSON document. Stock and K-backed lookups agree through 512 levels
for the tested arrays and objects.

The key index and grant validation changes remove two separate sources
of repeated work. The key trie stores four u32 fields per distinct byte
prefix. It trades memory proportional to input key bytes for bounded
sibling walks. The copied grant parser orders and deduplicates a set for
later queries. Validation only needs the first error, so the seam uses
the same entry parser with a fresh scratch offset per line. Grant
normalization and admission still have their own algorithms. The
scaling test checks both sides of the late-refusal cases. No timing
threshold is imposed on a shared machine.

The original seeded generator runs against the direct ABI. The new
million-round comparison links the same public caller to each release
library. Rust thin LTO is necessary here because the pinned Cargo
profile emits LLVM bitcode that the local system linker cannot consume
directly. The first exploratory run matched 1,000 digests of 1,000
cases each. The separate paired vector collector compares the actual
records, including each rendered error.

The old trace saw an arbitrary successful ABI call. Each method now
requires a named set. Lazy callbacks are traced when called. The
independent negative control demonstrated the distinction particularly
well for field_str. A fallback to the Rust body still entered a real K
after_key helper as well as the dummy call, while never entering the K
string decoder. The named check catches that case. Four result
perturbations additionally verify dependence on the ABI answers.

Portable replay exercises 2,018 vectors and 51 guards. Hosted replay
exercises 79 vectors and seven guards plus two private js/value tests.
The same guarded sources feed the main mutation pass. A separate
per-file sample gives the results in oracle/kmutate.tsv. The local
arena probe and the complete hosted Wasm run both succeeded. Remaining
interop issues involve borrowed results tied to mutable storage, weak
ownership, retained callable values and open trait dispatch. See the
probe notes and coverage table for ordinary implementation work as well.

### Repeated scale measurements

I ran the two executables from the clean check seven more times with
the argument `scale`, alternating which executable ran first. The table
shows median elapsed milliseconds. Raw nanoseconds for every trial are
in [the scale samples](oracle/scaling-91ed8193.tsv). Stock uses the Rust
release profile. The overlay uses a debug Rust caller and the release
K archive. These wall times include scheduling delays and are unsuitable
for a claim about which implementation is faster.

| Call | Size | Stock ms | Overlay ms |
|---|---:|---:|---:|
| Duplicate keys | 500 | 0.082 | 0.060 |
| Duplicate keys | 2,000 | 0.245 | 0.172 |
| Duplicate keys | 5,000 | 0.633 | 0.491 |
| Session parse | 500 | 0.087 | 0.158 |
| Session parse | 2,000 | 0.304 | 0.616 |
| Session parse | 5,000 | 0.762 | 2.135 |
| Grant validation | 2,500 | 1.472 | 0.923 |
| Grant validation | 5,000 | 2.786 | 1.825 |
| Grant validation | 10,000 | 4.666 | 4.087 |
| Grant validation | 20,000 | 19.730 | 12.072 |

The [91ed8193 preload benchmark](oracle/bench-91ed8193.txt) ran 550,000
validations per arm per iteration with 200,000 accepted in each.
K took less time in seven of nine post-warmup pairs. The peak RSS for
the combined process was 2,097,152 bytes. This measures the two paths
in oracle/bench.rs and includes the caller's temporary string.

## Shared DataSource and Store on compiler 335a4d45

The CLI bake loop checks app IDs, supplies an empty Store, selects a
ready source, saves per-call read and entropy deltas and revisits host
facts with the original arguments. The interface in
[shared/data.lsrk](shared/data.lsrk) owns the call and result rows.
It covers this synchronous subset. A K caller supplies a named driver,
keeps the arenas alive and supplies the Plan encoding and type checks.
[EXPORTS.md](EXPORTS.md) records the tags, required trust in snapshot
decisions and single-invocation lifetime.

I used public nested records and sibling arena loans for this caller.
The build copies one file verbatim beside an independent caller.
The caller dispatches by driver and operation, reads the snapshot,
completes the active ticket and updates host facts without an app call.
No K join, Rust adapter or imported host function participates in this
test. The original joined library still supplies the integrated Rust ABI.
Open trait implementations, retained captured callbacks and the full
transactional Store remain separate work. The compiler probes still
give the diagnostics in [repro](repro/README.md).

The new Rust collector calls the stock trait, including the default
query wrapper, and reads a real Store. It checks three reserved prefixes,
an absent key, invalid text, a locked name, entropy and an external read.
It emits 15 rows. Placeholder and flag expectations encode the branches
in contract/cli/src/bake/mod.rs in the collector. These expectations
model those branches. The CLI itself stays outside the test. The test request
uses its URL as the payload. The K interface carries arbitrary payload
bytes. The probe uses text arguments and does not test a full Plan codec.

The initial import probe reported LSR0202 for unused imports and then
LSR0102 when the refresh import was omitted. Importing just the required
set fixed it. The first standalone Rust link reported “could not parse
bitcode object file”. Matching the stock thin LTO settings fixed it.
The first 40-fault sweep missed six edits. The final caller separately
checks the shorter and longer prefix of a name and bad span bounds. A
second copy with only the pool ceiling reduced from u32::MAX to eight
bytes forces capacity refusal on payload, reason and placeholder. It
checks the old row and ticket after each failure. This exercises the
ceiling calculation and failure paths without testing actual allocator
exhaustion. A duplicated block during that harness edit gave a Python
NameError for root. I removed it and reran the checks.

The 18 ordinary tests comprise 15 stock cases and three direct K tests.
They passed under optimized native, ASan/UBSan, Pilot and Wasm. The
capacity probe runs on the first three. Evidence for this interface is
reported separately under `shared`. No original Rust file changes rung.

Using the stock dependencies, ABI and release archive from the full
check under 335a4d45, I reran [the same preload benchmark](oracle/bench-335a4d45.txt)
while the checks were active. Each batch accepted 200,000 of 550,000
names on each side. K took less elapsed time in four of nine measured
pairs. The combined process peaked at 2,129,920 bytes RSS. The variation
between runs and shared-machine load preclude a speed claim.

The rerun of `./oracle/audit.sh shared/data` rejected all 40 edits
with seed 1 and no timeouts. The 30 unchanged modules retain the
91ed8193 sweep (1,153 refused of 1,175 with 22 explained survivors).
[The combined sample](oracle/kmutate.tsv) identifies the module for
each change. Only shared/data.lsrk was sampled under 335a4d45.

## Independent audit round 3 and compiler 3214567e

The [response](AUDIT-RESPONSE.md) describes G1 through G3. The original
K functions agreed with Rust on the new edge inputs. Their missing
vectors let two wrong edits pass. Adding 48 stock records changed the
portable comparison to 2,066 rows in 177 groups. The 79 hosted records
still run in ten groups including the two private dependency tests.
Both generators agreed for one million rounds each. Independently
building the two edited libraries broke the direct generator at rounds
15 and 0. The [main list](oracle/mutations.tsv) now has 150 rejected
changes. Version 2 test reports must identify the one requested path,
list the passed or failed tests and report a complete run. Native and
Wasm Lean approvals rose from 3,640 to 3,647 per portable target and
from 5,232 to 5,240 for the hosted verification.

### Result dependence

The check runs a normal overlay and a second, disposable build with
stock body switches. Each method has a fresh process and a targeted
result fault. A successful normal call must be sensitive to the change.
An unchanged stock answer under that fault fails the dependency gate.
The stock branches were refused for all 207 entries. Of the modified
K results, 121 changed output bytes, six failed a stock test suite and
80 reached a Rust panic in the probe. All 80 panics occurred with a
deliberately altered K result. They include checks on enum ranges, lengths
and lifecycle receipts. A failure of such a check establishes less than
a different decoded value. Neither claim proves that every branch uses
all of its inputs. The two audit examples changed real output lines and
the original bodies kept those lines unchanged after calling K.

The first trial caught no effect for five constructors. They consumed
the header fields without needing the scalar end position. Changing a
returned stream bit covers all ten constructors. A trial of the
loopback fallback also changed a nested URL parse, which masked the
discarded loopback result. Restricting that probe to the exact ABI
symbol isolates it. The negative build boxes four iterators for a common
return type and restores all eight retirement methods together. Their
Rust Arc representation is incompatible with the replacement's K
reference counts. The measured overlay contains no fallback switches.

During setup an exploratory Cargo invocation reused an old target and
rustc reported missing probe methods. Passing an explicit target path
fixed this. A draft fallback generator stopped at a closing delimiter
inside the presence closure. Matching the whole closing line fixed it.
A trial also pointed the negative manifest at the measured workspace.
The branch-hit marker caught the error. These trials were in scratch.
The complete check uses a new target for each of stock, overlay and
fallback and asserts each switch hit. Probe processes have a time bound.
Only an observed change, failing Rust test or diagnosed Rust panic
provides evidence. A build error or a timed-out comparison aborts.

### Standalone native session

I continued source.rs in [shared/native.lsrk](shared/native.lsrk).
The single-session K module owns handler IDs, synchronous answer bytes
and the ordered index. It validates the full replacement before editing
the active rows, reuses high-water storage, and binary-searches keys.
The snapshot input is ordered like the source BTreeMap. The caller lends
a key and holds a host ID by value. The K module sees the latest table
at invocation time. A caller replacing that table with an empty map
still has a synchronized session. Host IDs stand for named operations.
The Rust overlay still owns its open-ended, shared callback lifetimes,
mutexes and table. The K caller exercises the table independently of
the key parser, which already has its own integration checks.

The new collector holds two callable handles across a host replacement
and removal, then publishes and clears a table through cloned Native
handles. Thirty stock cases cover delegation, missing names, owner
suffixes, cached binary bytes and empty values. Three K tests cover
registration changes, malformed replacements, duplicate keys, prefix
order and empty names. The 33 tests passed on all four paths. Lean
approved 73 sites per target and retained four checks. The existing
DataSource caller still has 18 groups and one capacity refusal test.
K-only mode ran from a fresh git archive without Rust sources.

In the first native slot sweep a mutant deleted an append and left
a length-controlled loop spinning. I stopped that run and changed the
growth loops to use the initial deficits. Search is bounded by the 32
bits of its index. The next sweep missed an empty key, a reversed
prefix and an incomplete final triple when the preceding bytes were
otherwise valid. The extra direct test isolates those boundaries.
The first scripted edit of the collector path had a quoting error.
The corrected collector compiled and matched the committed cases.

[Preload samples](oracle/bench-3214567e.txt) used the full check's
release library and the stock artifacts. K took less time in seven of
nine measured pairs. Each arm accepted 200,000 names out of 550,000.
Peak RSS of the combined process was 2,113,536 bytes. These are timings
of a single operation on a shared macOS arm64 machine.

With the empty and prefix cases in place, the final native slot sweep
refused 40 of 40 edits with no timeouts. The current compiler runs also
refused 40 auth edits and 37 encoding edits. The other three encoding
edits preserve the answer. Together with the retained samples, the
32 modules have 1,233 refusals and 22 documented equivalent edits.
[The receipts](oracle/sweeps.json) identify the compiler and source
snapshot for each sample. The recurring 150 edits run separately.

## DataSource and Store for semantics/difftest on 3214567e

The consumer's Oracle returns raw grant text and answers queries by
source and canonical argument list. It shares its transcript between
handles. The observer hydrates persisted slots by stripping Store::STATE
from snapshot keys and keeps the latest encoded bytes across actions.
The CLI used only a read snapshot and deliberately hides every runner
prefix. Publishing STATE as a secret would change read counts and expose
it to the wrong caller.

I kept the existing ABI and added [a sibling module](shared/state.lsrk).
It stores grant text, ordered names, a query cache in the existing
answer format, a runner map and ordered write journal. Checkpoints
record the journal position. Each write stores both old and new spans.
Reversal is newest first. Reusing a journal slot cannot change an
older value because the pool bytes are immutable. Secret visibility
and reads use the existing data module. Live keys and declared signatures
have stable indices. Lookups are linear and memory use grows with the
bytes written in the session, including superseded values. No retained
pointer or foreign callback crosses a K invocation.

The declaration index selects a signature in the consumer plan. The
driver names a query operation. The caller's canonical encoding must
distinguish argument sequences. Sharing answers between resources is
valid for a deterministic source with a fixed seed and plan. Other
drivers can still use separate resource slots in the original data API.
Plan generation, value decoding, the persistence byte limit and the
consumer's actual boot and event processing stay with semantics/difftest.

[The stock program](oracle/runner_state.rs) exercises the real Store
and the default DataSource answer with a small query implementation.
It generates 48 transaction prefixes, 24 source calls and nine key
cases. The two private tests cover tickets, declaration order, cache
keys, refused edits, grants and rollback across keys. The independent
caller passed 83 groups on native, ASan/UBSan, Pilot and Node Wasm.
Lean approved 106 sites and retained 13 per target. Three tests in a
separate copy use a 16-byte limit and inject rejected byte and journal
pushes. They passed on the same four paths. This exercises refusals
without allocating 4 GiB.

During setup the new Rust collector collided with oracle/state.rs.
The first run reported E0425 for harvest, access, defaults and dispatch.
I restored that file byte for byte and used runner_state.rs. A draft K
checkpoint needed an explicit return type. A mutable slice narrowed
with take lost edit access. The caller now uses the full buffer and
separate exact and short arrays. I stopped the initial mutation run
before it wrote a TSV to exercise allocator failures, the initial
live bit and the journal high water mark directly. The revised sweep
uses the Wasm stages of the same check as its fast comparison.
