# Derive experiment

## Look deadlines

On the pinned release macro, the two argument orders, either absent end,
zero, the full-width maximum and an untracked look match the K reduction.
The initial replay rejects changing the comparison to choose the earlier end.
Track computes the optional ends outside the reducer, as in the original.
The reducer retains one u64 and borrows input slices without allocation.
This slice alone tells us nothing about field classification or list identity.
On this host the default ld64.lld rejected arm64e.x1 SDK stubs. Selecting
the active Apple linker lets both native test arms run.

## Field tables

The first usable table is Identity from sim/types.rs. K computes its
23-byte shape and round-trips its 16-byte body on all three builds.
That self-check alone cannot establish the byte order. The next comparison
uses independent Rust derives and invalid inputs. Parent indices let the
same six scalars describe an array, option, nested record or enum. Shape
construction scans siblings quadratically. Reads and writes borrow a
528-word local stack and publish caller storage only on success.

The vendored graph and value modules are unchanged generated files from
game/data/shared. The 1,578-line generated shapes module is exempt from
the repository source cap. types and digest come from game/data, UTF-8
validation from base snapshot 007. assemble.py imports the complete
text module for UTF-8 and case conversion. It joins the digest with
its private types. The graph and value
modules share types by native sibling imports. No Rust input builds K.

## Generated value comparison

The original derive builds Identity, Packet, Scalars and Prior. The
independent K declarations must reproduce the entire wire shape before
reading any input. Each vector checks decode and skip errors, refusal
details, position and canonical re-encoding. The release native comparison
adds a million inputs, including all low variant bytes, corrupt lengths,
non-UTF-8, float payloads and trailing data. This is a sample, not proof
for custom field implementations. The replay checks four schema changes
against the actual Rust cursor. The generic game/data evolving reader
refuses a retired field even after schema comparison accepts it. The local
gdr_walk in evolve.lsrk adapts that K loop and skips those fields by their
saved shape. No vendored source changed. The accompanying ordered plan
check refuses changes to unplanned enum variants. More complex interacting
changes and per-type constructors need separate evidence.

## Declarations

The fixture harness copies the reference list source into scratch and
adds trace prints around the existing compiler invocations. All original
assertions run. A separate Cargo invocation uses untouched test files.
Interned paths distinguish two modules that export Glow. An empty first
tracks section still counts, unlike an empty ordinary section. The K
classifier accepts plain tuple indices and refuses both missing members
and a deadline method on the wrong field type. Rust remains responsible
for resolving real type names and enforcing traits in emitted Rust code.
K consumers provide that information in the declaration.

The actual macro exports five asset declarations including a multibyte
path, an empty path and a rectangle with more than one separator. The
comparison checks the handle, key, source line, kind and fact range.
Source file and identifier spelling remain with the caller.

## Evidence and limits

The widened generator draws six more declarations with one to six
fields, explicit tag gaps and implicit siblings from a fixed seed. It
supplies independent K tables and derives each type with Rust. The small
corpus has 10 shapes, 798 value cases, 5 fingerprint pairs and 4 saved
schema changes. Every prefix, two one-byte corruptions per position and
a trailing byte are included for each example. The larger release-only
stream compares 1,000,906 cases in process. Refusals compare code, byte
offset, reason, type, tag and reader position. Rust syntax diagnostics
remain outside that byte contract. Coverage is sampled, especially for
overlapping schema changes, recursive types and arbitrary trait bodies.

An identity migration of Packet::Point revealed a missed writer rule.
The input f32 bits 0x7fc00001 must write back as 0x7fc00000. The old
copy of the scalar span retained the payload. The migration path now
passes float words to game/data's gd_put, preserving signed zero and
canonicalizing NaNs on write. Every accepted small input also checks an
identity migration. Tests check the event text offset and require zero
for other events. The nested offset loop failed Lean cutpoint checking
inside the corpus while loop. A separate helper keeps both checks.
A test also hit LSR1003 by trying to edit the backing array of a shared
empty prefix. Separate offset storage fixes the alias.

The declaration harness observes the actual compiler on four combinations
of debug assertions and exact_game_development. Seven native look_bytes
compilations cover absence, missing digest, invalid digit, overflow,
success with a leading plus and zero, wrong identity and wrong digest.
The missing release-Wasm rows branch is a direct K refusal test. It
does not claim a Rust Wasm compilation. The attribute harness preserves
the original diagnostics in refusals.txt. K compares categories and
flags. rustc still owns token locations, expression evaluation and type
errors. A Rust field may supply its own shape and implementation, so a
valid structural encoding is only a necessary condition for such a type.

## Integration

The native shell substitutes field action selection and enum lookup
during actual Rust execution. The host constructs typed fields through
game/data and uses its slot skip functions. The K structural codec is
independently differentially tested. The adapter cannot reflect over
Rust's Data trait. The K-only approach is the field table in EXPORTS.md.
The original max-to-min fault in deadline.rs changes which K reduction
the adapter calls. The omission probes leave the original tests untouched
and suppress the deadline result or field dispatch in the test bridge.
They must fail the corresponding deadline and handle cases.

