# Canvas port findings

## Scope and results

The two completed sources cover the recorded command format and the
minimum-content algorithm. The two unchanged Rust test modules exercise
K callbacks and input decisions. The 751-line session remains partial.
The [ledger](coverage.csv) records rung 2 for all five rows.

The first replay extracted Record accessors and the opcode declaration
from the Rust provider along with the original validation, budget, turn
and segment expressions. The last run has 340 scalar vectors plus 217
extended tests on each of native O3, ASan/UBSan, Pilot and Wasm. The latter
include 106 list cases, one enumeration, 76 width cases, 18 JSON inputs
and sixteen boundary and private probes. The Rust examples compile the original
modules from the pinned workspace. The six word workloads keep the
callback count, including intentionally repeated shaping. Both input
tests run with and without the drawing-only publication. Their unchanged
engine assertions check the final text and four turns.

The native generators compare one million typed records, one million
segments, one million drawer arrays and one million styled requests.
For the last set, each comparison also calls the original and adapted
advance functions. The list generator checks 2,000,257 batches through
records, lower and frame publication on the same bytes, including a full
1 MiB list of zero-operand commands, an exact-size variable-arity list
and one byte over the seal. The batches contain 4,001,255 lists.
A million generated combinations compare error precedence and
publication order across lists. These are overlapping checks. The owner
driver compares 1,024 retirement schedules to a VecDeque and separately
checks a detached frame outliving the drawing, stale revisions, numeric
bounds, double release, destruction and reuse.

## What moved

The group vendors the canvas opcode tables and scanner, number writer,
text engine and its Unicode tables, plus base snapshot 007 for UTF-8
and JSON primitives. Staging compares file contents with the providers.
The integration merge changed text/engine/core/work.lsrk, so the group
refreshed that file and repeated the check. The typed drawer array reader
and surface lookup are local K implementations. A rejected roster still
loses serde_json's exact wording and source position.

The command decoder checks structure before semantic validation in
each list, preserving refusal order across lists. All six operand bit
patterns, padding, offsets and diagnostic bytes are observable. The
tool's private Record view turns K-checked ranges into physical loans.
The platform supplies real MeasureRun styles, paragraph and callback.
K validates the run slab, applies grapheme and line-break policy, builds
slices, schedules the next nonempty job and validates its completion.
The final fold sees invalid results after every planned callback has
run. As in the sole production caller in apple/src/text.rs, the run
offsets name exactly the request strings within a slab that also holds
styles. Independently inconsistent Rust arguments are outside this
caller contract.

The published Apple records are imported directly. Native owner builds
join the lead's executable definitions from hooks, frames, sessions, revisions
and retirements because this compiler rejects imports of executable
modules in an owner. The owner stores rows and revision loans using
those shared records. The physical C scene, command and error buffers
must keep stable addresses until free. K chooses the ranges and their
lifetime. The Rust adapter serializes wake access and calls the foreign
functions. Numeric owner words transport the row fields without changing
the floating-point bits. The host still holds the private draw stamp,
engine capabilities, loader, actual channel and typed scene. The
[handoff](NOTES.md) lists the exact provider operations still needed.
Direct Session::prepared calls in the input tests bypass worker creation.
The worker comparison is independent evidence and does not establish a
complete live session.

## Session startup and worker admission

K now walks the node tags and asks the host for the selected surface
name one at a time. It checks registration before selecting the next
node. A million generated plans compare the first refused name and
the exact requested indices. The reference uses the original Rust
iteration and predicate on typed stand-ins. It returns the refused
name at the point where the original formats its diagnostic. This
test does not exercise plan decoding.

The worker callback delegates entire list batches to K through
apple_canvas_preflight. It shares the command decoder and discards the
staged commands inside K. The old Rust callback built a vector of
record views for every list, then visited every record in Rust. The
new adapter lends list sizes and bytes, splitting only at the binding
limit. All 2,000,257 batches also compare this callback with the pinned
loop over the original records and validate functions. The comparison
overlaps the existing batch count. K still allocates temporary command
storage for a check-only batch. Peak memory for a very large batch is
unmeasured.

## Session pump and detached frames

The new comparison extracts SessionDrawing::pump from the pinned file.
Both bodies run on the same scripted provider types across 1,024 turns.
The host retains each typed reply or draw only while the matching
request is live. K issues the next operation, handles Full, drains replies,
decides when to send Unavailable and selects each counter. The driver
compares results, post order, deliveries, room notifications, pending
retirement count and head, unread replies and all counters. This supplies
an oracle for scheduling without emulating engine authority.

The frame owner imports AppleDrawCommand and stages runs into an arena.
The row commit checks contiguous command and diagnostic spans and calls
the shared frame append helper. The host projects the committed contents
into contiguous storage before exposing pointers. This duplicates storage.
Commands cross the native binding in chunks of 256 and error bytes in
chunks of 65,536. The portable frame input is still a single u32 slab.
A larger aggregate, or a single diagnostic exceeding the owner binding,
has no demonstrated end-to-end comparison. Keep this row partial.

The local Verdict renderer is needed because the model and shared
providers have no corresponding spelling table. The oracle reads the
22 discriminants and four format strings from the pin. All 88 messages
are checked against Rust Debug spelling. The OS renders its own errors.
The native checks include six float patterns in each geometry and scale
position. The list driver includes all six in each operand position
and measurement includes both zero signs, both infinities, a subnormal
and NaN. No target-specific f32 min or max tie occurs in these bodies.

