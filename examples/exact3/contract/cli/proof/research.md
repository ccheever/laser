# Proof emitter experiment

## Scope and ownership

This experiment replaces Lean term generation for the three assigned
modules. The adapter removes the original lean.rs, components.rs and
sharing.rs from a scratch copy before compiling the K-backed tests.
Shipping Rust and all tests stay unchanged. [The interface](README.md)
describes the loans and [the join](NOTES.md) describes the group boundary.

A Rust string writer was the first slice. The first development probe
extracted that function to test the link while Cargo built. All retained
differentials link the pinned contract crate. The final implementation
validates input, counts escapes and copies once into caller storage.
Capacity refusal leaves the literal loan unchanged. For compound terms
only the returned successful prefix may be observed.

The directory and layout graph examples informed the ownership design.
No source came from those examples. [Snapshot 006](vendor/base/text.lsrk)
provides byte ordering, UTF-8 validation and scalar decoding. The paths
group's [root module](vendor/paths/root.lsrk) supplies cli_parent.
The check compares all five vendored base modules with the newest
numbered snapshot. The native query library stages unchanged syntax,
lower, plan and types sources. It resolves argument slots, attribute
targets, runner-owned sources, record calls, named type terminals and
CLDR formatting records. Its build approved 929 sites with 694 residuals.
K uses local code for decimal and raw-bit hexadecimal
printing, format substitutions, list separators, framed pairs, lossy path
display, shape traversal and ordered insertion. No platform floating-point
calculation is involved.

The checked projection borrows the type checker's facts. K reverses each
new suffix of an arena of pending jobs to visit children in source order.
It validates references as they enter the worklist. It emits a trial body
to learn about localization and shape use, searches that body for the
same quoted names Rust uses, follows types transitively, orders visible
rows, then writes the header and body. Payloads take precedence over a
same-named shape. Component declarations reset their preorder counters.
A separate walk computes typed zeros for inactive enum fields. K now allocates both the packed document and its span index.
Each site consists of an offset and the imported CliSpan. The sorted
append order permits binary search without a Rust map. The store takes
a mutable arena loan across a module call. Borrowing its initialized
records as a slice gave LSR0107. The byte arena does support that loan.
The join retains the emitter's private job and traversal state.

The K driver checks completed operations, maintains its own history in
a fixed loan and stops at the first failure. Rendering and diagnostic
lookup are one K operation. Source positions compare by all four public
coordinates. The constructor Span::at cannot restore the parser's private
expression extent. The typed sharing writer publishes byte ranges as it
writes each name and expression. Rust copies those ranges into Strings.

The syntax projection now supplies type vectors independently of
declarations. K associates each declared item with its type, resets
indices at each component and looks up persistence by name. A K selector
joins the attribute query and handler lookup. For already checked
annotations K resolves terminal names from syntax and membership facts.
This path relies on the checker having validated nesting and bounds.

Rust still traverses live AST and expansion objects, supplies shape
memberships, occurrence queries, enum fields and standard library
signatures and dispatches the front-end operations.
These operations use contract-syntax, contract-types, contract-lower,
exact-plan and the CLI driver. Their full K interfaces are not joined
here. The projection is large and visits more input than some writers
need. The OS performs requested reads and canonicalization. The host
provides error reasons, grows initialized buffers and owns the returned
Rust collections. The K request history stops on the first failure. The
adapter's synchronous calls do not model a cancellable filesystem lease.
The packet format assumes a checked producer. Malformed-row tests cover
several invariants without constituting validation of arbitrary bytecode.

## Correctness and limits

[check.sh](check.sh) rebuilds the oracle, re-harvests the cases, compares
the decompressed vector contents, builds K with Lean, runs all three
Laser test arms and exercises the Wasm exports through Node. Commands
and outcomes are in [evidence.json](evidence.json). The 274 proof tests include
26 strings, 31 types, 20 raw paths, 168 successful projections, eight
compiler refusals and 21 other checks. Two more tests exercise the
joined selectors. The 42 positive documents
cover expanded, plain, component and sharing results. The negative
harness mutates checked syntax while retaining its type judgment, then
compares Rust messages, pass, ID and spans with K's code, message and
fault offset. The node and path probes also exercise failures that do
not arise in a well-formed expansion. Pilot has a 200 million fuel limit.
All 176 document vectors pass on Wasm through both typed and packed
entries. The refreshed representation preserves all 164 earlier successful
answers and all eight diagnostic codes and messages. The internal offsets
changed. The negative oracle independently checks the original spans.
Four new cases exercise persisted settings. Standalone verification
approved 884 sites with 148 residuals. Native and Wasm builds each report
1,059 approved and 232 residual sites including imported modules. Runtime
checks remain at residual sites.

