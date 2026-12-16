# Playtest port study

These notes follow the implementation in order. Each section describes
the work at that checkpoint. The [interface](README.md) and [file
ledger](coverage.csv) record current ownership.

## Protocol codec

Snapshot 002 supplies base_encode64 and base_six. The playtest decoder
accepts intermediate padding, noncanonical low bits and ASCII whitespace
except vertical tab. Length refusal precedes alphabet and padding checks.
The decoder leaves an unpublished prefix on refusal. The initial mutation
selector matched two shifts. After narrowing it the changed shift passed
all five tests because dynamic eq_at ignored the comparison. The explicit
byte loop catches it. The original run printed 5/5 passed on the mutant.

The baseline workload encodes a 4096-byte repeating ramp 5000 times per
sample including result allocation. The two arms alternate order for ten
pairs. The initial paired run is in commit f06fc1e0. See oracle/bench.csv
for the most recent rerun. At checkpoint fdf906c3 the following values were recorded. Median elapsed time per 5,000
encodes was 114.03 ms in optimized Rust and 112.56 ms in K. Both allocate
5,464 result bytes per iteration. Rust directly fills the String. The K
binding receives a zeroed loan. Fresh child processes reported 2,540 KiB
Rust and 2,416 KiB K peak resident memory through Linux VmHWM. Both
checksums were 350000. RSS includes runtime pages. Contention during the
rerun was high and timing ranges overlap substantially. These samples do
not measure session memory or support an adoption decision.

The initial coordinator checkpoint contained core types, game/data and
partial replay kernels. The later ID pass and search update is detailed
below. No snapshot here implements the whole open set of Game callbacks,
core Sim, generic argument codec, Recorder and Replay.

## Owner actionability

The K ABI receives typed provider rows flattened into one borrowed
buffer. K computes the groups, union, clipped fallback, first visible
selection and order of occluder indices. The caller marshals keys and
reconstitutes returned Rust objects. Scratch capacity is nine u32 words
per look, one per occluder and one truncation word. A short loan returns
zero before publication. The 42 vectors include the private multi-owner
fixture and target-specific variants. A mutation ignoring point presence
initially passed because the visible point equaled the center. A distinct
point and an infinite rectangle close that hole. K retains a quadratic
scan, with extra byte packing absent in Rust. This is a correctness
experiment. No actionability speed claim.

## Gesture schedules

K requests space for six u64 words per event plus two words of status.
It performs duration rounding, velocity projection, exact endpoint or
interpolated movement, dwell and 1/64-point conversion. The original
tests supply the game and adapter for 80 drive comparisons. Another
96 cases use the crate's private resolver verbatim. Leases and the
transaction around Sim are still Rust at this checkpoint. The first
integration attempt had a nonunique mutation selector after adding
the flags argument. Qualifying it to the point check fixed the harness.

## Text boundary

A 33-frame stack permits an empty container at depth 32 but no child.
The K parser follows the crate's permissive number scanner before
calling snapshot 002 integer and float conversion. The full tape loan
costs 16 bytes per source byte plus an eight-byte header and a text
buffer the size of the input. This is wasteful for long strings. The
adapter materializes OrderedMap and Vec results, including duplicate
replacement. Raw request vectors check parsing status. Additional
examples compare the complete preorder tape, decoded text and selected
error offsets. Rust still handles command-specific conversion and the
outer serialization. Mutant runs use just the affected replay and its
callee closure to keep compile time down.

## Leases, advancement and observations

The lease state is a compact K table in one replaceable byte loan.
K admits a player only after checking global retirement, retains holds
by name or view and computes sorted active rows for reset and observe.
The adapter copies the state when saving and restoring. A release-all
mutation survived until the trace combined an action and pointer,
released all actions then lifted the last pointer. The first combined
lease replay passed native tests but the Wasm Lean gate reported
573/1153 sites certified and failed at suite.function 85 and 100.
Splitting the transfer and observation loops fixed it.

K asks the host for one tick at a time, evaluates predicates in preorder,
selects the event slots for publish and drain, and emits fact differences.
K selects restore versus log extension versus copy-on-write branching
on each admission. The host retains the Rust Rc chain and borrowed
payloads. An early adapter assumed OrderedMap implemented Clone and
failed with E0599. The corrected copy preserves key order. Packing
facts on each call adds unmeasured overhead. Only the successful
integration runs appear in the evidence counts.

## Framing, errors and replay control

K keeps at most 65,537 bytes while scanning a stream. The host supplies
fill buffers, consumes the exact prefix and writes and flushes each
response. The first 65,537 bytes determine UTF-8 validity even when the
unretained suffix would finish a character. A larger Wasm test stack
accommodates the retained window. Mutations check blank lines, drainage
and CR handling. The stream oracle checks reply counts and classes.

K dispatches command names, computes batch mutation flags and builds
the outer envelopes. Each of the 18 error messages is compared with
Display and two Rust envelopes. The generated library uses private
template placeholders. No user text is interpreted as a template.

Core, replay and ID pass still supply external handles and operations.
K decides which pending input to record, which tick to request, whether
to include recorded digests after a failure, how to combine descriptions,
which reload path to take and when to step an isolated candidate.
The adapter still owns rendering some details, lookup of frame ordinals
and invoking generic game services. Small held-save and capsule vectors
check decisions. The integrated panic, identity, divergence, input-only
and pixel tests exercise paths missing from isolated vectors.

## Rendering

K formats scalar IDs, stops, inline observations, grouped owner rows,
audio, delta entries and screenshots from typed operands. The host
encodes operands in declaration order and makes the optional observation
call. Fixed precision formatting rounds the exact f32 significand times
1000 to nearest even. Decimal doubling handles large positive exponents
without narrowing to a machine integer. The oracle compares the output
bytes with the private unmodified Rust encoders, including the seeded
owner fixture. Command-specific response bodies in json.rs are separate.

