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

## Paired comparison after adopting the shared modules

[observed] On compiler 3214567e and Rust 1.100.1 the optimized library
uses thin LTO. For each workload, 15 pairs alternate which arm goes first.
Each sample averages 100 calls after warmup. The repeat of stock Rust
provides a noise control. Times are medians in ns per call. Each ratio
is the median of within-pair K/Rust times, with a 95% percentile interval
from 5,000 seeded bootstrap resamples. Each process runs all four arms.
RSS is its high-water mark in bytes, so it cannot rank per-arm memory.

| Workload | Shipping Rust | Repeat | K integrated | Integrated ratio | RSS |
|---|---:|---:|---:|---:|---:|
| Post bindings | 6993 | 7065 | 13251 | 1.91 [1.86, 1.96] | 9175040 |
| Upload module | 4487 | 4377 | 10392 | 2.35 [2.30, 2.36] | 9240576 |
| Post TypeScript | 7527 | 7487 | 15241 | 2.03 [2.03, 2.04] | 9912320 |
| Unknown timers | 1951598 | 2210436 | 2377207 | 1.10 [0.88, 1.41] | 8601600 |

| Workload | Rust section | K section | Section ratio | Input bytes | Output |
|---|---:|---:|---:|---:|---:|
| Post bindings | 5001 | 10167 | 2.04 [2.02, 2.07] | 599 | 5411 bytes |
| Upload module | 4388 | 9135 | 2.08 [2.05, 2.10] | 597 | 3176 bytes |
| Post TypeScript | 5859 | 5964 | 1.01 [0.97, 1.04] | 599 | 26921 bytes |
| Unknown timers | 142 | 261 | 1.78 [1.67, 1.84] | 232 | 2 diagnostics |

[observed] [The snapshot timer](oracle/snapshot.rs) extracts the timer
fixture from the Rust test. The section asks both implementations for an
owned copy of a borrowed diagnostic list. It includes dictionary marshaling
on the K side. The integrated Rust baseline returns its original owned
list directly. The K arm invokes the same stock path producer from its
request loop. Both sides check both errors, including related locations,
on every call. The shared filesystem and the variation in the repeat make
the integrated result inconclusive. These measurements cannot predict
a K implementation of the producer. Writer sizes include the status byte.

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
TypeScript section interval crosses one. All three writers have clear
integrated regressions. Profile buffer retries, JSON scans, projection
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

[observed] Base 007 supplies the UTF-8, JSON, ASCII, numeric and radix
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
seeded scan now samples ten faults per executable file. The declaration
literals and generated Unicode ranges are data. See the [trial
log](mutation-results.tsv) and [equivalences](mutation-survivors.tsv).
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
bytes are available. The immediate optimization candidates are reducing
output retries and using the validated producer view in place of a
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


## Update 6 and the independent audit

[observed] On 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039 the refusal
mismatches reproduced under all four options that request source
generation. Validating output types before writing removes both the
wrong priority and the stray text. See [audit response](AUDIT-RESPONSE.md)
for the new tests. The K implementation owns trie insertion, collision
selection, ordered traversal, output escaping and working storage.
Direct arena arguments keep the lifetime of the index clear. An explicit
stack avoids recursion proportional to the length of a name. The extra
bookkeeping is a cost compared with Rust's standard map. No language
change is proposed.

[observed] The [scale driver](oracle/scale.rs) measures the Rust writer
on reverse insertion, where the old K implementation shifted every prior
row. Each size has 12 alternating pairs of single calls after warmup.
The section uses a prebuilt input, an exact-sized K destination and
a Rust copy without revalidation. The integrated comparison includes
all retries and the stock validation. Measurements below are median
milliseconds, with within-pair time ratios and bootstrap intervals
calculated as above. On 3214567e peak RSS for this process was 146554880 bytes,
including the untimed long-name, wide-record and deep-list case.

| Shapes | Rust section | K section | Section ratio | Stock Rust | K integrated | Integrated ratio |
|---:|---:|---:|---:|---:|---:|---:|
| 500 | 0.267 | 0.887 | 3.30 [3.20, 4.80] | 0.322 | 3.637 | 11.49 [9.67, 12.93] |
| 1000 | 0.536 | 2.374 | 3.27 [2.59, 10.54] | 0.636 | 11.392 | 12.29 [7.03, 19.49] |
| 2000 | 1.057 | 3.426 | 3.29 [3.20, 3.73] | 1.217 | 25.944 | 16.52 [8.12, 28.64] |
| 4000 | 3.693 | 7.500 | 2.69 [1.68, 3.01] | 4.531 | 50.045 | 8.70 [6.74, 15.92] |

[inferred] The trie removes the triangular comparison count by construction.
The variation between samples limits any inference about growth rates.
The 4000-row answer occupies 4050402 bytes. Starting at 8192 takes nine
doublings, repeating indexing work. A future integrated pass should
compare a K sizing pass or retained output with those retries and account
for peak memory on tiny and large inputs. A shared Rust comparison should
retain its normal growing String. No adoption decision follows from
the faster individual K samples.

## Shared compiler turns

[observed] The published CLI modules let the emitter construct its
context, diagnostic batches, source table and graph directly in K.
The adapter lends separate dictionaries for each invocation. A path
miss causes a read, a refusal stops the turn, and the producer receives
the ordered lease after sealing. The two callback forms distinguish the
file provider from an all-diagnostics query. File compilation still
returns the full joined failure list even though the shared path turn
counts only its first error. See [the handoff](NOTES.md) for the
boundary with the external loader. This follows LLP 0042, “How the
work is organized”.

[observed] The first seed sweep admitted changing the first module
boundary from >= to >. Corrupting each operation in a successful
six-operation history exposed it. On 3214567e the repeated sweep
rejected all ten changes without timeouts. An independent Rust map
and operation model matched 1,000,000 generated turns with arbitrary
non-sentinel field IDs, optional homes, repeated aliases and failures.
These compare the protocol, not the external compiler implementation.

[inferred] Replaying immutable completion prefixes revisits earlier
operations for each module. Passing the cursor as a typed value between
host calls could reduce that cost. It would need generation and owner
checks on every resume. The current internal K calls already share the
records without scalar reconstruction. No additional syntax needed.
