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

## Source writers and integration

[observed] The source writers borrow length-prefixed fields and rescan
the loan for each emitted section. K validates UTF-8 and word spelling,
constructs Rust identifiers and emits into one bounded destination. The
hatch writer emits no bytes when there are no paths. The package writer
still publishes an empty vector. The stage selects complete declarations
from the CLI emitter and makes the writer record and three operations
public in scratch. The emitter controls debug escaping. We compare the
whole output to Rust on 12 fixtures with normalized roots, including
quotes, backslashes, Unicode, self and absent paths. Refusal tests include
short output and a partial fourth input field. An early sweep missed
uppercase A and the trailing fragment. Both cases now refuse their faults.
No claim about arbitrary Unicode debug escaping or non-UTF-8 OS paths.

[observed] This join uses the group's local copies of Syntax, Lower,
Analyze and Types and the CLI base 007 snapshot and paths code. It stages
the reachable declarations in their original order. Omitting an internal
blank line initially truncated a provider body. The staging script now
preserves those lines. This extraction is sensitive to provider edits.
The package candidates, typed argument facts and syntax document in the
harness stand in for missing producers. No shared record changes or K
language changes proposed.

[observed] See [evidence](evidence.json) for commands and pins. Per
module Lean approval and residual counts, excluding repeated builds,
are 3/6 platform, 57/53 words, 49/21 slot, 37/42 packages and 25/29
source. All 411 cases passed on each native arm and on wasm32. The word
sweep matched 5,000,000 comparisons. All five bypass controls detected
the removed call. Faults refused were 40, 37, 40, 39 and 36 of 40 per
module in that order. See [the eight survivors](mutation-survivors.tsv).
The window replays exercise borrowed providers and do not certify them
independently.

[observed] The suite comparison and the final group run were separate.
Only manifest functions went through the runtime adapter. No differences
in the 83 observed failing names or six failed targets. Both stock and
adapted Contract recorded 1,793 passes, one ignore and a stack overflow
during stack_depth. Both passed the 13 selected dataset and window tests
and all 19 dependent tests. Count no unseen suffix. Each full suite
exited 101. All five rows stay partial at rung 2.

## Further measurements

[observed] The [raw section samples](oracle/sections.ns) follow the
platform rotation and warmup rule. The three columns after the workload
are elapsed ns for Rust, Rust repeat and K. Compare full outputs before
timing. The table gives median paired elapsed ratios and middle halves.
These describe sample variability on this shared machine.

| Workload | Calls per column | K / Rust | Repeat / Rust |
|---|---:|---:|---:|
| Class predicate | 100,000 | 0.40 (0.36–0.48) | 0.98 (0.88–1.08) |
| Module identifier | 20,000 | 0.80 (0.77–0.83) | 1.00 (0.98–1.00) |
| One package source | 5,000 | 2.38 (1.78–2.71) | 1.00 (0.78–1.15) |
| Manifest hatches_on | 2,000 | 3.83 (3.24–4.63) | 1.00 (0.78–1.19) |

The class and identifier use equivalent Rust expressions. The benchmark
compiles the pinned Rust rendering loop without the watch and the pinned
manifest functions and dataset predicates with rustc -O. It uses release K
and includes conversion to owned Rust results on both arms. The linked
Cargo dependencies use the oracle's dev profile. Only section bodies and
the harness are optimized on the Rust side. This matters especially for
the adapter's JSON serialization. The manifest output also agrees with
the unmodified crate. There is no shipping release or integrated timing
claim.

Both class predicates borrow without allocation. The module loan is 27
bytes including the 14-byte prefix. Rust allocates a replacement and
formatted output. The writer returns 504 bytes from a 1,024-byte buffer
plus 61 input bytes including lengths, and temporary path display. Rust
builds the text and entries separately with formatting temporaries.
The manifest has 64 serialized bytes. Adapter payload capacity is 952
node bytes, 64 decoded bytes, 396 row bytes and 320 message bytes besides
serialization and result strings. Rust clones words and platform lists.
These are requested capacities or logical bytes. Neither process peak
memory nor allocator overhead was measured.

[inferred] The fixed writer loan and wire construction are visible costs.
Measure direct typed borrowing before changing the compiler. Recheck all
primary workloads on a joined build, including discovery and actions.
The faster predicates alone do not establish parity. Retain shipping Rust.

## Typed manifest and source walk follow-up

The first measurements and controls above describe the earlier compact
adapter. The new run uses compiler 3214567e. The unchanged pre-change
check passed 411 replays per arm and matched five million generated
inputs. Both Contract runs had 1,792 observed passes, 84 failures, one
ignore and the stack abort. Both passed the 13 selected cases and all
19 dependent tests. The original gate exited 1 on those two full runs.
The gallery source protection test was an additional stock failure
compared with the first experiment. Its cause is unresolved.