## Selection and runtime attribution

The same K sort and deduplication serves observation, release all
and reset. Provider projection preserves snapshot order. Extracted
selection loops and compute_facts_delta from the original source for
66 more comparisons. Four focused three-arm tests passed. Rust retains
the typed callback values. Count each call site family once per test
thread in the generated binding. The first trace build failed E0425
because generated functions live in a submodule. Using crate::trace
fixed it. The incremental integrated build recorded K calls for all
19 playtest tests. Run check.sh to regenerate the complete evidence.

## Typed fields

The adapter previously rebuilt an OrderedMap and array tree after
parsing. Json now borrows a tape position and uses K for object lookup,
skipping subtrees, array enumeration, numeric conversion, masks, point
and entity pairs, filters, inline requests and predicate nodes. Integer
conversion rounds the exact magnitude once, including inputs near a
halfway point above 2^53. The caller follows child indices to bind the
public Rust StopOn tree. Some named defaults and error strings remain
in the host. A scratch local named out failed LSR0002 and was renamed.
Four focused three-arm tests and both integrated suites passed.

## Named checkpoints

pt_save publishes sorted keys, the clock and a copy of the lease
table in a replacement byte loan. Storage scales with directory size
and insertion is linear. Core checkpoint objects stay in an ordinal
array. pt_open supplies the exact retained subrange. The new comparison
traces use capacities 1, 2, 4 and 8. They replace entries, restore
older gestures, compare all names and reject missing keys. Passing a
view of the old table into pt_save before updating that table failed
LSR1003. A helper now ends the shared loan at the call boundary.

## Coordinator update a4758abd

Refreshed vendor/core, vendor/data, vendor/replay and vendor/id-pass
from the coordinator. Only non-test K sources are copied. The new
base 003 JSON writer emits short backspace and form-feed escapes.
Playtest requires lowercase four-digit Unicode escapes for both.
Its grammar accepts leading zeros and bare decimal points in numbers
and has its own error offsets. Keep the playtest grammar and quote
policy, with base 002 numeric and text routines. The compiler pin
remains dc92ac9b. The joined modules still share f32 and bool fields.

## Action scheduling

K specifies tick, player, action or pointer reference and lease change
for each message, argument, axis, press, release, tap and cancel batch.
The Rust adapter moves the caller's payload into the requested concrete
event. A timed plan returns the post-admission lease operation. The
original session records 40 schedule vectors on the wire. The initial
name harvester stopped at an inner wildcard (11 names instead of 13).
Filtering by match-arm indentation includes all 43 known labels and
five unknowns. The 11 additional masks compare against both the public
const methods and actual observed facts. Five focused tests and both
integrated suites passed.

## ID pass

The refreshed ID code now runs in the playtest library. Validation,
rasterization, depth, transparent coverage and pick run through the
unchanged id-pass files. The host supplies triangles and accesses a
producer record by ID. The 16 by 16 interop scene compares all pixels
plus right and bottom refusals. The K ABI bounds each RGBA surface at
u32::MAX bytes. Larger surfaces are refused before allocation. The
focused comparison and both integrated suites passed.

## Replay search

The merged gr_search and gr_answer now control bisection and folding.
The host performs requests through the pinned Replay implementation of
Probe. pt_frames consumes canonical event fields with gr_merge_frames.
A Rust E0308 in the initial adapter required borrowing GrSearch in the
generated ABI. The fixed adapter passed both test suites. The 12
search vectors replay real recorded chains at interval one. Thirteen
more compare first changed frame ordinals and event indices. Non-unit
intervals, internal load failures and malformed capsule bodies
remain weaker evidence. Rust still owns core saves, capsule materialization,
recorder queueing and playback, plus Debug formatting of event payloads.

The first 794-vector run passed all 52 native/sanitizer/Pilot tests
but stopped with "error: wasm32 Lean certify gate failed (1594/3014
sites Lean-certified)". The two diagnostics were pt_check_directory
and test_pt_directory_0. Separating the save and open loops made the
focused Wasm verification pass.

## Command protocol and traced cases

The request planner uses two word arrays in a single loan for scalar
or paired inputs and records a presence set and first failure. Fixed
templates also handle replay results, optional pixel data, batch parts
and all immediate command bodies. The adapter dispatches concrete
methods and runs batch children on the host. Syntax messages and
predicate errors now use K templates. The 25 diagnostic and 70
name, request, rejection and reply samples compare with Rust.
A separate scratch trace ran after uninstrumented integration. It
compared call arguments and results at 15 API boundaries in each
original case, including admission batches and JSONL commands. The
first run matched 1,048 calls across 19 tests. The byte comparison
uses full Rust Debug values and is sensitive to toolchain changes.

## Observation storage

pt_retain writes tick-stamped event and baseline payloads. Changes now
include an offset into the previous immutable baseline, so the adapter
does not rebuild a Rust map or perform key lookup on retained data.
K determines the channels, provider sync requests, event slots and
projections. The host retains typed callback results until returned
or copied and performs the calls. All 1,048 traced calls still match.
Parser grammar, readers, field selection, explicit errors and numeric
defaults now operate on K storage. The adapter binds requested views
and constructs the Rust public types.

## Host protocol checks

Additional comparisons cover the line cap, both configurable limits,
drive pin publication, paused export refusal and nested batch mutation
flags. Private checks exercise request order where a completed Rust
result alone cannot distinguish capture, send, rollback, extension
and prefix branching. Simplified the adapter splices with a byte
comparison of the assembled sources before formatting Rust helpers.

## Compiler update 2

