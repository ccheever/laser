# Code emitters

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Interop, Verification
**Author:** Codex
**Date:** 2026-12-15

[observed] The first name writer uses one initialized loan and shifts
a keyword in place. The nine Post and Author fields agree byte for byte
in all three arms. Lean approved 92 of 155 sites across two modules.
Bounds checks remain on the cursor, as anticipated in LLP 0037.
[inferred] Retain explicit cursors. The comparison of whole bindings
will include this small pass. No standalone speed claim or syntax change.
The lane excludes reviewers. Astra, Fable and Neon seats remain open.

## Rust shape writer

[observed] The initial whole-file comparison found two extra blank
lines in each value conversion and a capacity refusal masking a field
collision. The corrected writer reuses the unpublished loan for the
diagnostic. All 26 bindings and errors now match with exact space and
refuse with one byte less across three arms. The split type walk
builds with Lean. The sorted list and name comparisons allocate temporary
arenas. The experiment measures these costs inside the K call.

[observed] The first paired baseline is in baseline.csv. The shared
process peak was 8,290,304 bytes, with a 599-byte projection and a
5,411-byte destination. This does not isolate heap costs per arm.
K took more time and includes a fresh scratch allocation for every
pair of names. Keep Rust. Cache each normalized key once in a later
optimization pass. No language change needed for this comparison.

## Native modules

[observed] The eight additional bindings include two extensions with
colliding local spellings, an owner, send and live names, whole JSON
options and enum and optional enum checks. The 34 combined vectors passed
all three arms. module.csv records paired times for Upload. The shared
process peak was 8,355,840 bytes, with a 597-byte view and a 3,176-byte
destination. Repeated JSON scans and key comparisons remain in the K
path. Keep Rust. Before considering syntax changes try one parsed index
per substitute and one normalization per name. Neither requires relaxing
the synchronous loan.

## TypeScript writer

[observed] The explicit frame stack covers option and list precedence,
anonymous records and named shape discovery. The writer reads Send
operands using the vendored plan layout. It sorts JSON spellings for
source unions, retains token order, and canonicalizes each substitute
in K before selecting unique tool schemas. See oracle/vectors.jsonl.gz.
The native and Wasm builds and all three test arms passed 60 whole
answers, including 10 refusals. The plan error is a completed dependency
result. The separate invalid view probes test the K boundary itself.

## Paired comparison after joining the editor

[observed] On compiler 91ed8193 and Rust 1.100.1 the optimized library
uses thin LTO. For each workload, 15 pairs alternate which arm goes first.
Each sample averages 100 calls after warmup. The repeat of stock Rust
provides a noise control. Times are medians in ns per call. Each ratio
is the median of within-pair K/Rust times, with a 95% percentile interval
from 5,000 seeded bootstrap resamples. Each process runs all four arms.
RSS is its high-water mark in bytes, so it cannot rank per-arm memory.

| Workload | Shipping Rust | Repeat | K integrated | Integrated ratio | RSS |
|---|---:|---:|---:|---:|---:|
| Post bindings | 9513 | 7891 | 22535 | 2.65 [1.99, 3.07] | 8716288 |
| Upload module | 6268 | 5181 | 16740 | 2.50 [2.04, 2.64] | 8699904 |
| Post TypeScript | 8613 | 8895 | 20803 | 2.00 [1.74, 2.52] | 9519104 |

| Workload | Rust writer | K writer | Section ratio | Input bytes | Output incl. status |
|---|---:|---:|---:|---:|---:|
| Post bindings | 5588 | 19840 | 3.02 [2.90, 3.65] | 599 | 5411 |
| Upload module | 6421 | 11482 | 1.82 [1.55, 2.09] | 597 | 3176 |
| Post TypeScript | 6887 | 6678 | 0.91 [0.82, 1.03] | 599 | 26921 |

[observed] The integrated timer compiles the actual adapter emit function
in the measurement binary. It includes the Plan query, projection, scratch,
growth from 8192 bytes, conversion and copying. The section timer uses
a prebuilt loan and allocates the known output size. For Rust sections
the harness compiles scratch copies of the pinned Rust and TypeScript
writers with the Plan validation call removed. Module Rust already skips
that gate. Stock calls always use the unmodified rlib. The timer compares
every returned string with that library's answer. TypeScript needs a
2396-byte tape. See the [pairs](bench.json), [driver](oracle/measure.py)
and [timers](oracle/bench.rs). A first attempt to compile the separate
section missed contract_lower. The harness now gets its optimized rlib
from Cargo's JSON records.

[inferred] Keep shipping Rust. Shared host load, different input layouts,
allocation choices and a noisy Rust repeat limit these estimates. The
TypeScript section interval crosses one. All integrated intervals exceed
one. Profile the name normalization loop, repeated JSON scans, projection
copy and TypeScript buffer growth separately before optimizing. A leased
validated Plan view and reusable scratch could reduce those costs. Neither
is grounds to bypass the validation required for a public Plan.

## Ownership and limits