[observed] The runtime adapter now transports a borrowed Value without
looking up a manifest key, formatting numbers or serializing JSON.
It emits array and object brackets, length-prefixed unescaped keys and
strings, literal tags and little-endian eight-byte numeric payloads.
K uses an iterative index with a parent and an exclusive subtree end.
K selects the key, allocates typed results, performs validation and
ordering, and uses base_quote, base_digits and base_display only on
offending values. The private compact reader and typed reader share
one projection. Checking each arena push and publishing after the last
one keeps failure local. The scratch arena is released with the call.

[observed] Direct typed vectors include a 132-level nested materialized
value, empty containers, escaped controls, ordered objects, a ninth
word, both integer extremes and signed zero. Separate malformed tests
cover every one-byte tag, invalid UTF-8, short payloads and every short
display destination in the boundary examples. Generated numeric inputs
include both zero signs, a subnormal, infinities and NaN. serde_json
converts nonfinite values to null before the public call. No floating
result or host min/max operation occurs in these six entries. The
earlier tape budget and JSON parser depth limit no longer apply on
this runtime path. Output growth saturates at u32::MAX. A single
typed input, result or file spanning more than one ABI loan still
needs segmentation. Very large insertion sorts remain unmeasured.

[observed] The second runtime owner is the app_text walk. Its three
words hold the pending operation, live directory depth and requested
output prefix. K filters directories, checks filename suffixes, chooses
the next operation, handles errors and emits source bytes and separators.
The host holds one ReadDir per open directory, reads OS bytes and
copies result fragments. The walk uses no recursive Rust or K calls.
Directory ordering remains the host's. The simulator substitutes the
filesystem under an unchanged copy of the pinned Rust body. The real
filesystem comparison calls the linked, unmodified crate. Generated
cases use the simulator to avoid a million physical directory trees.
Trace vectors check requests and depth separately from Rust's bytes.

[observed] All six entries now share the installer list with the control
generator. For each entry a separately linked control skips K and
another calls K and discards the marked answer. All 12 were rejected.
The mutation ledger binds each replay to its compiler, reachable K,
vectors, generated test, runner and mutation tool by content. Earlier
unchanged results were imported only after checking the original digest
and TSV. New sweeps use the Wasm vector stage first and stop on refusal.
Base matching checks the bytes of each module against the newest
published snapshot. The runner compares failing names, missing verdicts,
aborts and failed targets even on a nonzero Cargo exit.

### Paired costs

[observed] The [second section run](oracle/typed-sections.ns) repeats
the original measurements after moving manifest storage. Median K/Rust
elapsed ratios and middle halves were 0.395 (0.390–0.396) for class,
0.750 (0.643–0.927) for module name, 2.37 (2.10–2.57) for source and
3.27 (3.14–3.83) for manifest. Corresponding repeat controls were
1.001 (1.000–1.154), 0.999 (0.987–1.059), 0.992 (0.849–1.130)
and 1.012 (0.998–1.232). The manifest result remains a regression.
The data do not isolate the change from machine load. Nine index
records cost 252 payload bytes and two output rows cost 24. The
initial host loans cost 96 bytes for rows and 512 for messages and
detail together, plus the event wire, borrowed-value traversal stack
and results. Arena growth and allocator overhead are excluded.

[observed] The [physical walk](oracle/walk.ns) compares Rust's pinned
app_text body at rustc -O and release K plus the actual OS adapter.
The same tree has six selected files, four excluded subdirectories
and 774 output bytes. Three warmups precede 15 rotating triplets of
64 walks per column. Median K/Rust was 1.119 (0.835–1.425) and Rust
repeat/Rust was 0.891 (0.672–1.003). K's host used three open iterator
slots at peak, 128 input and 129 output fragment bytes for a selected
file besides paths, state and the aggregate. Rust keeps recursive
frames and a temporary source string. No process peak was measured.
The interval leaves parity unresolved. Keep shipping Rust.

[inferred] Typed arenas express ownership directly. The extra argument
copy and two result conversions still merit profiling at the application
boundary. The existing callback restriction is reproduced in
[repro/native.lsrk](repro/native.lsrk). A resumable caller is available
as a design option. No new syntax or language change is proposed.

### Full check on the updated port

[observed] The final [run](evidence.json) passed the comparison. Each
build passed 534 cases. The generated arms matched 5,000,000 manifest
and 1,000,000 simulated walk inputs. The seven standalone verifications
reported 248 approved sites and 180 residual checks. The changed word
module rose from 57 to 66 approvals. No unchanged module lost approvals.
The three changed implementations refused 117 of 120 seeded changes.
Together with the four unchanged modules this gives 272 of 280, with
[eight equivalent survivors](mutation-survivors.tsv).

Both full Cargo invocations exited 101. Each recorded 1,792 passing
Contract tests, the same 84 failing names, one observed ignore and
a stack overflow in the integration target. Neither the missing-verdict
nor additional-failure check found a difference. Both passed all 13
targeted cases and all 19 dependent cases. The adapted vnext launch
stalled in the system loader for several minutes and resumed without
intervention. The full comparison completed. No row reaches rung 3.
