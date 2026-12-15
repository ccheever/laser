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
for the rerun after widening the library. Median elapsed time per 5,000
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

The final run and paired benchmark started after compiler 378c10b8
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