The first overlay attempt had a Rust bool dereference error. The first
dependent run then reported E0463 for exact_game_core in audio/src/command.rs.
Adding the bridge directory to rustc's dependency search path fixed
transitive linking. The untracked expansion golden remains byte exact.
The one ignored derive doctest and two ignored asset doctests are the
upstream selections. No test is filtered on either positive run.

## Baseline

The two-track Look workload alternates the order of 500,000 calls over
1,024 inputs. On this shared arm64 host 11 pairs had matching checksums.
Rust median 877,667 ns (857,666 to 7,132,458), K median 3,719,042 ns
(1,565,667 to 16,477,958). K was slower by median in this run. The
overlapping ranges and the previous measurement's reversal of the median
ordering make this unsuitable for predicting game performance. The input takes 49,152 bytes,
both result types 16 bytes, and the K argument arrays 18 bytes. These
are type sizes, excluding ABI spills, allocator overhead and code. Neither
path allocates in the reduction. No process RSS or end-to-end game time
is inferred. Raw samples are in oracle/bench.csv.

## Mutation campaign

The first pass used kmutate seed 1, its default cap of 40 per
implementation file, two workers and the committed Wasm replay. The
small declaration replay uses a development Wasm build. The full replay
uses release. Both verify with Lean. The seven implementation files
provided 280 samples. The shared type file provided no candidate.
[Raw results](oracle/mutations.tsv) preserve the original line numbers
and input text. Evolve gained ten lines at the float writer after the
first pass. The campaign sampled branches, not every possible change.

The first pass refused 226, left 53 survivors and timed out once after
600 seconds. Forcing the walk to enter stage zero on every iteration
prevents returning from a compound value. The Wasm driver now has a
30-second Node deadline. The original timeout is reported separately.
The [rechecks](oracle/rechecked.tsv) apply surviving edits to the widened
suite. Seed is the one-based row within the original per-file result and
column is zero-based. Ambiguous repeated operators give 61 checks on 53
seeds, 58 rejected and 3 [equivalent](mutation-survivors.tsv). Thus 276
of the original 280 were rejected after adding checks. The final tests
catch a bad parent before indexing, duplicate look ordering, precedence
of a bad unit, truncated output and an old string too large for its new
bound. No credit is taken for the three equivalent edits or the hang.

The reproducible default gate also tests 11 named K changes in isolation
with laser test. It requires a completed run and a failing test for each.
The two bridge omission checks require a real Cargo test failure. These
are independent of the sampled Wasm campaign.

## Update 7

The [pre-edit run](oracle/update7-baseline.json) reproduced 36 tests on
the three native arms and Wasm, 1,000,778 differential inputs, six
derive tests and 60 asset tests. The compiler selected by the lane was
the same pin as the preceding run. Release Lean went from 860/1,847
sites to 946/1,981 as the shared operations and full text module entered
the build. There are now 1,035 residual sites. No claim of full static
verification follows.

The shared types module supplies all 14 public records. A mutable slot
slice transfers tag and flag state across the calls module boundary.
The consumer allocates initialized storage. K validates and fills it.
The eager Rust unwrap_or evaluates the successor even with an explicit
tag. Sixteen cases run the original data.rs with overflow checks and
debug assertions independently on and off. They compare the wrapped
or panicking outcome and check the failed slot stays unpublished.
The game workspace enables overflow checks in both supported profiles.

The component adapter supplies path spellings and section numbers.
K emits one column for a repeated look and links
its column to a later track. A temporary immutable view of editable
record rows failed with LSR0105. The single output pass avoids a second
table. Asset paths still need rustc resolution for aliases and custom
constructors. A probe caught an identifier shadowed by a type spelling
in the adapter. The corrected fixture uses both names independently.

The larger comparison includes 128 extra raw float cases across the
scalar and point declarations. It compares both decoder paths and
identity migration on every input, including canonical output bytes on
success. The unrelated four saved-schema changes remain a small sample.
One million inputs per package normalization, description parse and
bake decision exercise generated Unicode strings and decimal boundaries.
Only the native flag cases compile real include files. The independent
build generator compares the pure string operations and expected bake
decisions, without a million rustc processes.

The new [sample](oracle/refresh.tsv) covers the K implementation files
edited or added in this pass. The type declarations had no candidates.
Of 146 faults, 145 were rejected. The only survivor changes an early
return for a zero-byte mapping. A zero-trip loop gives the same result.
An earlier binding sweep revealed a missing assertion for a repeated
untracked look. The strengthened binding replay refused all 40 on rerun.
The [manifest](oracle/mutation-manifest.json) fingerprints both campaigns
using the source trees saved at sampling time, with compiler, vendor,
test and vector hashes. Historical first-pass numbers describe those
snapshots, including the pre-fix evolution writer. The later survivor
rechecks are recorded separately. No mutation result is consumed by
the default check.

The adapter probes compile a real proc macro and substitute it in
consumers linked against stock libraries. For each macro the challenge
compares the same invocation before and after perturbing one K return.
The stock fallback still calls the real adapter but returns the original
macro's tokens. For the three runtime helpers a second build expands the
corresponding original Rust method. The control observes that result
after running the challenged binary. This also tests the case where a
K call is made but its answer is ignored. Separate Cargo omission probes
exercise the two original tests that depend on deadlines and field order.