Two additional builds invert overflow-checks and debug-assertions.
K first rejects an overflowing charge before updating storage. Rust's
ordinary addition on the exceptional path determines whether a panic
unwinds or K resumes with wrapping. The driver compares state after
catching an overflow and pumps again.

## Negative controls and misses

The scalar replay rejects eight named faults and six skipped entries.
The binding probes enumerate every portable export and native owner
method and run each with a skipped call and with a replaced answer.
The portable probe exercises the measurement and command adapters and
calls session decisions with provider replies directly. The separate
unmodified Cargo tests detect omissions of record decoding, width,
posting, field lookup and turn classification. The dedicated header
check verifies order and the zero terminator.

Five command and measurement entry points, surface selection, batch
admission and the pump and message adapters also run with a changed K answer, followed by substitution of
the correct Rust result. The first run must expose the change and the
substitution must fail that assertion. The other internal and provider
entries have skip and default-result challenges only. These controls
cannot establish complete live engine coverage.

The sampled mutation sweep has 108 trials. It rejects 105, with zero
timeouts and [three equivalent changes](mutation-survivors.tsv). The
sample is deterministic and does not exhaust all operator changes.
Early trials missed inverse division overflow, an unknown refusal
status, invalid text, an empty span at the end of the slab, a pre-open
worker, out-of-range counters, invalid surface text and a truncated
list. A mutated allocation loop timed out. The owner now initializes a
bounded five counters. The later measurement sweep exposed a staging
mistake. Splitting at a second comment had left the first part of the
file unchanged in 11 trials. The sweep now removes only a verified
import prefix for each source. It caught a missing normal versus
preserved whitespace distinction and an empty-text workspace case.
New vectors cover both. Only edited implementation files were resampled
after the shared-owner handoff.

After the independent audit the replay and five portable tables were
resampled on 3214567e. The helper and vendor hashes changed along with
the committed Wasm suite. The worker retained its verified run.
Its first optimized sweep after the overflow changes missed an inverted
wrap guard. A direct check now asserts refusal, preserved value and retry.
The normal check verifies the rendered K units and drivers, provider and
vendor contents, scripts, vectors, result tables and compiler pin.

## Failure log

* The first reduced admission check stopped because the entry scanner
  omitted a function with an explicit lifetime. The updated scanner
  recognizes the lifetime and checks both new adapter entries.

* The first adapted session build reported E0308 because the
  disconnected arm returned the delivery verdict. Discarding the
  foreign return value matches Rust. The focused rebuild passed.
* A reduced native probe accidentally linked the adapter as the
  reference and failed with missing REPLAY. Restoring the original
  commands.rs in scratch fixed it. The full check resets this file
  before generating vectors.
* A separate cargo rustc measurement build was stopped when it began
  rebuilding dependencies. Reusing ordinary exact_scene metadata with
  exact_canvas_measure only on Apple gives E0609 on copied_side_rows
  in stock and adapted session.rs. That field is conditional in scene.
  The independently compiled pump driver tests measured counters.

* The first ambiguous mutation selector stopped with
  `AssertionError: verdict==3`. The seed now names its post branch.
* K rejected a row prefix with `LSR0107`, an unused import with
  `LSR0202`, a read-only destination with `LSR0105`, an empty fixed
  array with `LSR0102`, and reordered constructor fields with
  `LSR0109`. An attempted public arena failed with
  `Wasm Arena, Pool and Handle values must stay inside a call`.
  Explicit lengths, separate buffers, declaration order and private
  helpers resolved these. The native owner rejects typed row slices
  and executable imports. BLOCKERS.md contains minimal examples.
* The first Cargo lookup raised `StopIteration` on the hashed rlib.
  A module name collision raised
  `AttributeError: module 'integration' has no attribute 'suite'`.
  Cargo JSON and local import precedence fixed both. A scratch
  constructor failed with `missing documentation for an associated function`.
  The final adapter leaves the provider unchanged. Two E0308 diagnostics
  required widening scene generations from u32 to u64. The first
  comparison then restarted after the frame implementation changed.
  An intermediate script edit produced `SyntaxError: invalid syntax`
  at the stress import. The following commit corrected that line.
* The default library passes 42 tests and omits the Canvas product.
  With the Canvas flags each side reports `17 passed; 24 failed`.
  The 23 constructor failures say "create this product with its selected
  canvas constructor". The snapshot test fails with "a canvas is refused
  and nothing is applied". The focused three pass. The tool's canvas_2d
  target passes three with two upstream simulator ignores. The inputs
  wake test gives E0425 for exact_clock_shown_create_inputs_dialogs and
  E0308 for CoreDrawing versus CoreEngine. Forcing Canvas flags onto the
  tool also exposes that E0308. The [profile results](feature-evidence.json)
  retain command lines, flags, exits, test names and diagnostics. Matching
  failures do not earn rung 3.

## Timing and memory

The initial optimized bitmap admission baseline alternates order after
warmup. Each of seven pairs has one million calls and matching checksums.
Median wall time was 1.884 ms in K and 1.479 ms in Rust. Both median
process peaks were 2,080,768 bytes. This measures one scalar binding on
a shared host. It provides no end-to-end rendering estimate. The
[raw samples](bench.json) include both orders and the host load.
