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

## Timing after the final core refresh

The paired base64 workload at 2f0700f0 again produced checksum 350000
in both arms. Median time was 125.64 ms for Rust and 135.51 ms for K.
Across the ten matched pairs the median K minus Rust difference was
−6.40 ms. The two statistics differ because marginal medians discard
the pairing. Rust ranged from 103.73 to 180.26 ms and K from 65.60
to 184.91 ms. Process high-water marks were 2448 KiB for Rust and
2440 KiB for K. The noisy results remain inconclusive. The samples
are in [bench.csv](oracle/bench.csv) and [memory.csv](oracle/memory.csv).

## Current evidence

The [file ledger](coverage.csv) covers all 14 inputs. Four sources
are complete, six are partial and all three test files are replayed
at rung 3. Rust's re-export module has no port credit. There are no
rows whose highest rung is 1, 2 or 4. The assembled library verifies
without Rust on native64 and wasm32. Each has 1,168 Lean-approved
sites and 827 residual sites. The latter retain runtime checks.

The [check results](evidence.json) cover 1,009 differential vectors
in 40 families. The 69 replay and private tests passed on optimized
native, ASan/UBSan, Pilot and Wasm, as did the separate flick error
guard. The latest independent sample again refused 68 of 68. New
conditions in interop.lsrk changed the four sampled locations there.

All 19 playtest tests called K across 70 distinct ABI entries.
The additional entry was the held-save identity check. The same
four of 16 passing Drift tests exercised playtest. The 19 trace
files matched the preceding build and the Rust reference byte for
byte. The allocations, ownership limits and further work in the
[interface](README.md) still apply. The experiment leaves shipping
Rust in place.

Each of the 170 hand-selected changes triggered a named test
failure. The evidence records 4 verification and build commands,
180 differential and mutation commands and 8 integration commands.
The compiler hash and commit matched at entry and exit. All 187
vendored K files matched the corresponding base 005 or game sources
from coordinator 9a723f226. The only whitespace warning compared
with that branch is the existing final blank line in its
core/tree/index_types.lsrk, preserved in the vendor copy.
