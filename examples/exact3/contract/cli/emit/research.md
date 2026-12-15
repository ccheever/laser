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

[observed] The optimized application-level baseline in bench.json
has a median slowdown in each workload. It reports paired samples,
seeded percentile intervals for the median of within-pair ratios,
Rust repeat samples, each loan length and whole-process peak RSS.
The section comparison excludes constructing the input projection,
which Rust does not need. The integrated comparison includes projection,
the original plan gate where required, UTF-8 conversion and returned
bytes. Both arms compare complete results. The benchmark allocates
the exact output length already known from warmup. Real adapter growth
may cost more. Shared-host noise and asymmetric layouts limit inference.
[inferred] Profile normalized name caches, reusing output across calls
and avoiding duplicate validation before adoption. The K section alone
can cost less than the whole Rust call for TypeScript. The boundary
costs erase that advantage. No syntax change is warranted by this sample.

## Evidence and remaining work

[observed] The final benchmark ran 15 alternating pairs of 100 calls per
arm on the pinned optimized library with thin LTO. The second Rust call
per pair is a noise control. Times below are medians in nanoseconds per
call. The ratio is the median of paired integrated K time over Rust time,
with a 95% percentile bootstrap interval over the 15 pairs. The last
column is the combined process high-water mark in bytes.

| Workload | Rust | Repeat | K writer | K integrated | Ratio and interval | RSS |
|---|---:|---:|---:|---:|---:|---:|
| Post bindings | 6981 | 6877 | 16324 | 19278 | 2.78 [2.68, 2.80] | 8290304 |
| Upload module | 4510 | 4477 | 9647 | 10738 | 2.38 [2.35, 2.42] | 8339456 |
| Post TypeScript | 7695 | 7700 | 5886 | 9350 | 1.19 [1.16, 1.21] | 8912896 |

[observed] The first two loans are 599 and 597 input bytes with 5411
and 3176 output bytes. The TypeScript loan is 599 bytes with 26921 output
bytes and 2396 bytes of tape. The integrated sample rebuilds the projection.
It uses the same shipping Rust functions as the oracle. Rust does not expose
a writer over this projection, so the K writer column lacks a matched
section-only Rust comparison. It cannot establish a section speedup.
No primary integrated workload reached parity. The raw samples and
measurement code are in [bench.json](bench.json) and [bench.rs](oracle/bench.rs).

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
are unchanged copies from plan/code/layout.lsrk, plan/semantics/sources.lsrk
and plan/types.lsrk. The join selects only the necessary declarations.
The local cli_emit_token_match implements the Forma export predicate.
The local text helpers implement Rust Debug escaping, with printable
ranges checked against the pinned toolchain. The working sets, comparison
order, private projection, substitution lookup and frame stack are local.
The independent Plan validation adapter operates within the Plan crate.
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
all three arms and 103 native and Wasm answers. Recheck the integrated
boundary and time it after joining the editor client.

## Editor and design follow-up

[observed] Indexed type rows support both a Plan table and the symbols
client. K asks the latter for one missing node. Seven node variants,
a pending lookup and a missing answer replace the generic writer. An
attempt with a pending lookup discards its temporary output and work list.
K publishes only new shape IDs, in first-use order, once the text fits.
Replaying the stack per lookup trades copying for a simple loan lifetime.
The adapter's checked-ID and path leases stay in Rust. The K design
cursor consumes read and parse completions. The unchanged plan/code
alias resolver now supplies the action view. The 158 tests passed on
the three builds. A separate adapter comparison follows.