[observed] Direct imports of CliRustOptions and CliValueCrate removed
duplicate shared declarations. A single join still keeps private writable
records and arena loans in one implementation. The compiler accepts a
byte arena loan. For the JSON index we lend caller storage because the
corresponding u32 method failed. See [BLOCKERS.md](BLOCKERS.md) for the
probe and the bounded-loop rewrite. Review of the module scan also caught
a false negative on allocation failure. Both key decoding and comparison
now propagate overflow before publication. Resource exhaustion was not
injected at every allocation site.

[observed] Base 006 supplies the UTF-8, JSON, ASCII, numeric and radix
operations. The plan layout, source predicates and type declarations
are unchanged copies from plan/code/layout.lsrk, plan/semantics/sources.lsrk,
plan/code/unsettled.lsrk and plan/types.lsrk. The join selects only the necessary declarations.
The local cli_emit_token_match implements the Forma export predicate.
The local text helpers implement Rust Debug escaping, with printable
ranges checked against the pinned toolchain. The working sets, comparison
order, private projection, substitution lookup and frame stack are local.
Plan::redecode still runs in the Plan crate on request.
A projection of writer columns cannot replace that validation of the full
plan. The Rust shim continues to supply its result.

[observed] Early mutants exposed missing checks for multibyte names, a
one-past-end ID, a missing element, an empty owner, an empty record and
role-dependent export matching. Each now has a regression probe. The
seeded scan samples two faults per executable file. The declaration
literals and the generated Unicode ranges are data. The one same-token
replacement is documented in [mutation-survivors.tsv](mutation-survivors.tsv).
The extra directed trials cover specified branches. Neither set establishes
exhaustive mutation coverage. See [evidence.json](evidence.json) for the
three-arm counts, the common suite failures and the exact trials.

[observed] Reversing the short-tape guard let a caller with one word
enter the resize loop for two bytes. Growing the byte output could
never repair the missing tape. The mutant reported 94 passes and five
failures, including Pilot fuel exhaustion. The audit rejected this run
and excludes it from the refusal total. The original guard remains.
A separate status-code mutation must fail the short-tape probe without
exhausting fuel. The unchanged suite has no fuel exhaustion.

[inferred] Keep the current syntax. A caller-owned tape works on both
targets and its cost is measurable. A future library experiment could
accept an initialized word arena once the same lifetime checks as for
bytes are available. The immediate optimization candidates are caching
normalized names and using the validated producer view in place of a
second packed copy. This requires a separate integrated comparison.
No language change is proposed.

## Steer follow-up on Rust output

[observed] The joined sources contain no unchecked invariant, duplicate
definition, signed 64-bit slice, oversized stack local or floating-point
literal arithmetic from this group. The dynamic needle tests compare
equal and unequal strings of the same length. The compiler rejected a
duplicate helper name when adding the request loop. The new cursor now
validates completion order and generation, handles module count zero
and requests each declaration separately. K asks the plan dependency
for validation and formats all 35 error variants and eight nested code
errors from tagged fields. The updated replay passed 154 tests across
all three arms and 103 native and Wasm answers. The final counts below include the editor client.

## Editor and design follow-up

[observed] Indexed type rows support both a Plan table and the symbols
client. K asks the latter for one missing node. Seven node variants,
a pending lookup and a missing answer replace the generic writer. An
attempt with a pending lookup discards its temporary output and work list.
K publishes new shape IDs in first-use order.
Replaying the stack per lookup trades copying for a simple loan lifetime.
The adapter's checked-ID and path leases stay in Rust. The K design
cursor consumes read and parse completions. The unchanged plan/code
alias resolver now supplies the action view. The initial 158 tests passed on
all three builds. Review exposed a missing side effect. A record with
a known shape followed by an unsupported type returns None but keeps
that shape in Noted. K had discarded it. The correction distinguishes
a pending lookup from an actual refusal and publishes the prefix only
for the latter or a successful write. The 159th test checks retained
IDs, short ID storage and a refusal with no names.

[observed] The original call probe detected a fixture that never
reached the export list and failed with `missed call 11 cli_emit_exports`.
A valid Forma header fixed the fixture. Each live comparison requires
both equality with the untouched dependency graph's answer and an
observed return from the expected K binding. The negative control
supplies the correct text and suppresses the call. The generated
editor, parameter and design inputs run in batches of 1000. The
observation checks a batch, while equality covers all its members.
The generator also varies nested and malformed JSON, UTF-8, labels
and option flags in one million plans, checking all six public writers.
These samples cannot rule out every malformed input or allocation
failure. See [the evidence](evidence.json) for outcomes.

## Compiler update 5

[observed] The compiler and Lean checker changed together during the
Update 4 run. Commit 3c98b6a30 retains that comparison. A separate build
on 91ed8193 passed the same 159 tests and produced byte-identical native
archive, generated Rust bindings and Wasm module. Lean retained 1532
approved sites and 850 runtime checks. There is no private fixed array,
signed owner slice or widened storage index in this implementation that
needs rewriting for the new rules. The timing variation between these
two runs with identical binaries is evidence of the noise on this host.
