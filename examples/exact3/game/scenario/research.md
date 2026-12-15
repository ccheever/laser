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
