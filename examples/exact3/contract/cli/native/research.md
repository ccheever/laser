# Contract native binding experiment

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler, Interop
**Author:** Codex
**Date:** 2026-12-15

## Scope and constraints

[observed] LLP 0000#systems-vocabulary and LLP 0011.000 are in foundation.
LLP 0041#parallel-handoff and LLP 0041.004#one-decision-before-verification
are current. Keep portable row IDs u32, byte totals u64, and compare
published contents independently of proof counts. LLP 0037 describes
prefix ownership. The implementation uses directory.lsrk's explicit
absence and layout_graph.lsrk's unpublished work discipline. No source
is copied from either example. The lead owns shared layouts.

## Measurement rule

[inferred] Inspect the median and quartiles of paired elapsed ratios
after three warmups, rotating Rust duplicate, Rust and K. Require a
repeatable win outside noise on all primary paths before adoption.
A section lookup alone cannot decide that. No reviewer hand-off.
The lane excludes outside review. Astra 6.3, Fable and Neon seats are open.

## Platform lookup

[observed] The compiler accepted three of nine sites and retained six
checks. The [raw samples](oracle/platform.ns) measure 220,000 lookups per
column on the same strings. Median paired K/Rust was 11.73 (middle half
11.53–12.23) against Rust repeat/Rust 1.0004 (0.953–1.031). Rustc -O
uses the shipping platform constant in a direct equivalent search. K -O3
crosses the generated ABI and scans the comma-separated diagnostic list.
Both borrow the input, allocate no heap and return a four-byte scalar.
K holds 46 static bytes. Rust's seven string slices occupy 112 bytes on
this host before the name bytes. No process memory inference follows.

[inferred] Try length dispatch and direct literal comparisons in a later
integrated pass. This is an algorithm and boundary comparison, with no
evidence of a language change being needed. The mask state is one u32
owned by the enclosing row. Duplicate and unknown results are disjoint
from all seven-bit masks. Keep the Rust implementation.

## Manifest values

[observed] The caller already holds a serde_json Value. The adapter lends
its compact display in map order. K decodes via the paths group's seven-word
tape over base snapshot 007, validates against Lower's unmodified tag and
dataset predicates, and publishes triples of byte offset, length and mask.
The loan includes three u32 words per result plus seven per decoded node.
The harness budgets one decoded byte per input byte and a separate message
loan of input length plus 256. Rust still allocates and serializes the
initial Value and copies the returned strings. A materialized Value deeper
than the base parser's nesting limit and combined loans beyond u32 remain
unverified. A native typed Value lease would remove a redundant decode.

[observed] The initial sweep missed closing a sibling list before an
invalid platform. Added a vector with an empty list followed by a null
platform. The other three equivalences are recorded in mutation-survivors.tsv.
The generated Rust comparison exercised five million calls. The cost of
copying through this boundary and integrated parity remain open. No new
syntax needed. Keep the existing K record and slice rules.

## Slot

[observed] A fixed 16-byte state keeps phase, sequence, chosen path ID and
watch count across calls. The caller loans four bytes per watch and the
declaration tape. Sequence overflow is refused before cancellation, stale
calls leave the prefix alone, and a full output accepts retry. A first
mutation sweep missed sequence exhaustion. The second includes the max-u32
case. The declaration oracle reads real installed dependencies, compares
file and class, parser error text or refusal category, and checks Rust
watch order. K's state tests cover order separately. Host discovery and
formatting full path diagnostics remain outside the comparison.

[inferred] The compiler requires an explicit edit marker on each mutable
slice. That helps expose a second loan. Keep this spelling. Timings for a
complete native bake and the cost of the extra tape are unresolved.

## Desktop binding

[observed] Rust creates real direct dependencies and nested carried
exports in scratch. K receives the ordered located candidates. It checks
the final @ delimiter, target, explicit selection, first two ambiguous
rows and source and class presence. A bare scoped implements is split
at its first @ even with no version suffix. The oracle preserves that
behavior. It checks selected ordinal, root filename, class, generated
module identifier and refusal category. Two u32 offsets per returned
string plus one candidate index cost 20 bytes besides the JSON tape.
Unresolved costs include materializing all candidate documents together
and the omitted filesystem walk. The producer still has to pin the
located declaration roots, and Rust formats the outer diagnostics.
A typed lease could eliminate the extra parse. No language change proposed.

## Window fixtures

[observed] The Rust harness recovers source and manifest inputs from the
pinned integration tests. K uses Analyze's shortcut analysis on the syntax
document and compares every warning, message, span index and related note.
The three input variants include a Windows crate without a manifest. The
command replay calls Types on the five valid command occurrences and
first failing call of each invalid source. Exact refusal IDs and messages
match. This does not test boot or action argument evaluation in K. The
driver, syntax producer, type inference and CoreEngine runner remain Rust.
Separate Cargo runs cover the original compile, action and warning assertions.