The pre-interruption run and paired benchmark started after compiler 378c10b8
and Rust 1.100.1 were in place. The earlier dynamic eq_at example
now passes in all three arms. The byte loop remains in the oracle.
The coordinator's silent result scan flagged an unused copy of
game/data/about.lsrk. The refreshed vendor copy uses gd_match and
the library includes only game/data/text.lsrk from this dependency.
The callback and retained view probes still give LSR0005 and LSR1001.

The file ledger uses the assignment's line counts, which include
the empty row after the trailing newline in each Rust file. The
scaffolding counts in the README use wc -l. All 63 vendored K files
match their sources byte for byte. This preserves trailing blank
lines in core/delivery/reader.lsrk and core/pose/math.lsrk.

## Coordinator update 57ddbe47c

The process that began on a4758abd stopped after reporting 75
mutations. There was no final pass for that run. Resumed from
the branch, merged the local coordinator and re-read the build
instructions. Base 005 supersedes 002. Of the 164 unchanged K
dependencies in vendor, 107 are from core, 16 from game/data, 8
from ID pass, 16 from replay and 17 from base including libm. Only
the transitive dependencies of playtest and its named ABI roots
are joined. The join includes base fields before number and removes
the native import already satisfied by that inclusion. This keeps
the same definitions on both targets. The scanner preserves exported
names, declarations, private callees and their constants.

A first join reported LSR0105 for three old byte arguments to
base_nibble and LSR0102 for eight calls to idp_copy. Explicit u32
extension and including gpu_frame.lsrk resolve both. The updated
replay search now supplies gr_search_at to choose the save tick.
The previous reassessment of the remaining game boundaries still
holds. In particular core/checkpoints.rs is untouched, game/data
leaves static Rust derives and callback dispatch in the host, and
replay still needs the capsule graph, recording objects and concrete
world construction. The host also owns the event chains needed by
the private identity tests.

The gesture conversions now call base_round on raw f64 bits.
Twenty-three inputs compare the result with libm 0.2.16 linked
from Cargo's locked dependency and separately with platform round.
Inputs include signed zeros, half ties and neighbors, the coordinate
boundaries, subnormal, largest finite value and infinities. There
were zero platform differences on this Linux host. The game oracle
continues to call the untouched Rust implementation.

The new paired codec samples give medians of 171.96 ms Rust and
157.01 ms K. The median of K minus Rust within each pair is
−22.27 ms. Rust ranged from 100.52 to 332.31 ms, K from 95.26
to 253.75 ms. Both produced checksum 350000. Peak resident memory
in separate processes was 2372 KiB Rust and 2308 KiB K. Scheduler
contention was high, and this one workload provides no basis for
a speed or memory claim for the integrated session.

## Independent mutations

A fixed sample of four faults per implementation file supplements the
hand-selected cases. The first sample missed the first negative bottom
edge in a rectangle union, diagnostic codes 40, 45 and 55, directory
enumeration with insufficient space, a nonobject threshold, malformed
UTF-8 in the raw action ABI and preserving the first error in the
flick planner. The revised checks compare exact Rust refusal messages,
add the negative rectangle and malformed predicate, and exercise the
private state and short-loan contracts.

The new equal-frame example initially asserted that input_difference
on two identical frames should return None. Rust failed with
`assertion failed: input_difference(&same, &same).is_none()`.
The replay library removes equal frames before calling this function.
The case now calls the original changed_frames first. Additional
examples compare different ordinals with a common action prefix.

The rerun of [the independent sample](oracle/independent.tsv)
refused 68 of 68 without a timeout. The assertion in
`oracle/audit.lsrk` also passed a focused three-arm test and a
Wasm run. This samples only four changes per file. The supplemental
tool counts a rejected program even if a generated change is invalid
K. The separate hand-selected checks require an actual failing test
by name.

## Traces after the dependency refresh

The separate scratch integration of this build exercised 69 generated
K ABI functions in 19 playtest cases. The unmodified suites passed
19 playtest and 16 Drift cases. Four Drift cases reached the K ABI.
Tracing the playtest inputs and responses in two additional builds
gave 3,046,644 equal bytes across all 19 cases. The 1,048 paired
calls covered every instrumented boundary.

| Boundary | Calls |
|---|---:|
| admit_events | 762 |
| step | 152 |
| handle_json_line | 42 |
| observe | 14 |
| restore_checkpoint | 12 |
| base64_decode | 11 |
| run_until | 9 |
| export_capsule_bytes | 9 |
| base64_encode | 8 |
| compare_capsule_bytes | 8 |
| replay_capsule_bytes | 6 |
| save_bytes | 6 |
| export_drive_bytes | 4 |
| verify_held_save | 3 |
| pick_pixel | 2 |

These are outer argument and result traces. They cannot establish
that opaque game internals are equivalent to a future K replacement.
The host invokes every concrete simulation effect in both builds.

## Compiler change during validation

The compiler changed at 11:21 UTC during the 967-vector run. The final
pin comparison failed after that run had passed its tests. The evidence
from it is superseded. The harness now checks both the binary hash and
the commit again before reporting a pass. It runs the serial selected
mutations, serial per-file audit and two-job Cargo integration concurrently
after ordinary replay. The guard has its own three-arm and Wasm runs.
The new Wasm linker accepts the stack request as one argument.

Merged local coordinator 9a723f226 and refreshed unchanged game sources.
Compiler 2f0700f0 allows cross-file calls with integer records. The
private PtRect and PtPoint still require floating-point fields. The
callback and retained-view examples still report LSR0005 and LSR1001.

The group-specific core ledgers now include partial history, queue
and save implementations. Stopped the initial new-pin verification
run to use the available save header routine. The held-save path now
uses gc_saves_head and pt_identity_changed. A truncated, invalid or
unsupported header does not establish a mismatch. A refusal from
adopt_save still carries its own identity flag. Forty-two cases use
Sim::identity_of on the first bytes of a real save with different
truncations, versions and expected identities. The remaining typed
world operations listed in the README are still external.