## Final consumer checks

The last stage reuses the main run's stock and adapted artifacts. The
initial full run and this additional stage ran consecutively. check.sh
runs them in that order and publishes the combined evidence only after
both pass. The asset comparison uses each of five stock constructors
on one million paths. The generator includes Unicode, embedded NUL,
line breaks, empty components and repeated separators. It caught
7,814 expected missing-separator panics from Rectangle::named and
matched the message and K refusal. An arbitrary type alias, a built-in
name shadowed by a different type and inputs beyond one u32 addressable
slice remain outside this result. None of these checks exercises a
multi-gigabyte host allocation.

The integrated core development target passed all 5 tests. Compiling
each original look module as a standalone test binary against the same
core library passed 4 look_bake and 5 look_rows cases. These are selected
core modules. The full Cargo suites are derive and asset.

## Repository validation

The aggregate npm run check reached the time limit during LLP metadata
validation. It printed `LLP references and metadata: spawnSync python3
ETIMEDOUT`, `Gate exceeded its 60-second budget.` and `2 check(s) failed
in 60.02s.` The separate commands passed 7 budget categories, 22 cap
tests, issue formatting and 2,308 references across 337 LLP documents
with zero errors or unchecked entries. The branch whitespace check
reports the two upstream final blank lines in shapes.lsrk and values.lsrk.
The required byte comparison passes. The comparison excluding vendored
files also passes.

## Published Data interface for game/core

The six consumers listed in [SEAMS.tsv](SEAMS.tsv) represent 4,212
lines by the requesting lead's count. The six files contain 4,206
physical lines. Splitting at each newline counts one extra terminal
empty entry per file. The publication preserves the lead's number in
the seam ledger and leaves the core checkout unchanged. Copying the files in [EXPORTS.md](EXPORTS.md)
provides a K-only consumer with direct sibling imports. The original
derive library remains available under its existing names.

[shared/core.py](shared/core.py) lists the closed declarations independently
of Rust. It emits preorder inputs and label streams. K resolves field
tags, validates ownership, computes identities and builds wire bytes.
There are 30 names and three alternate two-contact layouts. Tick and
Player use their underlying integer codecs. Entity keeps the field order
and ID of the game/store implementation. The game supplies the type-specific
checks for any additional custom field. A closed K operation can live
beside its caller. A foreign Rust Data method remains a host boundary.

[shared/vendor.py](shared/vendor.py) extracts reachable K declarations
and makes helpers private. This avoids a duplicate game/data public API.
The original game/data records, shapes and values are separate,
unchanged siblings. One compiler check rejected missing imports for
GdsCursor, GdsWriter and GdsEvent. Even inferred locals need the record
types named at the module boundary. Another rejected 33 local arrays
in mutually exclusive branches under the 4,096-byte aggregate limit.
The generator now emits one private function per distinct row count,
with exactly one local table. The largest table has 101 rows. An early
Description test had insufficient space because the graph reserves eight
words per wire byte plus a header. The final test covers both capacity
refusal and a successful 640-byte shape in 5,132 words.

The [Rust oracle](oracle/core_shapes.py) uses linked public types where
available. It compiles verbatim private declarations and a debug-only
matrix with the pinned macro. The second configuration compiles the
unchanged InputKind and InputEvent declarations with the extra contact
variant, including their use inside Pending. No test compares a generated
table against its own wire encoding as an oracle. The separate consumer
compares K's encoded graph with the [Rust bytes](oracle/core_shapes.txt).
This checks the wire representation. User-supplied callback semantics
remain a responsibility of each game.

The shared suite passed 59 tests each on native O3, the sanitizer build,
Pilot and Wasm. Both release consumer builds reported 1,268 of 2,467
Lean approvals and 1,199 residual sites. These counts include the test
entry, unlike the standalone library count. The suite also replays the
original record corpus and saved-schema changes, exercises a game-specific
topic predicate and tests rebasing owned text after releasing a loan.

The [two sweeps](oracle/shared-mutations.tsv) initially rejected 76 of
80 faults. A missing exact-name test accepted a changed Cue guard.
The construction tests needed a wire-only declaration, a trailing byte
and a too-large event count with an otherwise valid prefix. Four seeds
were [rechecked](oracle/shared-rechecked.tsv) in five positions because
the condition with two OR operators is ambiguous in the original output.
All five runs rejected the changes. The [input hashes](oracle/shared-mutations.json)
separate the original and strengthened tests. The generated field and
codec modules reuse the already tested implementations. The new sweeps
targeted the fixed descriptor and construction operations.


The Rust-free replay produced the same consumer SHA-256 and all 59
passes per target. The shared suite is wired into check.sh. This pass
ran the focused gate with and without Rust. The earlier full Cargo
results stand separately. Repository validation again timed out in LLP
metadata (`2 check(s) failed in 60.01s.`). The four direct commands
passed with 7 budgets, 22 cap tests, a valid issue format and 2,308
resolved references with no errors or unchecked entries.