A seeded generator compares one million inputs per entry for cli_string,
cli_ty, cli_proof_parent and cli_proof_io. The bytes include all single
byte values, path components, controls, invalid sequences and Unicode.
Of the million byte strings, 254,563 were invalid UTF-8. Those check
Rust UTF-8 rejection before the &str boundary. Type inputs include
nested wrappers, record and enum names, both ID carriers and bounds.
The source and checker entry points have corpus coverage only. No
million-case source grammar or complete guard coverage is claimed.

The separate native sweep matched 1,172 successful answers. Ten inputs
need other context, including property scripts and external modules.
For two more documents the plain and component source entries refused
before emission, twice for an app-relative sound and twice for a missing
design axis. These four calls do not count as successful comparisons.
The public probe separately tests the driver path and compares successes
and errors together. It exercises eight APIs on 324 inputs plus four
missing-path calls. The post-migration comparison matched 2,494 successes
and 102 errors. The scratch bridge records hits after successful K
returns. A separate stock probe covers all ten public calls. For each
entry a fresh process forces an early return, and the test requires its
specific missing-call assertion to fail. All ten were caught. The corresponding stock and
adapted output digests are recorded in the evidence. The compiler-suite failures are recorded separately
from the emitter comparisons.

The first mutation sample exposed untested conditions in type row
lengths, prop coercion, timers, statement dispatch, modal routes, record
shadowing, enum arms, raw identifiers, short sharing frames and cyclic
type references. The replay now includes the missing fixtures and private
misuse cases. In Update 6 an arity mutation survived the first store
trial. The added matrix covers fixed tags and neighboring sizes. A
redundant check for an empty tag entry led to a separate slice handler
with empty and short-loan tests. A changed timer kind survived the first
full audit because the reduced set lacked the change fixture. Adding
change and after rejected the same three seeded faults on retry. The
final audit rejected all 48 sampled faults across 16 files with seed 63. All 17 additional behavior changes caused test failures without fuel
exhaustion, including one that changes only a sharing range. A build error
alone cannot pass this second test. Sampling leaves untested conditions,
particularly hypothetical malformed inputs and very large capacities.
This is partial evidence.

All twelve source fixtures and generated inputs in shared_derives are
included. The generator uses the Rust closures at the pin. Those eight
tests observe plan size, runner actions, ownership and call depth. None
goes through Lean. Replaying the inputs in the four proof writers does
not establish their runner assertions. The driver and runner are outside
this assignment.

## Cost

The named workload quotes the same 240 bytes of ASCII, controls and
multibyte input 10,000 times per sample. Each operation returns an owned
418-byte result. The release reference and optimized K use identical
input, checked for equal output before timing. Order alternates each
pair. The [initial measurements](oracle/baseline.txt) have median times
of 7.70 ms for Rust and 16.17 ms for K. In the [repeat](oracle/paired.txt)
Rust ranged from 7.79 to 13.00 ms with median 8.99 ms. K ranged from
11.54 to 19.29 ms with median 13.55 ms. K was slower in all 14 pairs.
The repeated run on a shared machine shows substantial variation. These
measurements include dispatch and the host-side copy. They do not isolate
the compiler from the algorithm or demonstrate integrated performance.

The [Update 6 repeat](oracle/update6.txt) ran alongside the tail of
the fault audit. Medians were 15.77 ms for Rust and 18.67 ms for K.
K was slower in six of seven pairs. These are shared-host measurements
of quoting only.