## Timing before the request and completion pass

The paired base64 workload at 2f0700f0 again produced checksum 350000
in both arms. Median time was 125.64 ms for Rust and 135.51 ms for K.
Across the ten matched pairs the median K minus Rust difference was
−6.40 ms. The two statistics differ because marginal medians discard
the pairing. Rust ranged from 103.73 to 180.26 ms and K from 65.60
to 184.91 ms. Process high-water marks were 2448 KiB for Rust and
2440 KiB for K. The noisy results remain inconclusive. That earlier run is in commit 35799a063.

## Requests and completions

The controller for a timed gesture starts with authorization. A click
checks its tick budget before taking a snapshot. A longpress checks
the budget while planning, after resolving its target. The two paths
therefore return different first errors in some cases. K selects the
path, names the next read or admission and consumes its result. A
failed request terminates without a lease update. The host supplies
the typed game and look objects.

JSON batch execution now uses an eight-word frame per active batch.
The first pass checks every child is an object. Each subsequent turn
asks for one child or an inline observation, or closes the frame.
The failure ordinal belongs to the enclosing batch. A continued
failure reports only that child's changes. The adapter holds the
frame loans and typed service results. It no longer calls its own
dispatcher recursively. Operand order, diagnostics, mutation flags
and the encoded results come from K.

The host passes the JSONL reader's borrowed window to K and consumes
the requested prefix. K requests a dispatch or a UTF-8 refusal, then
a write and a flush. A failed operation terminates without further
I/O. The K probes model errors at each completion point. Generated
comparisons use an in-memory reader and a successful writer. They
do not establish parity for arbitrary faulty I/O implementations.

The compiler audit found literal eq_at needles, no unresolved calls,
no duplicate declarations in the selected closure, no Slice[i64] and
no untyped f32 arithmetic that depended on the old behavior. The test
that retains a full line uses a 65,537 byte local. The Wasm test build
uses a one MiB stack. No changes were needed for the fixed arena
capacity or the compiler's new record support.

## Generated comparisons and adapter checks

The xorshift generator in [generated.rs](oracle/generated.rs) uses
seed 3235790509. It composes nested requests, repeated keys, escaped
strings, invalid literals, controls, numbers, invalid UTF-8, raw byte
tags and chunked line endings. The maximum-length strings sit on both
sides of the public line cap. The first version filtered private inputs
at that cap. The current generator passes every size to the parser. It compares all scalar values, array order and
the final value of each object key. The object comparison walks both
key sets. NaN results compare by class. Non-NaN numeric results are
compared bit for bit.

Both builds start with the game's own TestGame and a NoopAdapter.
The sessions are recreated every 2,048 iterations. An eight-tick
budget exercises refusals while bounding the work per accepted step.
The original session tests separately cover real adapter callbacks.
The save-header check compares the identity-change decision used by
playtest. It counts rejected headers on the Rust side. Most generated
recordings are truncated or malformed. The save and replay comparisons
share Rust game, core and replay services, so they cannot establish
independent K implementations of these services.

For the skipped-call test, a switch in the scratch ABI binding returns
a distinctive error before the foreign call. The normal invocation
records reached names by test. For each distinct entry the check
requires a calling test to fail with that specific error. A separate
wire case runs against both implementations and covers remaining
entries. The adapter source inventory is checked against the union
of the failure probes. These failures establish reachability. The
paired results and K mutations check behavior.

Cargo's artifact messages determine all library and search paths.
A scratch build contains the only modified Rust crate. Compile-time
mask operations stay available in the Rust interface. Runtime channel
selection and callback invalidation use K. Rust supplies generic Data
for G::Args, RecordedInput, RecordedPin and RecordedDrive. The private
tests also observe Rc assignment and event allocation identity. K uses
indices for checkpoint slots, and Rust manages the retained Rust objects.
The four partial sources retain these ownership boundaries.

## Independent audit preparation

At coordinator aa1a78cb3 the game dependencies and the needed base
snapshot 006 files were copied unchanged. The shared hex readers now
accept a leading plus where the pinned Rust radix reader does. The
playtest wrapper still checks UTF-8 on each byte pair and reports the
first error. A guard for the earlier dynamic equality finding passes
two same-length markers to the vendored gd_fields function.

The wider mutation run found a real disagreement in the owner bounds.
K retained the previous value for equal coordinates. The stock Rust
min and max operations on the test host returned the later operand.
A pair of bounds with opposite signs of zero exposed the difference.
Both orders are now fixed vectors. The union chooses the later equal
operand, while a clipped input of negative zero keeps its sign.
The test failed before this change on native, sanitizer and Pilot.
Apple silicon remains untested.

The first default run refused 590 of 673 faults. The follow-up
included new faults because edits changed the candidate sets. It
also revealed that a prefix comparison test could pass after reading
the adjacent row tag. A zero byte after the prefix now distinguishes
the order. The detent case checks the offending intermediate position,
which can differ from the final position. The base64 tests cover the
third invalid character and the exact size of the UTF-8 error reply.

[Final samples](oracle/review.tsv) combine per-file runs, including
reruns of actionability, gestures, observe and stdio after those
additional cases. The final source and seed reproduce the file, line,
operator, replacement and source text of every sampled change. Of 673
changes, 669 were refused. Four equivalents survived. base_digits
cannot return zero, and each modified channel mask would set bit zero
when that bit is already set. The [explanations](mutation-survivors.tsv)
also retain a rounded single-tick equivalent from the first draw.
A refusal can be a compile error. Only the separate selected mutations
require a named replay failure.

The capacity probe compares the original and mixed sessions for a
flick with u64::MAX steps. Invalid starting coordinates fail before
reservation. Otherwise K returns a size refusal and the binding
restores the original capacity panic. The u32 loan bound remains a
limit for custom budgets large enough to require more than 715,827,882
events in one plan. Such an allocation could fit a Rust Vec on a large
machine. The K refusal for that case is an explicit limitation.

