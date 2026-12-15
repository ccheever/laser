# Native reader experiment

The initial scan used base 004 text for UTF-8 scalar decoding and Unicode
whitespace. A local comparison folds ASCII without allocating a lowercase
copy. The Rust split can stop at the first match. K must also reject invalid
trailing bytes. No settings state survives a call. K rejects malformed UTF-8
including a damaged suffix after a match. The Rust input type excludes it.

The isolated first replay used the unchanged leaf definitions from
native_tables.rs. The full command links the crate and compares its output
to those same bytes. The baseline uses the leaf build with rustc -O
and the Lean release ABI. [Nine pairs](baseline.initial.json) gave median K/Rust
1.079 and 1536 KiB peak RSS for all three arms. The process measurement
includes the runner and startup. The shared machine and noisy Rust control
preclude a parity claim. Retain the reference.

## Selection and presentation

The integrated base 006 ASCII pair replaces the initial case fold.
The initial mutation at the uppercase Z boundary survived because none of
the original needles has a z. The second sample refused 40/40. K owns
the comparison through the shared base implementation. Frozen public records
do not carry slices. A single graph provides their definitions for the
native and Wasm builds. The command owner reserves two rows and a key
handle before publishing a split. Each occurrence of a key competes by node number, including
the empty key. A scratch rotation and timing row keeps partial updates in
Rust declaration order. Both guarded and direct strings reach the same
motion parser. Motion, num, schema and the base 006 libm functions
supply the selected helpers. The scene generator emits Rust
vocabulary functions. The local K spelling tables and snap axes implement
the subset absent as callable K. Scroll resolution uses the integer
calculation from core's StyleValue and the port basis from CoreSession.

## Repeat on the updated compiler

The [latest run](baseline.json) uses the base ASCII helper and compiler
91ed8193. Each arm ran 300,000 calls after warmup and reported 150,000
hits. Across nine pairs the median within-pair K/Rust ratio was 1.544.
Median wall times were 57.12 ms for K, 35.79 ms for Rust and 35.02 ms
for the second Rust invocation. All three peaks were 1,536 KiB. Noise,
UTF-8 validation and the generated ABI all contribute. The check uses
the system time command via PATH, normalizing the units for macOS and
Linux. Linux was exercised here. There is no integrated performance claim.

## Differential boundaries

The harness links the pinned workspace for 113 scan and truth-table
rows, 332 policy rows and 61 fixture rows. A single policy row can
cover 321 ids, each with five answers. Other rows include 256 owner
tags, 128 policy flag combinations, 128 combinations of ancestry and
events, and timing or angle payloads compared bit by bit. The fixtures
exercise the crate's input hints, dialog, selection and sheet inputs,
including invalid heights, changed plan strings and conditional detents.
The 48 spelling variations in the scan use seed 0x5eeda123. These samples
do not exhaust every plan in the Rust tests.

The remaining 34 rows use the original private autocomplete and target
bodies isolated from their cfg block, with the original generated
field_content. This does not link an exact_native application.
The release ABI comparison uses 65,536 snap and owner code pairs,
4,096 seeded four-edge cases checked against core StyleValue::length,
and 720 checks against generated scene functions. Seed 0xadee309a
selects lengths, points, percentages and calculations with overflow.
The ABI test checks numeric rows and error categories.

The shared base math matched libm 0.2.16 on 100,016 inputs per function
for exp, expm1, sin and cos. On this Linux host the platform versions
differed from the pinned library on 3,820, 18, 2,318 and 2,272 inputs
respectively. The largest distance for each function was one ULP.

## Generated comparisons and call controls

At seed 0x607a8d44 each of a million rounds exercises the five text
predicates, indexed target updates and lookup, command vocabulary,
autocomplete and field updates, capitalization, keyboard and return-key
values, closedby, grabber, part, viewport and title, sheet height,
rotation, transition timing, dataset recognition and both refreshing
queries. The raw refresh expressions cover every two-byte pair. The
dataset comparison uses decoded instructions for a key/value program.
Its generator varies strings and order. The transition generator
includes eight and nine entries. Inputs include control characters,
mixed case, multibyte text, 4 KiB suffixes and malformed tokens.
Another pass places each Unicode scalar before a potential shortcut.
Rust cannot accept invalid UTF-8 as &str. For 734 malformed byte
sequences the harness checks K's transport refusal directly.

The comparator checks the public UTF-8 message on field, dialog, part
and viewport errors, including case folding and webauthn removal. A
short destination yields a length and leaves the buffer untouched.
Timing comparisons classify NaNs together. All other results, including
signed zero, compare bit for bit. This generator samples behavior.
It does not try every plan shape, corrupt dependency object or failure
of the host allocator. Projected plan and carried-property buffers
still use u32 spans. The mounted reader requests all field strings up
front. It could observe allocation failure earlier than a lazy reader.
Concurrent scene lifetime remains a session concern.

