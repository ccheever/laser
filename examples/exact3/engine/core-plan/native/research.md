# Native reader experiment

The initial scan uses base 004 text for UTF-8 scalar decoding and Unicode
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

The integrated base 005 ASCII pair replaces the initial case fold.
The initial mutation at the uppercase Z boundary survived because none of
the original needles has a z. The second sample refused 40/40. K owns
the comparison through the shared base implementation. Frozen public records
do not carry slices. A single graph provides their definitions for the
native and Wasm builds. The command owner reserves both pools before
publishing count. Each occurrence of a key competes by node number, including
the empty key. A scratch rotation and timing row keeps partial updates in
Rust declaration order. Both guarded and direct strings reach the same
motion parser. Motion, its num and color dependencies, schema, base 004
and base 005 supply the selected helpers. The scene generator emits Rust
vocabulary functions. The local K spelling tables and snap axes implement
the subset absent as callable K. Scroll resolution uses the integer
calculation from core's StyleValue and the port basis from CoreSession.

## Repeat on the updated compiler

The [second run](baseline.json) uses the base ASCII helper and the
2f0700f0 toolchain. Each arm ran 300,000 calls after warmup and reported
150,000 hits. Across nine pairs the median within-pair K/Rust ratio
was 1.465. Median wall times were 126.29 ms for K, 35.01 ms for Rust
and 59.77 ms for a second invocation of the same Rust program.
The median of the individual ratios differs substantially from the
ratio of medians. The three peaks were 1,536 KiB. Scheduling noise,
UTF-8 validation and the generated ABI are all included. The scan
was slower in this sample. There is no integrated time or memory claim.

## Differential boundaries

The harness links the pinned workspace for 113 scan and truth-table
rows, 314 policy rows and 61 fixture rows. A single policy row can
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

## Generated comparisons and call controls

At seed 0x607a8d44 each of a million rounds exercises the five text
predicates, packed target updates and lookup, command vocabulary,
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
of the host allocator. The flat map can take quadratic time across
many distinct names. Inputs and row offsets must fit the plan's u32
address space. Concurrent scene lifetime remains a session concern.

The probe compiles the original crate modules and then the replacements
in two configurations. Both use a driver appended alongside the
modules. There are 31 default and 44 native scene observations, each
with a negative control at the adapter call boundary. In each build
one observation covers all 256 const descriptors. The other 73
observations across both configurations count calls in the generated
bindings at runtime. The controls must change only the selected answer.
The mounted driver uses empty typed properties, real scene storage and
the real effect and snap constructors. Nonempty carried words also run
through the staged ABI. These checks do not run a UIKit application.

## Mutation findings

[The final kmutate sample](oracle/kmutate.tsv) records 40 faults for
words and six per other file. 81 of 82 were refused. The last mutation
changes a comparison at zero and is equivalent as explained in
mutation-survivors.tsv. Repeats followed tests for malformed and full
maps, invalid binding kinds, absent readers, zero-axis snap suppression,
invalid parents and flags, gesture stack pop, terminal instructions,
autocomplete syntax errors, malformed role text, invalid masks and node
types, and unrelated field properties. The targeted gate additionally
requires a failed test summary for every seed. A compiler error alone
cannot satisfy it. An independent sample could expose more boundaries.

## Compiler audit

On 2f0700f0 the release join rejects duplicate declarations before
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

The release library on 2f0700f0 certified 920 of 1,649 sites. The suite
certified 1,960 of 2,739. Runtime checks remain at 729 and 779 sites
respectively. All 87 tests holding 522 vector rows and private checks
passed the optimized, forced-check sanitizer and Pilot comparison, then
the wasm32 exports passed under Node. The 1 MiB stack covers all 87
exports. All 36 targeted faults produced failed test assertions.
The release source join has SHA-256
67b0f57dad890f3570e313c1fca8dda6a698762cf44be7a574dba96a53d2046c.
The integration merge changed the lead's vendor selection during this
run. The standalone projection was regenerated and checked against the
snapshots again. The release join hash was identical.

The unmodified reference census includes the apps frame and
web-fixture/routes/appearance. Both are absent from tests/census.tsv.
Another difference is the three scroll margin and padding refusals
for apple-appearance. The first line is already different, with 83
apps against 81 in the ledger. We leave the expected file unchanged.
The stock harness writes the candidate to scratch and compares the
entire result with the adapted candidate.

The combined graph at aa1a78cb3 has overlapping parent and group
providers. The source passed laser check after removing the repeated
provider blocks in a scratch copy. The lead owns the actual provider
list. See NOTES.md for the exact change and BLOCKERS.md for the failure.

## Snapshot provenance

All 29 unprojected dependency files have byte-identical providers at
Laser commit 62b976780. Paths below are relative to examples/exact3.
The two generated join fragments select declarations from those files.

| Local directory | Matching provider |
|---|---|
| vendor/base | base/snapshot/004 for fields, number and text, base/snapshot/005 for ascii |
| vendor/motion | motion |
| vendor/num | motion/vendor/num |
| vendor/color | motion/vendor/color |
| vendor/schema | kernel/schema except common.lsrk, which matches engine/style/vendor/schema/common.lsrk |

Both final suites had identical per-test outcomes and produced the
same 603-line candidate ledger (SHA-256 in evidence.json). Each had
457 core-plan passes, one core-plan failure in the census and 25
core-cost passes with six ignored. Both Cargo commands exited 101.
The default check exited 1. This blocks rung 3 even with exact
agreement between the two runs. Keep the upstream gate in place.