The base64 adapter now passes bounded windows to K. K compacts ASCII
whitespace into unpublished storage. The host gives the decoder the
short window first, so an incomplete quad anywhere wins over invalid
characters. Remaining windows contain whole quads. This works because
the Rust decoder permits padded intermediate groups. The mixed and
stock comparisons also exercise exact, short and long windows.

## Earlier measurements at 318d42e81

The ten alternating pairs in that revision used the
same 4,096-byte ramp and 5,000 encodes per sample. Median elapsed time
was 45.99 ms for Rust and 41.47 ms for K. The median paired difference
favored K by 5.18 ms. Individual differences ranged from 24.35 ms faster
to 6.21 ms slower for K. Both checksums were 350000. Peak process RSS
from wait4 in that revision was 24,988 KiB for both.
The child high-water mark can include the launcher before exec. These
identical readings cannot resolve a difference in codec allocations.
The earlier VmHWM experiment is recorded above. The workload covers
only base64 encoding on a shared machine. As a cross-check I ran each
arm directly three times with GNU time on Linux. Each invocation of
`command time -f %M "$work/stock" "$arm"` reported 1,536 KiB and
checksum 350000. Launch context clearly affects this measurement.

The generated run compared 10,009,938 inputs across ten entries. The
private parser received 1,000,938 in-range inputs, including 484,969
refusals. The other nine paths each received 1,001,000 inputs. For
handle_json_line and run_stdio_jsonl the refusal metric counts a
response containing an error, including a continued child error.
For replay and comparison, 978 inputs in each run passed the capsule
decoder and returned a report. This distribution gives substantially
stronger evidence for malformed recordings than for successful replay.
The separate golden vectors and Drift cases exercise valid recordings.

The first independent run stopped before seeding types.lsrk. The
unchanged test failed with LSR0002 because a local in the new optional
integer check was named out. Renaming it to answer allowed the unchanged
case and the seeded checks to run. The same test distinguishes a supplied
number, a negative refusal and the default for an absent field.

## Earlier evidence at 318d42e81

The [ledger](coverage.csv) accounts for all 14 Rust files and 5,869
newlines. Rung 3 includes six complete sources, four partial sources
and three replayed test files. The re-export module remains untouched.
No file's highest rung is 1, 2 or 4.

The clean archive used implementation commit 318d42e81. The K-only,
main and benchmark runs put their output in scratch. The K-only run
had both Rust source variables unset. The main check used the Exact3
reference through EXACT3_BASE and fresh Cargo and Laser caches. The
benchmark reused the lane's Cargo cache. File names, contents and
modes of all 30,249 archived files matched before and after each run.
The [standalone evidence](oracle/standalone.json) records the same
library hash as the integrated check.

The earlier check results recorded 1,236 Lean-approved sites
and 880 residual sites per target. The oracle regenerated 1,371 vectors
in 42 families byte for byte. All 116 tests and the two separate guards
passed on optimized native, ASan/UBSan, Pilot and Wasm. Platform and
shared libm rounding agreed on all 23 inputs. Each of the 184 selected
changes caused a named test failure. The separate seed-1 smoke sample
refused all 68 changes. The generated differential passed 30 additional
base64 window checks and both capacity panic comparisons.

The unchanged playtest suite passed 19 cases and reached 76 K entries.
The Drift suite passed 16 cases, four of which reached K. The original
playtest traces matched at 15 instrumented boundaries across 1,048 calls
and 3,046,644 bytes. Another 17 calls and 5,497 bytes matched in the
supplemental case. The latter reached pt_input_detail and pt_unhex,
which the original cases missed. All 78 skipped bindings caused the
expected test failure. Negative command statuses in the evidence record
these probes and the selected K mutants. All 136 local functions
are statically reachable from both the runtime binding inventory and
the replay suite. This does not imply full branch coverage.

The compiler and library hashes were checked against the run. All 215
vendored K files matched the corresponding game sources or base snapshot
006. The run was on Linux x86-64. The macOS path has not been exercised
in this lane.

## Earlier corrections after the first two independent audits

See [the response](AUDIT-RESPONSE.md) for reproductions and regression
tests. These results supersede the measurements and counts above.
The Rust pin is unchanged. The coordinator revision is 513a16a27 and
the compiler pin is 91ed8193ec878057442a32463ff2c33e4a7b57be.

The two target profiles make the signed-zero distinction explicit.
Each host must reproduce its entire stock vector stream. The replay
also includes the alternate profile, so both versions of bound
selection execute on every target. The AArch64 expectations came
from the reviewers' measured differences. The live comparison here
used Linux x86-64. The direct parser now follows the caller's storage
size independently of the public JSONL cap. The full stock and mixed
parse results are compared even for the 1 MiB example.

The ID pass now carries validity independently of the reciprocal of
projected w. The oracle compares every pixel of each control and the
overflow case. All 242 vendored K files and the libm license match the
published sources. The check compares a digest for each file even if
only this crate is present. The host still binds the live Sim, opaque
retained values, game-specific Data and callbacks. The four partial
sources and the unported re-export module are listed in [coverage.csv](coverage.csv).

### Codec measurements

The [ten alternating pairs](oracle/bench.csv) each time 5,000 base64
encodes of a 4,096-byte ramp. Median elapsed time was 54.22 ms for
Rust and 51.32 ms for K. The median paired difference favored K by
2.74 ms. Individual pairs ranged from K finishing 24.23 ms earlier
to 9.07 ms later. This run on a shared machine measures only the
codec. Both [memory probes](oracle/memory.csv) produced checksum
350,000 and peak RSS of 25,528 KiB. The wait4 high-water mark can
include the launcher before exec, so these numbers cannot distinguish
the codecs' allocation costs.

