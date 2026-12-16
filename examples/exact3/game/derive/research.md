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
The max-to-min seed in deadline.rs passes the other ordering to the
same K loop. A distinct test changes its production comparison. The omission probes leave the original tests untouched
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
Rust median 937,417 ns (805,083 to 1,350,125), K median 1,694,542 ns
(1,604,625 to 2,781,875). K was slower in this run. The K path includes
packing two arrays and crossing the ABI. Shared-host timings of this
operation alone do not predict game performance. The input takes 49,152 bytes,
both result types 16 bytes, and the K argument arrays 18 bytes. These
are type sizes, excluding ABI spills, allocator overhead and code. Neither
path allocates in the reduction. No process RSS or end-to-end game time
is inferred. Raw samples are in oracle/bench.csv.

## Mutation campaign

The [live sample](oracle/mutations.tsv) covers all twelve canonical
implementation files, including zero candidates in types.lsrk.
The [shared sample](oracle/shared-mutations.tsv) covers the other two
implementations. The generated sibling copies reuse the original bodies.
Each kmutate command tries up to 40 faults with two workers and seed 1.
The fast stage runs only selected K tests under development Wasm.
For survivors the driver runs the wider declaration, codec or importing
consumer suite. Every baseline must pass on an unchanged copy first.

Of 466 sampled edits, 462 failed and four were
[equivalent](mutation-survivors.tsv). No fault timed out. The added
tests distinguish the first tracked name, multiple distinct earlier
looks, a short float read with no destination space and an excessive
sequence count. The previous campaign included a nonterminating walk.
The current sample supersedes it and uses a 30-second Node deadline.
Both [canonical](oracle/mutation-manifest.json) and
[shared](oracle/shared-mutations.json) manifests are checked against
the live checkout, including TSV contents and source text by line.
Twelve additional named seeds in the default check require an actual
test failure. The two bridge omission checks require a Cargo test failure.

## Update 7

The [pre-edit run](oracle/update7-baseline.json) reproduced 36 tests on
the three native arms and Wasm, 1,000,778 differential inputs, six
derive tests and 60 asset tests. The compiler selected by the lane was
the same pin as the preceding run. Release Lean went from 860/1,847
sites to 951/1,990 after the audit changes. There are 1,039 residual sites. No claim of full static
verification follows.

The shared types module supplies all 14 public records. A mutable slot
slice transfers tag and flag state across the calls module boundary.
The consumer allocates initialized storage. K validates and fills it.
The eager Rust unwrap_or evaluates the successor even with an explicit
tag. Sixteen cases run the original data.rs with overflow checks and
debug assertions independently on and off. They compare the wrapped
or panicking outcome and check the failed slot stays unpublished.
The game workspace enables release overflow checks. A caller can
override them. The compiler wrapper forwards explicit flags to the
proc macro. The matrix also compiles actual consumers of both macros.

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
matched the message and K refusal. The separate macro tests compare a renamed alias and all five
shadowed built-in names. The million-input tests also force the K
continuation paths at six-byte boundaries. There was no multi-gigabyte
host allocation. The adapter still indexes declaration rows with u32.

The integrated core development target passed all 5 tests. Compiling
each original look module as a standalone test binary against the same
core library passed 4 look_bake and 5 look_rows cases. These are selected
core modules. The full Cargo suites are derive and asset.

## Repository validation

The previous aggregate gate timed out in LLP metadata at 60 seconds.
On the integrated tree, `npm run check` passed in 53.18 seconds. It
checked seven budget categories, all 22 cap regressions, issue format,
337 LLP documents and 2,475 references, with zero errors or unchecked
entries. The audit diff passes `git diff --check`.

One standalone invocation of the seeded replay omitted check.sh's
Darwin linker selection and invalidated the native entry. Its final
diagnostic was `clang: error: linker command failed with exit code 1`.
It received no credit. Running the same edit with `./check.sh replay`
gave 45 passes and exactly one failure, test_first_track, in all
three arms. The unchanged replay passed all 46 plus 59 shared cases.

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

All 80 mutations of the construction and core descriptor modules
were refused by the focused Wasm stage. Earlier testing exposed missing
coverage for a changed Cue guard, wire-only declarations, trailing bytes
and a too-large event count with a valid prefix. Those checks remain in
the importing consumer. See [the response](AUDIT-RESPONSE.md) for the
clean rerun and the remaining host boundaries.