The earlier pool scan visited every name. The replacement uses K
branch rows and compares only one stored name per lookup. A branch
selects a byte and a bit. Offsets strictly increase or the bit mask
strictly decreases at a given offset. There are nine possible masks
per byte because end of key is a distinct symbol. An insertion creates
at most two rows and retains at most one new key. The host grows each
vector geometrically and lends one row or a bounded byte window. The
new test covers 51,764 lookups in addition to the million-round loop.
Per-size insertion times for both implementations are in evidence.json.
Memory above 4 GiB was simulated with offsets only.

The probe compiles the original crate modules and then the replacements
in three configurations. Drivers are appended alongside the modules.
There are 31 default, 4 no-std and 44 native scene observations, each
with a negative control at the adapter call boundary. The default and
mounted probes each check all 256 const descriptors. The remaining 77
observations across the three configurations count calls in the generated
bindings at runtime. The controls must change only the selected answer.
The mounted driver uses empty typed properties, real scene storage and
the real effect and snap constructors. Nonempty carried words also run
through the staged ABI. These checks do not run a UIKit application.

## Mutation findings

[The kmutate sample](oracle/kmutate.tsv) records 40 faults for words,
10 each for tables and admit, and 12 each for the other five files.
119 of 120 were refused. The last change has an equivalence argument
in mutation-survivors.tsv. The targeted gate additionally requires a
failed test summary for every seed. A compiler error alone cannot
satisfy it. See AUDIT-RESPONSE.md for the two sets of independent
faults. This sampling does not establish exhaustive coverage.

## Compiler audit

On 91ed8193 the release join rejects duplicate declarations before
compilation. The compiler checks every call target. The seven core-plan
hits in the silent-results review were false alarms. Dynamic eq_at
needles have length checks, exercised by unequal words of the same
size, missing and repeated keys, and truncated inputs. No exported
arena or Slice[i64] is used. Imported motion scratch includes a
1,280-element f64 array, 10 KiB. The wasm stack is explicitly 1 MiB.
The native, sanitizer, Pilot and wasm replays use the same test source.
The standalone join shares the frozen schema and the same declaration
order with the owner build. Cross-module integer records now work,
but moving the standalone joined tests to separate modules would not
eliminate the lead's owner join or the vendor projection.

## Authoring

Shared record fields are fixed integers. The join uses a single schema
and word offsets for variable data, so it needs no duplicate type
declarations. The standalone reader, policy, imported parser and wasm
graphs use the same source. The projection elides vendor ABI exports
and extracts transitive declarations in published order. Changing a
provider in the lead join requires rechecking symbol ownership. A
grouped edit parameter and an ABI directory collision both cost
iterations. Reproducers and the plan for shared providers are in
BLOCKERS.md and NOTES.md.

## Verification and integration

The release library on 91ed8193 certified 956 of 1,669 sites. The suite
certified 2,162 of 2,960. Runtime checks remain at 713 and 798 sites
respectively. All 95 tests holding 540 vector rows and private checks
passed the optimized, forced-check sanitizer and Pilot comparison, then
the wasm32 exports passed under Node. A clean archive with Rust files
excluded gave the same release source hash as the full run
(ba405f77d057fd8537f9f2d15a4120126d7639e5c5f98508fec7d7501f2f6329).

The unmodified reference census includes the apps frame and
web-fixture/routes/appearance. Both are absent from tests/census.tsv.
Another difference is the three scroll margin and padding refusals
for apple-appearance. The first line is already different, with 83
apps against 81 in the ledger. We leave the expected file unchanged.
The stock harness writes the candidate to scratch and compares the
entire result with the adapted candidate.

The eleven-group graph at 513a16a27 passed laser check after this
group's changes. No parent edits were required. See NOTES.md.

## Snapshot provenance

All files in vendor/base, including the complete libm group and license,
match snapshot 006. The gate checks them against the available snapshots
and fails on stale files. Motion math and spring match the shared
motion/foundation/math.lsrk and motion/springs/spring.lsrk at 513a16a27.
The other motion, num and schema files come from the earlier 62b976780
snapshots of motion, motion/vendor/num and kernel/schema. The schema
common file matches engine/style/vendor/schema/common.lsrk at that
revision. No private color math files remain.

Both final suites had identical per-test outcomes and produced the
same 603-line candidate ledger (SHA-256 in evidence.json). Each had
457 core-plan passes, one core-plan failure in the census and 25
core-cost passes with six ignored. Both Cargo commands exited 101.
The default check exited 1. This blocks rung 3 even with exact
agreement between the two runs. Keep the upstream gate in place.