### Differential results

The clean run used compiler 91ed8193 and Rust 1.100.1. The Linux
oracle regenerated 1,438 rows exactly. Sixty alternate AArch64 owner
rows bring the replay total to 1,498 across 44 families. The 128 tests
passed on optimized native, ASan/UBSan, Pilot and Wasm. Lean reported
1,240 approved and 894 residual sites for each of native64 and wasm32.

Seed 3235790509 produced 1,001,000 comparisons per entry for ten
entries. The direct parser returned 500,873 errors. Dropping the
private size filter allowed it to see the same input count as the
public reader. Additional comparisons covered all 256 zero-sign
assignments, four long strings, two capacity panics and 30 base64
window checks. Of the capsule comparisons and replays, only 978 per
entry returned reports. The distribution still favors malformed
recordings, so the valid recording fixtures remain important.

All 19 playtest tests passed and made calls to 77 distinct K entries.
All 16 Drift tests passed. Four called K, reaching 37 entries. The
five remaining ownership barriers were checked again against the
current compiler. Even for a successful direct parse, the private
tape must fit in a u32-length slice, with one header word and two
words per input byte. This bound is far above the public line cap.

The [evidence](evidence.json) includes a successful negative control
for all 79 binding entries. The original cases matched across 1,048
calls and 3,046,644 bytes. Another 26 calls matched across 8,141
bytes. Replacing the quote implementation with stock Rust in a second
build produced identical bytes and a missing pt_quote call. Static
reachability covers all 137 local functions from both the adapter and
the replay suite. The two additional guards passed on all four arms.
All 190 selected mutations caused the required named test failure.
The smaller independent run refused all 68 changes. Those are a subset
of the 673 in [the per-file review](oracle/review.tsv).

The full check used git archive 15d9bf5a8 and fresh Cargo output and
Laser caches. The standalone and benchmark runs used 1199877ce, before
the additional Unicode replay test. The production library and tool
hashes agree between the full check and [standalone builds](oracle/standalone.json)
where recorded. The standalone run had both Rust source variables
unset. The benchmark reused Cargo output. All three checks left the
names, modes and contents of 49,122 archived files unchanged.

## Audit follow-up on compiler 3214567e

The latest Darwin audit of d2b7df027 confirmed the six complete
sources and the earlier repairs. Its million generated requests and
87 edge cases found no wrong result. The reviewer observed a native
ASan initialization hang and ran a reduced check. The new evidence
below comes from Linux x86-64. [The response](AUDIT-RESPONSE.md)
maps the findings to the new checks.

### Deciding whether Rust uses the K result

A call counter and an injected failure both miss a caller that
unwraps a K result but computes its own answer. The scratch binding
now changes a successful return or an output buffer. Each probe runs
one named Rust test in a fresh process. For quote it edits only the
first byte, preserving the returned length. A test failure or a
different public trace establishes that the result reached the caller.
The check also seeds an adapter that discards K's output. Its exact
match to the stock bytes after this intervention is the reason for
rejecting it.

The first version changed only the first call. Five mutations made
no visible difference. For instance, the first array query measures
the count with an empty buffer. Editing that buffer tests nothing.
The revised probes target populated indices, the event channel bit,
a successful hex decode, a mismatched save identity and an actual
provider request. An additional Rust case records reset, a second
snapshot without a sync, and sync after a step. On an adoption refusal
the host indicates whether it read a saved identity. K computes the
actual identity difference.

### Drive and replay event output

The public reference-counted log remains observable to Rust tests.
The previous export cloned every entry and invoked the derived Rust
codec on the assembled drive. The new path counts borrowed inputs,
asks K for the pin, and streams the header, recorded inputs and pin
without cloning the log. K uses the vendored Data writer to encode
numeric fields, lengths and canonical floats. Its two span offsets
tell the host where to insert borrowed variable-length fields. The
70-byte workspace fits the largest fixed row, a recorded pointer
with a ray. This avoids limiting the complete drive to a single u32
slice. The replay frame comparison uses the plain event variant.

The 30 wire vectors come from stock encoding. The guard cases also
check a short loan and the last u32 length. Two initial mutations
let a rejected length overwrite a prefix before the Data writer
refused it. The tests now check the prefix on refusal. All 40 sampled
changes to drive.lsrk were refused on repeat.

Update 6 private function parameters select a concrete local K
operation. A positive test of this form passed. The exported probes
for a game and an observer both report LSR0105. The host still needs
to bind caller-defined game types, runtime callback objects and the
original Rc handles. Update 7 nested numeric arrays do not carry
these types. Public Data implementations on the recorded Rust types
remain available to external callers. The session, input, stdio and
types rows retain partial status. The namespace has no executable
body and remains untouched.

### Paired codec measurement

In [ten pairs](oracle/bench.csv) of 5,000 base64 encodes of 4,096
bytes, the medians were 106.48 ms for Rust and 116.14 ms for K.
The median of the within-pair differences favored K by 13.46 ms,
with individual differences ranging from K finishing 45.16 ms
earlier to 19.23 ms later. This run overlapped other builds and
cannot establish a stable speed ranking. Both [memory probes](oracle/memory.csv)
produced checksum 350,000 and peak RSS of 25,372 KiB. The process
high-water mark can include the launcher.

### Current evidence