The Rust string reserves 484 bytes. K uses a reusable initialized 962-byte
loan and copies the successful 418 bytes into owned host storage. The
literal routine allocates nothing internally. The document walker uses
eight bytes per live job and four per shape index, plus arena overhead.
The largest input packet is 414,474 bytes. Its raw traversal and text
occupy 1,030,941 bytes. The K site index adds six u32 words per row
before allocator overhead. Both the input and the packet are live during
rendering. Growing the destination requires rebuilding the packet, and
the body is visited twice. Whole-program peak memory and timings remain unmeasured. Keep
shipping Rust. A future integrated measurement should reuse checked views
and compare direct emission against the cost of building the projection.

## Update 7: the shared list turn

The walk now uses the lead's `cli_list_begin`, `cli_list_request`
and `cli_list_supply` from shared/lean_list.lsrk for Rust's private
`list`. The functions are imported unchanged and cover all eight Rust
call sites: resource and placeholder arguments, statement bodies, send
and call arguments, handler arguments, element positionals and child
nodes. The walk owns its output through a `CliLeanEmitter` on an
`Arena[u8]` (shared/lean_emitter.lsrk). It copies the output into the
lent destination only on success. The turn's request on item `next`
selects the expression, statement or node writer. An item of another
writer is refused. The turn writes the brackets and separators. On a
failure inside open lists each turn discards its list, innermost first,
and the outermost turn's failure ID is the walk's result.

* No row was raised. src/lean.rs stays `partial` at rung 2. Rust
  still projects Checked, calls admission and check_all, loads sources
  and strings, and assembles CompileError. Those wait on the CompileCx,
  sources::Sources, CompileError and lean::Emitter seams, not on
  lean::list.
* Full check on 2dc75ef9db, compiler 3214567e. Lean verify approved
  932 sites with 161 residual. Native and Wasm builds approved 1,118
  with 247 residual. Lists add sites, so these counts are not
  comparable with Update 6. All 277 tests (275 replay and 2 selector)
  passed on native-o3, native-asan-ubsan and Pilot. The run made 1,172
  corpus comparisons, 168 checked inputs and 8 refusals, all matching,
  and all 176 Wasm vectors matched. The public comparison matched all
  2,596 results.
* R9 for the seam. Three seeded faults each failed as a wrong result
  in a completed run: skipping the turn's item or close call
  (`semantic_walk_list_skipped`, counter.0), dropping the turn it
  returned (`_list_replaced`, counter.0) and skipping the discard on a
  failure inside a statement list (`_discard_skipped`, refusal2.4). The
  kmutate sweep on walk.lsrk, the only proof K file edited, refused 3
  of 3. A first version let the walk dispatch by tag, so the turn's kind
  could not be observed. Its `i==0 -> true` mutant survived, and the
  request now selects the writer. A discard that is emulated without
  the call cannot be observed, because a failed walk publishes no bytes.
* Rung 3 still fails. Stock and adapted cargo test each give 1,892
  passed, 86 failed, 11 ignored and one aborted binary. The failure sets
  are identical. A stale index.lock in the persistent scratch copy had
  emptied its git index, which made icon_path_readers fail in both
  runs. suite.py now rebuilds a missing index.
* Cost. Pilot copies the caller's whole arena into each call of an
  imported function that edits it (BLOCKERS.md, repro/pilot_copy). Per
  fragment calls of the imported `cli_lean_append` took a two-case
  replay to 1,002 s. Cutting finished items out and supplying them took
  depth-true.0 to 188 s against 5.7 s before. The walk now writes
  ordinary text through a private `cli_proof_emit` that applies the same
  rule to the same record. It supplies an empty fragment to open each
  item, so only the turn crosses modules (NOTES.md, For the lead). The
  two-case replay takes 37 s, and the vectors check takes 2:28 against
  1:35 at the start of this session. Native time for the walk was not
  remeasured. The quoting benchmark does not cover it.

## Authoring friction

The known recursion limit led to an explicit stack. Combining name scans
and transitive closure in one loop nest failed the Lean cutpoint check.
Separating seed discovery from the worklist passed. Named arguments are
required for adjacent like-typed parameters. Arena writes use indexed
assignment. The native SDK needed a Darwin linker selection shim, and
the release oracle needs Cargo LTO disabled and the abort panic strategy
when linked with rustc. The fixes keep all checks enabled. No compiler
change or independent review is claimed.
