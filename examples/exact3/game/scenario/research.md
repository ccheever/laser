# Scenario port study

## History

The oracle links the stock release rlib. The names and negative run alias
come from wasm_drive.rs, with prefixes, non-ASCII, NUL and seeded edits added.
The first 41 records passed two batches on all three arms and Wasm. Changing
loaded to load failed. Names are compared as complete validated byte slices.
No claim about Sim follows from parsing its history tag.

The history-600k workload alternates ten optimized pairs after warmup.
[Raw samples](oracle/bench.txt) include elapsed nanoseconds and combined
process peak RSS. Neither parser allocates per call. The Rust caller already
has a valid str and K validates the byte loan on entry. The K ABI call and
validation are included. The first run cost 8.78–10.82 ms in K and
0.61–0.94 ms in Rust, peak RSS 2,129,920 bytes for the pair. The gap is
large and there is no shipping recommendation or integrated speed claim.

## Dependencies

Snapshots under vendor mirror game/{core,data,input,render-core,replay}.
Base 001 text comes via data. Only files listed in modules enter the join.
Reusing gd_utf8 and base_compare avoids local Unicode and ordering helpers.
The core snapshot lacks simulation and checkpoint operations. Render core
has the frozen schema. Replay has envelope and digest work, no live recorder.
No competing definition of any dependency record is maintained here.

## Reports

In a scratch workspace the test call observer invokes the unchanged rlib,
then serializes public fields separately from Display. 93 reports yielded
identical bytes, verdicts and counts, including preflight details, UTF-8
punctuation and the failed line appearing first. None of this proves the
simulation that produced those fields. The observer changes call sites
only when harvesting. Integration uses the untouched tests.

## Drive continuation and CLI

The resumable K owner validates pin ordering before enqueue ordering,
then requests a load, an input, one step, or a pin. The first pin only
admits its recorded input prefix. Compare 30 stock drives including the
two interface prefixes, history load and restart counts, invalid cursors
and skipped input. Eight CLI cases exercise the run alias, canonical words,
write and usage errors. The combined overlay passed 68 scenario and 19
playtest checks including input_click_owner_and_drive_parity. Generated
bindings live in a separate rlib so forbid(unsafe_code) remains intact.
The K continuation issues requests to a Rust Sim. The schema, load callback,
actual ticks, decoding, raw storage and Rust error text remain outside K.

## Visibility and feedback

The renderer fixture from why.rs is an extra harvesting test. It routes
real entity and instance owners into the public Rust function, then varies
layer, depth, equality, cover and clip. The K record selector needs no
allocation. It returns borrowed indices into the report, which the adapter
projects into enum fields. No Rust classification, geometry, equality
or sorting remains in that operation. The 98 percent boundary first failed
both native arms (7/9 batches passed, pilot=Ok(1) arm1=0 arm2=0 for both why
batches). Explicit f32 thresholds fixed promotion in C. See lane BLOCKERS.md.
The 64 classifications pass in all arms, including Wasm and integration.
The fixed join remains necessary for ScRect fields of type f32 and Wasm.

Feedback uses an append-only row log with an explicit count. A scan
per event builds a four-bit set, and ordered filtering preserves duplicates
in policy requirements. Seven cases cover both Rust unit fixtures and
saturation. This trades the original lookup for quadratic work on long
histories. Rust still interns generic keys, owns strings, supplies growth
and materializes results. Neither component was timed in isolation.

## Schedule minimization and sweeps

The K shrinker owns stable ordering (base 002 order), deletion granularity,
budget checks, candidate admission, earliest failure and hash retention.
It explicitly requests a fresh fork, input or step plus predicate. The
caller discards the continuation on a host failure and releases the child
before asking for another. Nine schedules compare every predicate tick,
hit count, returned hash, credit and surviving input order to Rust. Zero
credit still permits the first evaluation. Hitting the limit between
whole passes is distinct from exhaustion inside a pass. This is one game,
not an independent test of checkpoint isolation or allocation refusal.

The original jump fixtures yield 29 traces and four sorted sequences.
An original candidate index is the secondary order even when results
arrive worker first. The adapter still collects the samples and drives
the scoped Rust threads and game callbacks. No integrated timing claim.
The current K snapshot does not supply those calls.

## Scenario execution

The step word encodes press/release order, held duration, pointer,
axis and message submission, and checkpoint requests. The portable
planner consumes it with wrapping ticks and records each pin's input
prefix. The live runner consumes it with per-effect errors. Wait and
rollback use separate progress machines. For rollback, attempt the
speculative prefix, always request restoration, then compare both hashes
on every confirmed tick before draining output. Compare the delivered
sequence and require a second drain to be empty before publication.
The replay controller checks single consumption, divergence and the
unequal journal tail tick. The host still performs save/load, operates
the engines, returns equality for typed outbound values, retains saves
and constructs error details.

The Rust oracle exercises 48 step plans including u64 wrap. It also
compares bad schedules, wait deadlines, counted versus uncounted
budgets, absent and invalid views, safe areas, rounded pixel sizes and
the union of multiple placements. The 24 geometry cases use the actual
Marks, TwoMarks and RoundedMarks producers from acceptance.rs. Their
rectangles are fixture inputs, independent of the observed verdict.
The point scale and inset conversions deliberately round intermediate
f32 values. A one-based union loop failed Lean's cutpoint check. The
zero-based remainder loop verifies with no change to the rectangles.

For bindings, use the public validated Bindings::each projection.
The K selector discards axes and other players. Sorting and deduplication
operate on validated length-prefixed names. The comparison is quadratic
and the scratch output is bounded by the number of names. Names remain
owned by the Rust start. This avoids parsing another copy of the input
crate's canonical text grammar.

## Wasm and example

The standalone suite uses the actual wasm32 target. Cross-link tests
also compile the generated C with freestanding clang and llvm-ar because
the Wasm builder cannot emit a linkable object. Two runs share the same
unmodified JS check body under Node. The first uses the unchanged Rust
example, the second replaces its counter increment and encoded fixture
with K. Each run checks 1,000 pairs, a refused 0xffffffff-byte allocation,
and recovery. Both measured 1,245,184 bytes after the first and last pair.
The input buffer and release macro are still Rust. sc_example is a local
encoder for this exact unit-arguments, empty-input, two-pin fixture.
It does not replace the generic core Data codec. The counter oracle reads
both the original exported bytes and the actual Count resource before
and after a tick. The bindings, recipe and compiler output stay in scratch.

## Integration scope

The observer and adapter each get a separate private workspace. Neither
edits the reference. The adapter byte-compares every Rust integration test
and example with the original and checks the embedded test modules before
building. A separate wrapper around the unedited generated bindings records
the first K return in each test thread. All 59 integration cases and eight
unit cases reached K. The other scenario check is the compile-fail example.
Two of 19 passing playtest cases called K directly, the abandoned-input-log
case and input_click_owner_and_drive_parity. A hit can be a constructor,
a check or a report operation. It establishes replay, not full control of
that test's path. Keep source rows at rung 2 where the overlay leaves
substantial work to Rust. Whole-crate rung 3 remains open.

The minimum local substitutes are operation numbers and flat continuation
state for unavailable engine calls, byte frames for opaque owners and event
values, and the example's narrow encoder. No simulated world, copied
implementation of Game, or competing shared schema is claimed. Base 001
provides UTF-8 and lexical comparison through data, base 002 the stable
permutation. Rust supplies the scoped game callbacks, object storage,
collections and all engine work named in coverage.csv. The compiler's
integer-only record import cannot share ScRect, float arguments or a
Wasm module graph. The fixed order in modules remains the build contract.