The [normal check](evidence.json) passed on the updated compiler in
git archive e9541bd2d9. The 1,499 live Rust rows, 72 alternate owner
rows, 132 replay tests, two guards, 196 named mutation failures and
72 independent smoke probes are described in [the current results](AUDIT-RESPONSE.md#clean-archive-results-on-3214567e).
The additional output probes caused 60 failing tests and 20 trace
differences across 80 entries. The discarded quote control retained
all 9,663 supplemental trace bytes after the quote byte changed.

For the default per-file sweep I retained prior results at 91ed8193
for the 14 unchanged modules. The new drive encoder, owner grouping,
parser and diagnostic families each refused 40 changes on 3214567e.
The [pin table](oracle/review-pins.tsv) records source digests and
counts per module. The 72 smoke results are included in the 713 total.
The four equivalent survivors have the same explanations as before.

## Ownership pass on compiler 3214567e

The starting point was de962c25a1 with origin/port/exact3 already
merged at e8e8008207. I ran the entire check before changing the port.
All fields of the evidence apart from the commands matched the prior
run, including 132 tests, 196 named mutations, 72 independent probes
and 80 bindings. The verified compiler and Rust versions were unchanged.

### Boundaries moved

| Original file | Work moved to K | Remaining Rust dependency |
|---|---|---|
| session/input.rs | PtContact, pointer packing and sorted projections, admission commit, ID length and coordinate diagnostics | Game-specific argument encoding through Data and the call into Sim |
| stdio.rs | pt_report produces the playtest messages for recording, capsule comparison, reload, geometry and base64. It writes hash values and both identities directly and selects which descriptions fit | Live Sim, Recorder, Replay, Capsule, first_difference, producer metadata, external Debug and Display values and actual I/O |
| types.rs | pt_name produces spans into the three K literals. PtValidation carries the requested budget or the reason. PtChannels selects the reads and outputs | Open provider and Data traits, public const mask operations |
| session.rs | K retains event names and ticks in a contiguous queue. It tracks losses, compacts the live suffix, and drains typed PtEvent spans. The initial fact map serves both views until the first tick | The checkpoint's opaque game, adapter and Rc input log. The Rust fixtures inspect the allocation and replace the handle |
| lib.rs | No executable body | Rust namespace including the generic OrderedMap re-export |

Input, stdio, types and session remain partial. The namespace remains
untouched. Each of the four new public K record types used at a boundary
has a single declaration and a generated binding. PtContact takes and
returns raw float bits. PtEvent supplies a start and end in the current
loan. The host converts the resulting spans to strings before releasing
storage. The queue retains at most 512 events. Its byte window plus the
next append must fit the u32 ABI. A caller-defined game could violate
that bound with extremely large event names.

The typed input generator compares arm-specific signed zero behavior,
finite values from seeded bit patterns, subnormals, infinities and
NaNs. It checks bytes of the admitted inputs, point and bounds bits,
error variants and text, and flick step and coordinate results. The
scene generator substitutes those edge classes into each of the 16
matrix elements and 20 vertex fields and checks four pixel queries
per substitution. The test game supplies identical geometry to the two
sessions. The replay helpers preserve the R4 rule for arithmetic NaNs.

The initial contact sample left five survivors. New guards cover raw
player and phase limits, and a short destination distinguishes an
ignored name from a borrowed action. Four request changes survived
because irrelevant press options, missing pointer y and the two
longpress forms needed stronger checks. Three decision mutations
changed unused template numbers. The constant messages now copy their
literal bytes directly. Each of contacts, reports, request, decisions
and queue refused all 40 final sampled changes. I preserved all other
per-file samples and their compiler pins. Of 873 sampled changes, 869
were refused. The four previous equivalents remain explained in
[mutation-survivors.tsv](mutation-survivors.tsv).

The first successful-output check for enqueue tried to increase the
full first record from 20 bytes to 21. Rust ignores a truncate request
above the current length. A shorter returned prefix tests actual use
of that length. The adapter now checks the output upper bound as well.

### New paired measurement

The medians across the [ten pairs](oracle/bench.csv) were 136.76 ms
for Rust and 137.42 ms for K. The median within-pair K minus Rust
difference was 0.10 ms, with a range from −53.68 to 16.58 ms. These
are measurements of base64 alone on a shared machine during other
builds. Both fresh processes produced checksum 350,000 and peak RSS
26,552 KiB in [the memory run](oracle/memory.csv). The measurements
cannot isolate event storage or the cost of the new bindings.

### Archive results at d52b0f10f4

The [normal check](evidence.json), [standalone builds](oracle/standalone.json)
and paired benchmark each preserved the names, bytes and modes of
all 60,635 archived files. The check used fresh output directories.
The benchmark reused Cargo output. Neither Rust tree variable was set
for the standalone native and Wasm builds. The 243 vendor files still
match their published sources.

- Each target had 1,389 approved sites and 946 residuals. The same
  compiler approved 1,285 sites before the changes. The implementation
  also grew. All 23 rounding inputs matched.
- All 141 tests and two guard tests passed on native optimized,
  ASan/UBSan, Pilot and Wasm. The suite uses 1,499 Rust rows and
  72 alternative owner rows across 45 families.
- All 204 named changes failed specific tests. The 88 independent
  smoke probes were refused. There were no invalidated runs.
- The ten generated entry comparisons matched 10,010,000 times,
  including 500,873 parser errors. Additional checks covered 7,508
  floating-point cases, 1,296 pixel queries, 256 signed-zero bounds,
  four long strings, two capacity panics and 30 codec boundaries.
- All 19 original playtest tests and 16 dependent Drift tests passed.
  All playtest tests and four Drift tests called K. The original cases
  matched for 1,048 traced calls and 3,046,644 bytes. Another 42 calls
  and 23,490 bytes matched in two supplemental cases.
- The adapter now has 99 binding sites for 81 distinct entries. Each
  forced skip failed. Changed successful results failed 60 tests and
  changed 21 traces, including a test failure on a shortened event
  record. Both quote bypass controls were detected. All 149 local
  functions are statically reachable from both the runtime inventory
  and the replay tests.

## Follow-up to the independent audit at aa4e82d684

The previous output test had a false positive. A changed count could
trip an assertion in the adapter that decoded a buffer, even when the
caller used none of its contents. The auditor preserved that assertion,
called K and then answered with Rust. Identical counts and traces gave
no evidence of who computed the public result.

The new test looks at the caller's answer after a specified change
to a successful K result. Each operation has two expected answers
in [effects.json](oracle/effects.json). A valid call, trace, change
marker and normal exit are all necessary. For example, the owner
test changes the left rectangle coordinate and the x coordinate of
the action point. Two clients inspect different parts of that payload.
A click returns the changed action point. The observation includes
both changes and must preserve the second row. The queue probe changes
the initial letter of ping to K without changing its length.

During development, changing the held-save status to zero allowed
processing to continue and the first quote input never quoted a
string. Both were useless controls. The new cases exercise a terminal
status and a quoted budget error. The owner fallback seeded at the
adapter itself now fails the ordinary comparison even though the call
and unpack succeed. The per-binding discard tests also exercise the
comparison with a stock answer at the public boundary. The latter
share a driver and do not replace the two real owner bodies or quote
controls. Coverage at this granularity cannot guarantee that every
caller uses every output word.

The import change exposed a separate problem. Joining by concatenation
can attach a sibling's import to the preceding definition. Resolving
imported records against the original sibling first keeps the two
production and guard selections stable. I refreshed all changed game
copies including the six unjoined ones. The comparison with sibling
ports still rejects drift that changes selected definitions. A fresh
check of the 243 vendored files against these sources found no mismatch.

### Retention and event matching

The old queue bound counted rows but did not bound their byte size.
K now keeps a 12-byte header and up to 65,536 inline bytes per row.
A byte that cannot start a UTF-8 string marks an external name. The
host stores the original immutable String in the slot selected by K.
Compaction bounds the discarded prefix and K identifies slots to
release. Eviction reuses the oldest slot. The transient predicate
table needs only distinct matching keys. Their eight-byte overhead
fits within the predicate rows' sixteen-byte headers. A repeated event
can disappear from this table without disappearing from observation.

Real stock and mixed sessions exercised names of 65,535 through
65,537 bytes. A separate K test passes a length of 2^32 with a short
prefix to check the length decision, handle, wrap and drain. No multi-GiB
allocation was attempted. This design does not generalize to a single
encoded predicate table larger than a K slice. The existing very large
gesture-plan and direct-parser workspace limits remain in the README.

### Sampling and provenance

The initial queue sweep accepted a stricter minimum size because the
test supplied 40 bytes for 33 bytes of predicates. The adapter lends
exactly 33 bytes for that example. The exact-size case refused the
fault in the second sample. The fixed parser case now refuses the
auditor's raw U+001F change. All 80 final sampled changes and 19
named changes for these two modules were refused by fixed tests.
No million-input run or Rust rebuild was needed for any of these
faults. The named tool records the first failing test on its fast path.

I reconstructed historical input hashes from the commits that record
the other samples, checked their source hashes and rows against the
current inventory and kept their original pins. The combined sample
is historical. The normal check compares [the receipt](oracle/sweeps.json)
with its current inputs, including the manifest whose per-file digests
the vendor check verifies. In a separate scratch copy I changed the
compiler pin, a K module, a replay test, vectors, a probe, both result
tables and one file each from base and replay. Each change failed
verification individually.

### Verification at 81187e0304

I used compiler 3214567e49a7c269f30b969994aa3e2fde1541a2 with Rust
1.100.1 on Linux x86-64. [The command log](evidence.json) and
[the standalone builds](oracle/standalone.json) identify the binary,
vendor manifest and joined library by SHA-256. No live AArch64 run
was available here.

The clean check used fresh Cargo and Laser output directories.
The standalone native and Wasm builds had both Rust tree variables
unset. The benchmark reused Cargo output. I compared the paths,
modes and file hashes of all 68,749 archived files after each run.

- Lean approved 1,405 sites with 958 residuals on each target.
  The native and Wasm libraries used the same 4,060-line K join.
- The Rust oracle regenerated 1,499 rows. The committed profile set
  also includes 72 alternate owner rows, giving 1,571 rows in 45
  families. All 23 platform rounding inputs matched libm.
- All 143 replay cases and two guards passed on native optimized,
  ASan/UBSan, Pilot and Wasm. There were no invalidated runs.
- Ten readers agreed with Rust on 1,001,000 generated calls each,
  including 500,873 parser refusals. Additional checks covered 7,508
  floating-point inputs, 1,296 pixel results, 256 signed-zero bounds,
  four long strings, two capacity panics and 30 codec boundaries.
- All 19 original playtest and 16 Drift tests passed. Every playtest
  test and four Drift tests called K. Stock and mixed traces matched
  on 1,048 calls and 3,046,644 bytes for the original cases. Two
  additional cases matched on 44 calls and 351,860 bytes.
- All 81 binding skips failed. The 82 public reply changes produced
  the exact predictions, and the 82 stock-answer controls were
  refused. Both original owner bodies and both quote controls were
  caught. There are 99 binding sites. All 152 local functions are statically
  reachable from the runtime binding inventory and replay tests.
- The command log records 4 commands at rung 1, 19 at rung 2 and
  358 at rung 3. The 81 forced skips are expected failures. Every
  public reply probe exited normally. I independently checked both
  hashes of every pair against the expected answers.

### Codec baseline

[Ten alternating pairs](oracle/bench.csv) of 5,000 encodes of 4,096
bytes gave medians of 72.91 ms Rust and 64.16 ms K. Within pairs,
the median K minus Rust difference was −7.40 ms, ranging from −43.28
to +18.06 ms. [Both processes](oracle/memory.csv) reported 24,440
KiB peak RSS with checksum 350,000. The variability on this shared
machine and the limited operation measured preclude a claim about
whole-session performance.
