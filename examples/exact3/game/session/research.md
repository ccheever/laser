# Game session port study

**Type:** Research  
**Status:** Draft  
**Systems:** Exact3, Interop, Verification  
**Author:** Codex  
**Date:** 2026-12-15

Part of [LLP 0042](../../../../llp/0042-parallel-exact3-port.research.md).
See [LLP 0041, parallel handoff](../../../../llp/0041-before-parallel-ports.research.md#parallel-handoff)
and [the game study](../../../../llp/0040.001-game-workspace.research.md#scope-and-method).
The brief excludes other agents, reviewers and remote work. Astra 6.3, Fable
and Neon seats remain open. All assessments here are the author's.

The first handoff records the earlier experiment. See [Update 2](#update-2-audit)
for the subsequent work and the final section for the current decision.

## Timing rule

Clock workload, 500,000 readings of a 60 Hz cap-four clock per sample with
regular intervals, jitter, stalls and backwards timestamps. Accumulate ticks
and exact phase bits. Compare shipping optimized Rust, an equivalent bounded
division implementation in optimized Rust and K through its public ABI.
Two warmups, 15 measured rotations including a repeated Rust control. Report
paired median changes and the range from third to thirteenth ordered changes.
Measure owner sizes and heap demand. Use these samples only as baselines.
An integrated performance comparison and repeatable wins over both Rust arms
are required before adoption. A tie leaves the question open.

## Clock

[observed] Clock credits use scaled nanoseconds as in Exact3. Subtracting
whole ticks by division keeps the cap and the remainder even for long stalls.
The maximum result fits far below u64::MAX, reserved for the injected overflow.
The adapter maps the debug seed and turns that result into the expected panic.
The clock's private record owns all mutable credit and sampling flags.
The host supplies timestamps and converts durations. No new language syntax
proposed. Private record parameters still require a source join, since
[record imports](../../../../llp/0040.001.000-native-record-imports.rfc.md)
only cover public integer fields and scalar or slice calls.

[observed] The [raw pairs](oracle/bench.csv) from `./check.sh bench` put the
K clock at +63.6% versus stock (+28.1% to +120.6%) and +82.1% versus division
(+66.6% to +426.3%). The Rust repeat differed by −1.7% (−18.9% to +0.1%).
The two Rust clocks occupy 40 bytes each. The generated clock is 32 bytes,
excluding the adapter's Rust seed. The timed paths allocate no heap storage.
This shared-machine run has large outliers. No adoption claim.

[inferred] Returning the phase and tick count in one call could eliminate an
ABI crossing. Recheck the saturation path in any such comparison. The division
comparator exercises ordinary readings only. It does not model the debug faults.

[observed] The first integration replaced clock.rs, retaining its two internal
tests. Both suites passed, 261 session cases and 37 hosted cases. 4,431
observations from nine public clock tests and a boundary driver matched on
native, forced sanitizer, Pilot and Wasm. Eleven targeted edits were rejected.
The remaining session bodies still ran in Rust during that run.

## Contact sampling and target size

[observed] The Rust samples in tests/admit.rs give a contact script.
The harness extracts that constructor and script and runs the original private
held.rs with original contact extraction. Additional i32 extremes exercise
the carry bit in the sum of squares. K decides the replacement range and
the paired take, including tie and no-anchor cases. Rust still lends the
opaque event vector owned by Sim, packs observations and applies the
returned splice. The adapter uses 256 stack bytes for up to 16 events and
a temporary projection above that. This is an outstanding memory cost.
The Rust allocation check covers only the warm pointer case.

[observed] lib.lsrk includes a local equivalent of core View::size_pixels
because the frozen core snapshot lacks it. It performs two binary32
operations and a saturating cast. The 168 size vectors include half pixels,
nonfinite inputs, invalid scale and either side of the target limit.
The private contact replay adds 60 calls. Seven more mutations were rejected.

[inferred] Compare the warm hold and take cycle on one contact and the
public pixels call on jittered widths, 100,000 calls each, using the
same rotation and paired range as the clock. Keep projection and splice
inside the measurement. A slice of typed core events would remove the
projection if the element layout could carry an owned tagged payload.

[observed] [Contact and size pairs](oracle/moves.csv) put projected contact
cycles at +77.5% (+76.9 to +95.1%) against shipping Rust. Rust control
−0.1% (−0.8 to +0.3%). Each arm retained capacity for two 72-byte events.
The K size call took 93.3% less time (93.3 to 94.1% less), Rust control
−0.2% (−6.0 to +0.3%). This compares a packed direct result with a stock
method constructing a View and full errors. The latter is a shipping
comparison only, with different error costs. Neither result warrants adoption.
All 298 adapter cases passed including the warmed allocation guard.

## Settings

[observed] 100 additional inputs cover overwrite and insertion, KeyD and
ArrowRight bindings from the Rust tests, malformed and truncated bytes,
duplicate buses, invalid UTF-8 and out-of-range levels. 13 mutations were
rejected. K validates the envelope before asking the input provider to parse
its binding span. It uses the unmodified core snapshot's gd_utf8 predicate.
Volume output is unpublished scratch until success. K requires 16 bytes per
volume slot plus 18 fixed and 10 per encoded volume plus binding bytes.
The Rust adapter also materializes Volume objects and parses the binding
text. The game/input snapshot has partial binding and parser rows pending
audit repairs. Device installation and restoration still need the live hub.
[inferred] A two-stage reader avoids error reordering. It costs an extra
crossing. Keep this comparison open for integrated measurement.

## Delivery and publication readers

[observed] The private Rust queue methods provide seven scenarios with
multiple entries per delivery, retention boundaries, foreign readers and
acknowledgement. Nine counter snapshots exercise reset, independent
decreases and crossing 2^32. The counter harness substitutes observations
for Looks and Names and includes the reference Work implementation.
The driver supplies Rc identity equality. K decides ownership refusal,
loss, prefix retention and where to start reading. Actual Rc identities,
entries, confirmed cues and checkpoint storage still belong to Rust.
The new K work record is seven u64 fields, matching the 56-byte debug
counter payload. Reader selection allocates no additional buffers.
The queue comparison excludes core emission and integrated timings remain open.

## Stepping and live time

[observed] The harness extracts both Rust step loops unchanged into a driver
whose effects count calls and can refuse. The K request loop distinguishes
staging, tape, arrival, zero turns, untimed and timed work, per-step history,
withdrawal and nudge. 152 additional input rows and a split-sampling test
bring the differential run to 513 passes. The host performs each requested
effect, supplies its result and keeps ownership of the game and wall clock.
The timed effects are available on the native Session specialization only.
One scalar request per effect requires no queue allocation. Measure the cost
of repeated crossings in the integrated driver before considering adoption.

## Devices and wheel travel

[observed] Held validation records the offending element and refusal, including
priority of a missing join over invalid axis data. The adapter projects
16 bytes per held item and leaves Hub and binding digest work with Rust.
Original Rust check, same, pad, units, host_pad, checked and Sum bodies run
against the provider types or a host that records pad sends and refusal ids.
Vertical axis tests include raw NaN payloads. For wheel displacement K keeps
a binary64 expansion in a borrowed vector with the high term last. It uses
the local software remainder from the shared workaround, a split product,
and a second unpublished expansion for digital steps. A sum needs its live
terms plus up to two spare doubles. A step reserves the live length plus
three doubles even for no movement. Source bucketing and callback lifetimes
remain in Rust. This adapter may allocate more than scalar-high Rust.

[observed] Initial replay failed test_gs_units_376 on all arms (548/549).
A negative sample just smaller in magnitude than half a grid unit rounds
to an apparent tie after subtracting floor. Compare with the truncation
residue on the away-from-zero path. Replaying then gave 587/587. A mutant
survived (31/31 passed) without an exact full line. Added both signs of
that case. No expected outputs were edited by hand.
Final device replay passed 589 checks and refused both exact-line mutants.

## View, renderer and world decisions

[observed] The development overlay passed all 298 cases after adding
clipped depth rasterization, sparse removal plans, encoding and upload
gates, generation checks, trailer lengths, native refusal composition,
history and value checks, tape and action policy and the development
seed selector. These are selected operations. Renderer, Sim, lifetime
objects, callback dispatch, panic isolation and owned handles still run
in Rust. The publication and input comparison borrows two byte slices.
The paint plane remains eight bytes per pixel. The dirty repair plan is
16 bytes and works in constant time even when the last entry fills
the hole and the last view moves at the same time.

[observed] The decisions harness extracts private Rust functions, expressions
and the painting loop. Stand-ins expose renderer writing, mock history,
a single retained lifetime, pending work and selected faults. For the
splitter the content provider accepts any already split table. For
reconciliation a skipped event returns zero. The view fixture runs the
actual dirty index update and derives the changed positions. Real integration
still uses the unmodified reference types. The first harness build failed
with E0433 (cannot find core in the crate root). Reexporting the pinned
core dependency at the original path fixed it.

## Examples

[observed] The example adapter called K to update a level, accumulate eligible
time, process AppKit key codes and advance the actor. The stock elapsed script
with its original save, replay, asserts and core returned splits of 781 and
10 ms in the overlay. The private harness extracts the tick body and actor
update. The host still owns AppKit lifetimes, World, playback and typed
messages. Projecting each message costs 16 bytes plus 8 bytes reserved for
a possible split. A first K build rejected elif with 'use an explicit return,
binding or assignment'. The message tags are disjoint, so independent ifs
also preserve the order.

## Second provider handoff and timing plan

[observed] At ff3c572c6 the game/input lane had published the repaired parser,
binding table and Hub. The full overlay now builds its K separately and uses
the unchanged provider test bridge. The reference executable for harvesting
still runs shipping Rust. The first provider build failed with
'could not find native static library input'. Added a native library search
path alongside the Rust dependency lookup. The input adapter's package
surface stays in the temporary overlay. The session unsafe code ban remains.
The shared base libm remainder replaces the local draft and passes the same
travel vectors. The vendor directory now includes base snapshot 004.

[observed] A clean preflight passed 261 session tests, 37 hosted tests, 990
three-arm checks and nine private guards. Two faults appeared under the
same label in the witness map, though both ran. Use separate names and
assert uniqueness. Move Clock::live rejection into K and compare both
zero parameters against caught original panics. A standalone rustc probe
of the AppKit example first failed with 'environment variable CARGO_PKG_NAME
not defined at compile time'. Supply the package name to components! just
as Cargo does. The probe compares the safe in-process scene functions.

[observed] The [repeat clock](oracle/clock-repeat.csv) was +42.4% against
shipping and +88.2% against division. The [repeat contacts and pixels](oracle/moves-repeat.csv)
were +88.7% and −91.2% respectively. The packed pixel result still has
different costs. In [wheel and settings](oracle/stages.csv) 30,000 wheel
add, product, step and grid iterations cost +49.9% (+42.5 to +55.2%).
The Rust repeat was +0.4% (−2.3 to +1.3%). At the step boundary the
original owner plus retained allocation measured 64 bytes. The projection
plus capacity and temporary remainder needed 184 bytes. This includes
reserved elements and excludes allocator headers. The arithmetic and
remainders agree. The adapter's vector resize and independent remainder
allocation are included in elapsed time.

[observed] 12,000 volume-only decodes and re-encodes of 24 sorted entries
took −20.8% (−46.2 to −2.8%) with Rust control −0.9% (−44.2 to +1.1%).
The 258-byte output plus volume payload is 642 bytes for Rust, and 658
bytes using the K row capacity. Those are payload figures. This omits
public Volume reconstruction and bindings, so delivery costs remain open.

[inferred] Measure Clock::due again with the exact forwarding adapter
included. Keep 500,000 readings per arm and 15 rotations with two warmups.
Include both optimized Rust comparators, a Rust repeat and direct K, and
check all five checksums. Repeat contact, pixel, wheel and settings pairs
on the final sources. These are baselines while other builds share the
machine. No change in adoption policy.

## First handoff measurements

[observed] On the first handoff source, Apple silicon, release K with Lean and
optimized rustc 1.100.1, every pair matched checksums. Values below are the
median and third through thirteenth order statistics of 15 paired time changes.
Positive means slower. The last column repeats the shipping Rust program.
Measurements include competing builds. Each CSV carries the raw pairs.

| Workload and arm | Comparator | Change | Rust repeat |
|---|---|---|---|
| [clock](oracle/clock-final.csv), K | shipping | +36.7% (+20.2 to +109.3%) | -0.0% (-0.5 to +55.8%) |
| [clock](oracle/clock-final.csv), K | Rust division | +84.5% (+63.0 to +96.1%) | same shipping control |
| [clock](oracle/clock-final.csv), adapter | shipping | +41.5% (+24.5 to +75.1%) | -0.0% (-0.5 to +55.8%) |
| [clock](oracle/clock-final.csv), adapter | Rust division | +90.4% (+62.0 to +104.9%) | same shipping control |
| [moves](oracle/moves-final.csv), K | shipping | +90.4% (+10.3 to +93.4%) | +0.1% (-3.0 to +15.2%) |
| [pixels](oracle/moves-final.csv), K | shipping | -91.4% (-95.0 to -91.1%) | -0.0% (-26.0 to +24.4%) |
| [travel](oracle/stages-final.csv), K | shipping | +46.5% (+42.8 to +54.0%) | +0.0% (-3.1 to +1.1%) |
| [volumes](oracle/stages-final.csv), K | shipping | -0.1% (-23.8 to +25.5%) | +12.9% (+0.3 to +52.7%) |

[observed] The forwarding Clock with its public seed is 40 bytes, the same
size as shipping. Adding the Rust bridge leaves the K regression visible.
The new volume run spans zero and the Rust control moved. Keep these paths
experimental. A broad end-to-end throughput comparison is blocked by the
missing world and renderer. No estimate here establishes parity.

[inferred] A separate integrated performance pass should first test one
clock call returning ticks and phase, a loan of real typed event rows
instead of a key projection, and reusable wheel scratch with explicit
release. Compare the same worlds, error construction, cursor state and
allocation traffic on both sides. These are library and layout experiments.
No language change is proposed. Keep current loan and bounds checks.
Private join order and suspending requests remain preferable to exposing
mutable simulation internals. A portable owned list is still a requirement
for replacing the persistent host vectors. A native-only arena cannot
substitute for the target-independent session.

## First handoff ownership

[observed] The [core ledger](../core/coverage.csv) still lists Sim, View,
Looks, Content, publish, save and around as untouched at ff3c572c6.
The [render ledger](../render-core/coverage.csv) lists Renderer, sync,
arrival, frame, report and keys as untouched. The [typed refusal provider](../data/coverage.csv)
is partial. The shared data UTF-8 predicate is used directly. Local projections
cover View::size_pixels, capability bits, encoding flags, format tags and
the host-side contact projection. The original host retains external
documents, typed errors, lifetime identity, dynamic callbacks and the world.
The vendored asset and device snapshots alone cannot supply the renderer
that owns a target. No replacement claim for those calls.

[observed] A callback parameter typed as fn(u64) to u64 produced LSR0005.
A record containing Arena[u64] produced unknown type name LaserArena under
wasm32. A checked scaling product produced an unresolved __multi3 symbol
under wasm32. Two differently ordered named record fields produced LSR0109
in the first private level guard. Reordering the fields fixed the guard.
The lane blocker file records exact reproducers and diagnostics.

[observed] The Rust tests run without edits. Aggregated observed passing
cases include the 23 unit cases and 238 integration cases of the session.
Only tests/clock.rs has a complete case replay in K. The remaining 26 test
files, including helpers, depend on bodies still in the mixed Rust overlay.
The [ledger](coverage.csv) identifies the missing behavior per file. The
three-arm harness covers extracted inputs, no-space and misuse probes and
seeded faults. It cannot establish full-crate equivalence. Stand-ins are
confined to probes and the projections named above.

## First handoff

[observed] Final check on Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f
and the environment's dc92ac9bdf9c69cb80b57c2959c232341494323a compiler
pin passed. The joined build has 102 functions with 208 Lean approvals
and 114 residual sites. The separate input build has 957 approvals and
1,052 residuals. These counts describe check sites. The imported provider,
lowering, generated ABI and host still require trust.

[observed] 4,431 clock observations and 978 other observations yielded
995 three-arm checks. A separate 11 guard checks passed, including malformed
UTF-8, short buffers and dormant clock construction. All 119 main mutations
and 18 guard mutations have recorded failing witnesses. Node replayed
the clock rows on wasm32. The mixed overlay passed 261 session and 37
hosted tests with zero ignored. The elapsed example returned 781 and 10 ms.
The headless scene progressed from position 22 with zero coins to position
23 with one coin. Repeated join and leave, axis orientation, refused shader
recording and an invalid size were checked. Raw window ownership was excluded.

[observed] The ledger audit covers 51 rows. At rung 3 are 3 complete source
files, 20 partial files and one replayed test file. At rung zero are the
remaining 27. No row is at 1, 2 or 4. See [evidence](evidence.json) for the
commands, source hash, counts and witnesses. Full crate replacement is blocked.
Keep shipping Rust.

## Update 2 audit

The lane script exports the obsolete dc92ac9b label. The machine pin file
identifies 378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe. A deliberately unbound call
received LSR0102. The harness reads the active pin files and hashes the
executable it invokes. Rust reports 1.100.1. Checking the fixed joins
found no duplicate declarations, unresolved names, signed i64 slices,
dynamic eq_at needles or arena budgets. The sole production eq_at has a
length check and literal magic. The largest production local in the session
join is 20 bytes, in the input join 588. Pixel and raster arithmetic already
binds binary32 constants to typed locals. The silent findings report does
not list game/session. The previous 995 checks passed on this compiler.

The independent mutation command is kmutate with its default 40-fault
sample, seed 1, one worker and a timeout of 90 seconds. It copies the crate.
The command in that copy is `python3 -B oracle/recheck.py MODULE` where
MODULE is the implementation stem. It joins each dependency subset and
checks committed observations with laser test. Machine-specific invocation
prefixes the command with sourcing the lane environment. See oracle/kmutate
for individual results. A separate tag check compares every seed constant
with its ordinal in the original Rust declaration. Seed refused all 40.

Clock mutation sampling initially left seven edits. Two exposed missing
boundaries. A cap one above the largest scalable cap wraps without a guard.
The high-half product can also equal u32::MAX while the full product fits.
A four-tick cap and the original overflow seed exercise that case without
a long Rust subtraction loop. Six new Rust observations reduce the list
to five equivalent boundary comparisons in mutation-survivors.tsv.

A repeat of the same nonzero work counters exercises the zero-delta read. The second 40-change sample rejected every change.

## Held moves after Update 2

K writes the live and released orders from one borrowed input. The new
token follows the old tokens. The bridge lends short arrays for 16 events
and grows a scratch loan for longer lists. The payloads remain core handles.
The Oracle checks the entire order after taking from a nonzero offset.
Opposite directions of an extreme-distance comparison distinguish a carry
from an ordinary large square. Two equivalent sign changes remain in
the sample, explained in mutation-survivors.tsv.

## Restoring settings

The session wrapper lends the live tables. K selects whether installation
or rebinding is needed and commits levels only after success. The original
Rust methods run against a fallible host in all 16 combinations of presence,
installed rules, volume-only mode and refusal. Private tests cover malformed
loans and exact fits. The snapshot path uses two intermediate word buffers
in the Rust bridge. Input supplies its binding text service. The unmodified
settings tests compare saved worlds as well as levels. Their world hashes
still use core.

## Shader keys

K dispatches four requests and carries the recording bit through absence,
success and refusal. The renderer is external. The Rust fixture invokes
all four methods on a recording renderer and without a renderer, checks
the payload passed through and captures messages including the panic.
The first mutation sample found that a tiny destination made a spurious
message invisible. Retest absent and invalid tags with ample room.

## Rebuilding a device

The page method and its native companion share one K transition record.
A stale generation emits no renderer request. A native refusal skips all
normal publication. The early-commit fault is observable even on failure.
The original Rust transaction drives a renderer and view fixture in 60
cases with zero, one or three views. The K replay checks request tags,
generation arguments, target indices, clearing, invalidation, the optional
forget request and arrival gate. The wider Session still owns its call
boundary, renderer and seats.

## Control data

The session now uses the shared K data digest for binding rows. The host
lends strings and input objects. K owns control identity, connection
indices, press state, contact replay phase, hub query selection, resume
validation, normalized negative zero and shape packing. Rust checks
ordinary payload equality for the foreign pointer and input types.
The collision test uses a pad number that is also a view number. Their
namespaces are separate. The Rust test adapter preserves its public
enums and converts them at the call boundary.

## Wheel travel

A native reading is normalized in K before the first write. Two-word
factor keys select expansion slots. The owner lends storage per slot and
per axis. K folds scaled, native and distance-change terms in order,
selects admission, step, lock and capture effects and consumes the
source tables on flush. The bridge grows expansion loans for a worst
case of five new words per input term. Its capacity cost warrants a
separate integrated measurement. Rust samples include extreme distances
and signed zero. A fault that classified every remainder as a step
produced a timeout in the first sample. Each input reduced by fmod
contributes less than one step, so the replacement loop budgets one
subtraction per input plus a final read. The private test also sums five
near-whole remainders.

## Delivery readers

The reader token pairs an owner with an index. K decides subscription,
delivery number, history transitions, replacement and retained entry
order, eligibility for early cues, checkpoint requests and acknowledgements.
A provider lends the lifetime, simulation, checkpoint and opaque Outbound
payloads. The host executes the supplied Keep predicate and the reader
callback. K rejects an out-of-range subscription. The seeded unowned path
retains the Rust bounds panic. An injected nonshrinking search in the first
sample ran indefinitely. The new search halves a u32 interval at most 32
times, including the full range with no spare sentinel.

## Publications

The vendored core looks name table owns sorted UTF-8 keys, positions
and exact comparison and move counts. K chooses overwrite, insertion,
swap removal and reindexing. It advances a reset scan only after a
retained name and publishes the serial after callbacks. Rust lends the
Looks iterators and Publish handles. A Rust fixture exercises the original
accept and retained methods across 40 combinations. The unchanged reader
work and seeded regression tests pass in the mixed workspace.

## Origin

K walks a bounded little-endian argument or save table with one leased
row. The original Reader supplies 90 cases including short keys, short
lengths, empty payloads, the maximum key and trailing arguments. K drives
the content, decode, construction, inspection, save and load requests.
The registry and typed game function addresses live in the host adapter.
The provider implements actual Content.add, Sim calls and typed argument
decoding. Whole-world inspection and decoding remain upstream costs.

## Tape

K chooses contact release order, retry position, admission destination,
deferred and grouped tick effects and install, reattach, suspend and
detach transitions. Tape callbacks and borrowed game, renderer and
device handles stay with their providers. A fallible fixture records the
original Rust tape and untape methods with a prior recorder, factory
failure, failed reattachment, supplied inputs, blindness and poisoning.
The failed reattachment must win over the earlier construction error.

## Live operations

Clock and advance drive both split and combined turns. K gives the
resume callback priority, checks draw and report phases, preserves the
arrival gate and issues a wall-clock sample request only for the debug
fault. The renderer owns the opaque frame and view loans. The original
frame and report checks run over 160 cases, including NaN, signed zero
and an adjacent value above 1. Both advance and live have independent
copied-tree mutation runs. K uses a typed single-precision denominator
for the clock conversion. A mismatched argument label failed LSR0109
and was corrected before any run was accepted.

## Report ordering and bytes

[observed] The report adapter lends eight u32 words per input, an order
and merge buffer, six u64 words per tree slot, a two-word result per tint
and a packed u64 depth plane. That is 128 bytes per seen object plus eight
per pixel, before the host objects, Vec headers and encoding buffers.
The seen objects move by stable token. K orders by overlay then signed
layer, adds binary32 perimeters and counts painted pixels, including the
initial transparent colour when present. It owns both colour indexes,
including the deliberately quadratic sorted-vector seed. The shared
game/data modules supply the stable merge and normal ordered index.
The adapter still materializes the renderer records and their output
buffers. Returning a nonzero byte count is the publication point.

[observed] Four compact Rust fixtures compare the full order, table,
native JSON bytes and binary bytes on optimized native, sanitizers and
Pilot. They include duplicate tints, tied layers, signs, a transparent
background, the exponent boundaries, subnormals and non-finite values.
K uses base snapshot 004 for shortest decimal digits, then implements
rectangle Debug notation and Display notation for the other fields.
The formatter uses 350 bytes of local digit storage and the shared
arithmetic has fixed 120-word and 144-word scratch arrays. The earlier
20-byte maximum applied before this join. The wasm32 library builds.
Only the clock runs under Node. Binary report replay runs on the three
K test arms using Rust's wasm encoder body selected on the native host.

[observed] The first endian negative control produced “mutation survived
or failed to compile” and “4/4 passed”. Every tick was within three of
u64::MAX, so shifting by 31 also supplied an all-ones high word. A mixed
0x12345678abcdef01 now separates the encodings. A first attempt to compile
the oracle used an unsuffixed tint and rustc rejected 0xffaabbff as i32.
The corrected fixture uses u32.

[observed] The two original tests construct real 1 by 1 renderer reports
and submit 1,024 and 8,192 descending tints. The seed stops at 1,024.
The reference readings are in [report-law.json](oracle/report-law.json).
An exploratory giant-array Pilot replay was stopped after six minutes
without output. The Pilot copies slice arguments at each call. In line
with workaround 13 the original full sizes run through the native ABI.
Both projects use the same per-test bounds of four N log2 N comparisons
and two N log2 N moves. They must reject the seeded index for moves.
Internal operation counts depend on the index and are recorded separately.

## Final provider handoff

[observed] The local merge at 57ddbe47c supplied 317 files for the pinned
snapshots. The queue group added input recording checks. The views group
added gc_views_pixels, now the normal conversion in gs_side. The fault
still truncates in session. Upstream input changed quantization, axis,
event and Hub modules plus the Hub adapter. The integration reruns on a
new workspace with that provider. No changed provider declarations or
alternate implementations of its types are in the join.

[observed] Shared records that contain loans, flags, nested records or
sum tags still need the private join. The native import form works for
the two plain base records, but the same join must build for wasm32.
The loader only resolves the exact fields import after checking its
position and leaves the vendored files intact. The normal K build
needs no Rust source. No new language syntax is proposed here.

[observed] Remaining local representations are the event and payload
tokens, projected request state and minimal oracle fixtures. These give
the pure decisions their inputs. They cannot replace the private
simulation transaction, a checked resolver for GcLoadFailure.detail,
or renderer-owned target lifetimes. Core's gc_looks_changes is present.
A live Sim still has to supply its Looks. The queue, views and saves
groups have no gc_sim_input, gc_view_new or gc_sim_adopt_save at this
handoff. The renderer assignments for assets, sync and frame remain
open. The exact missing call and the unchanged-line estimate for each
partial file are recorded in the lane's BLOCKERS.md. The mixed tests
use the Rust providers at these boundaries.

## Current measurements

[observed] The final session join and the input snapshot use the pinned
378c10b8 compiler and Rust 1.100.1. After two warmups per workload,
15 rotating paired measurements agreed on their checksums. Positive
percentages mean more time. The middle value is the median paired time
change, with the third and thirteenth sorted pairs in parentheses.
These ranges describe the shared machine during the run. The Rust
repeat is a second execution of the shipping comparator. The arithmetic
division reference is specific to the clock.

| Workload and arm | Comparator | Change | Rust repeat |
|---|---|---|---|
| [clock](oracle/clock-update2.csv), K | shipping | +28.9% (+12.9 to +86.5%) | -0.8% (-24.6 to +0.9%) |
| [clock](oracle/clock-update2.csv), K | Rust division | +77.2% (+62.4 to +91.6%) | same shipping control |
| [clock](oracle/clock-update2.csv), adapter | shipping | +35.5% (+21.5 to +78.4%) | -0.8% (-24.6 to +0.9%) |
| [clock](oracle/clock-update2.csv), adapter | Rust division | +88.4% (+70.3 to +227.7%) | same shipping control |
| [moves](oracle/moves-update2.csv), K | shipping | +368.9% (+336.8 to +465.1%) | +1.5% (-12.2 to +21.3%) |
| [pixels](oracle/moves-update2.csv), K | shipping | -93.4% (-95.1 to -91.2%) | -0.1% (-11.5 to +9.9%) |
| [travel](oracle/stages-update2.csv), K | shipping | +55.1% (+46.5 to +280.5%) | +1.5% (-21.6 to +117.1%) |
| [volumes](oracle/stages-update2.csv), K | shipping | -29.7% (-44.7 to +20.7%) | -6.5% (-35.4 to +12.7%) |

[observed] Shipping clock, division clock and the public bridge each
take 40 bytes. The K clock takes 32. Each InputEvent is 72 bytes.
Short contact publication lends 1,548 bytes of key, order and optional
event arrays, excluding padding between locals, live events and call
frames. More than 16 existing moves can allocate extra storage. The
original warm-path allocator tests still pass. The wheel stage costs
184 versus 64 bytes, including capacity and temporary storage. The
volume stage costs 658 versus 642 bytes of output and payload.
Checksums cover the operations described in the timing plan. In
particular, target-size validation remains an unequal-work comparison
and a volume-only loop cannot price a complete settings restore.

[observed] Report work under the original descending-colour tests follows.
A seed that moves more than 20,480 slots must be rejected at 1,024.

| Implementation | Tints | Comparisons | Moves | Total |
|---|---:|---:|---:|---:|
| Rust | 1,024 | 18,445 | 8,158 | 26,603 |
| Rust | 8,192 | 196,624 | 65,496 | 262,120 |
| K | 1,024 | 18,445 | 3,050 | 21,495 |
| K | 8,192 | 196,624 | 24,548 | 221,172 |

The seed moved 529,908 slots in Rust and
523,776 in K. Both crossed the refusal threshold.
All public result comparisons use the original tests. The smaller
fixtures compare every returned byte.

## Update 7 and the view index owner

[observed] The lane merged port/exact3 at 03cc74283, which holds compiler
3214567e (update 7). Before any edit the unchanged crate passed its whole
check under that pin: the join verified and built native and wasm32 with
779 of 1,452 Lean sites approved (754 under 378c10b8, none lost), 2,014
three-arm cases, the generated differential, all 158 named faults and
the 261 session and 37 hosted tests. Only the final inventory then
failed, because this work removed an export during the run.

[observed] Update 6 owners let K hold state across host calls. The
views.rs `ViewIndex`, a HashMap from view id to slot with a sparse dirty
list, its per-slot places, a settled epoch and three development
counters, now lives in the K owner GsViewSlots ([slots.lsrk](slots.lsrk)).
K stores the id of every slot, so a removal needs no view list from the
host: the last id takes the freed slot, or, under the seeded fault,
every later id moves down. The table is open addressed with linear
probing, backward-shift deletion, at most a quarter full, and hashes
with the murmur3 32-bit finalizer. The Rust `ViewIndex` is now a
`RefCell` around the generated owner handle
([adapter](oracle/adapter/views.rs)). gs_remove_dirty, which only planned
a removal that Rust then applied, is retired with its 28 vectors and
four named faults; the owner replaces it.

[observed] [oracle/slots.rs](oracle/slots.rs) pastes the pinned views.rs
text from `ViewKey` to the `Session` impl unchanged beside the owner and
drives both with 600 random sequences of attach, detach, dirty, settle,
invalidate and refused calls, in the plain, shifting and scanning modes.
After each of 236,089 steps the slot of every id, the absence of every
detached id, the dirty list at two epochs, the rewrite and visit counts
and the shift flag agree. The unchanged session unit, mount,
publications and tracks suites, including the lookup bound and the
removal work bounds, pass through the owner. A first adapter that
did not answer `settled_at` failed two unit tests, so the suites see this
path. The owner build approves 65 of 99 Lean sites. kmutate seeded 40 of
379 faults: 36 refused and four equivalent, each explained in
[mutation-survivors.tsv](mutation-survivors.tsv). The first sweep
found two missing refusals (a slot past the end), now tested.

[observed] Key comparisons for a lookup: the session bound is four. With
8 and 64 views the worst is three; 1,024 views reach five and 4,096 six,
means 1.38, 1.11, 1.19 and 1.16. A first multiplicative hash at half
load reached five at eight views.

[observed] Timing ([slots-bench.csv](oracle/slots-bench.csv),
[harness](oracle/slots_bench.rs)): build an index of n views, 64 frames
of looking up every id, marking a quarter dirty, reading the dirty list
and settling, then n/2 removals with re-attachment. Both arms compute the
same checksum. Optimized Rust (the pinned release path) against K through
its generated binding, 2 warmups and 15 rotations with a repeated Rust
control, on a loaded shared machine:

| Views | Rust median | K median | K change (3rd to 13th) | Rust repeat |
|---:|---:|---:|---|---|
| 2 | 1,000 ns | 945 ns | -8.1% (-11.0 to +4.7%) | -0.7% (-16.7 to +2.9%) |
| 8 | 8,897 ns | 5,121 ns | -29.3% (-68.9 to +3.9%) | -12.4% (-59.6 to +174.4%) |
| 64 | 45,500 ns | 37,112 ns | -30.7% (-72.1 to +157.2%) | -27.3% (-57.9 to +197.1%) |

[inferred] Every interval crosses zero and the control moves as much as
the change, so this is a baseline, not a win. Each K call crosses the
owner adapter; reading the dirty list costs one call per entry.

[inferred] Memory: K holds 4 bytes per id, 4 per place, 4 per dirty entry
and a table of at least four entries per view, so 8 views use about 192
bytes and 64 views about 1.5 KiB before arena rounding. Release Rust holds
16-byte buckets plus control bytes in the HashMap and 16 bytes per slot in
`dirty_at`, about 416 bytes and 3.2 KiB. These are estimates from the
layouts; no allocator was instrumented.

[observed] Still Rust in views.rs: View values and seats, target handles,
attach and resize order around core's View and the renderer. Those are
core and render core state, still Rust owned at this boundary (see the
lane BLOCKERS.md). The owner is native only; the wasm32 session build is
unchanged and has no view index export.

[observed] The merge also changed providers. Vendored core, data and
input files were refreshed to upstream unchanged (24 files). Upstream
input now vendors base number.lsrk at snapshot 002 (listed in
`$KPORT/STALE-BASE.tsv`); rule R13 requires the newest snapshot, so the
vendored input keeps base fields.lsrk and number.lsrk at snapshot 007
and the module list that names them. The join strips the fields import
only where a number module has it. game/data's GDReader gained
`absolute`; no session K constructs it.

## STEER: the content trailer, R9 entries and sweep hashes

[observed] lib.rs `with_content` wrote the save, a row count and each
content row (digest, length, bytes) and closed with the table's length.
K now owns that writer: `gs_with_content_size` gives the exact size or
0 above u32, and `gs_with_content` refuses unequal row lists, a wrong
destination size and ends that fall or miss the payload length before it
writes a byte. Rust keeps `Content::each`, a callback over core's content
table, because no K owner holds it; the adapter collects its rows and
makes one K call. lib.rs held-back lines fell from 837 to 828 of 905.

[observed] Evidence: six named vectors on all three arms, a generated
differential against the unmodified lib.rs body (1,000,000 cases,
2,547,375 rows, 102,009 refusals, compared byte for byte), four named
faults (content-trailer, content-count, content-size, content-row) and
a guard test with both sides of every guard. The first K draft measured
the trailer from the destination length; all six vectors failed on every
arm until it used the write position. The first sweep left eight guard
survivors because valid vectors never reach a refusal; after the guard
test, 39 of 40 sampled faults are refused and the one survivor (line 15)
was already explained.

[observed] Float parameters in the vectors now include -0.0, both
infinities, NaN and a subnormal of each sign (pixel points and scales,
safe insets, live phases).

[observed] R9: oracle/entries.py replays the adapter recipe on a scratch
copy and lists the K calls each edit adds. Of 85 entries, 56 call K and
29 are support edits. 55 calling entries add a call that the unmodified
suites observe and only that entry adds, so skipping it changes an
observed result. The audit requires the observed call list to equal
oracle/abi-observed.txt. The remaining entry, live.rs `gs_wall_phase`,
is a recorded gap (oracle/r9-gaps.tsv): no suite selects that seed.

[observed] Sweep hashes: oracle/kmutate/hashes.json records, for each of
the 25 tables, the sha256 of what the sweep command tests (the K file,
the K it joins, its vectors and guards) with the pin. The audit
recomputes it and refuses a table whose inputs changed. lib, views, live
and slots were swept on 3214567e. The 21 others were swept on earlier
pins with their K file unchanged since; their hash was first recorded on
3214567e, so vectors added after those sweeps are not reflected in their
counts, which can only understate refusals.

[inferred] Cost: the adapter copies every content row once into the flat
payload before K copies it again into the blob, so peak memory adds one
payload size plus 12 bytes per row over Rust's single writer pass. This
path was not timed; the machine was at full load and with_content is a
save-time call outside the primary step workloads.

## Decision

[observed] Under compiler 3214567e and Rust 1.100.1 the whole check
passes ([receipt](evidence.json)). The join verifies and builds native
and wasm32: 266 functions, 788 Lean sites approved, 683 residual. The
view index owner approves 65 and leaves 34. Its replay agrees on 236,089
steps. The input provider approves 983 and leaves 1,065. 2,327 cases pass
on all three arms. 4,443 clock rows replay on Wasm. The generated
differential covers a million or more cases in each of four codecs
and the content writer. All
167 named faults and 22 guard faults fail their witness, and the 41
private guards pass on all three arms. The unchanged suites pass in the
overlay as in stock: 261 session and 37 hosted tests, none ignored. The
report law, the elapsed example and the AppKit trace match Rust. Sampled
kmutate faults across 25 files: 908 refused and 27 equivalent, each
explained. lib, views, live and slots were swept on 3214567e; the
other 21 tables keep the results recorded under their pins, each pinned
by a recorded hash.

[observed] Fifteen source files are complete. Seven source files and
two examples are partial. Two test files have full case coverage,
including the full-size native report law. The 25 other tests and
helpers remain uncredited for independent replay. views.rs stays
partial, but its index storage, lookup, dirty tracking and counters are
now K owned.

[inferred] Keep shipping Rust. The event adapter drains and republishes
all selected payloads. Its time and the clock and wheel regressions from
the Update 2 measurements rule out adoption; those workloads were not
remeasured under 3214567e. The view index baseline is inconclusive.
First measure shared event storage, reusable wheel scratch and combined
clock calls in the integrated system, preserving the order, refusal and
allocation tests. Recheck the same worlds against equivalent optimized
Rust and shipping Rust on a quiet machine. The remaining partial files
wait on K owners of the live Sim, View, saves and renderer in core and
render core. The incomplete providers prevent a whole-session parity
result. A read-only owner loan and unit functions (BLOCKERS.md) would
simplify the owner adapter; neither is needed for correctness.
