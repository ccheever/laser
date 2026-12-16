# Resident journal experiment

The first workload continues the session FNV-1a digest across 10,000
calls on the same 4,096 bytes. One untimed comparison warms both paths.
Seven pairs alternate first runner, compare final values and keep raw
nanoseconds. The input is a single stack array. Neither loop asks for
heap allocation. The Rust function is copied verbatim from session/src/lib.rs
in scratch and optimized at level 3. K uses the generated Rust binding
and a release archive. Timings include this boundary. The measurement
excludes formatting, journal storage and engine work. It cannot establish
end-to-end parity.

The resident uses the FNV routine from base snapshot 007 and supplies
the session-specific zero seed rule. The mount constructor reserves a
nonzero key-vector handle even for an empty vector. An unrepresentable
ordinal or use returns an absent row. The adapter checks that result
before publishing the Rust key. Rust retains its strings.

## Books and presentation

The Rust harness reuses reissue with eight and 64 requests. It renames
opaque generations to distinct small numbers and records archive hits,
errors and lookup counts. K tests cover the verdict and whether a holder
comparison and an archive lookup are required. Rust's unmodified counters
continue to check actual lookup multiplicity in the integrated run.
A separate hostless fixture captures full presentation text, missed
conditions and how many between-turn operations were recorded.

K keeps releases sorted by ticket. It reserves queue and release rows
before inserting either. Removal of an outstanding ticket leaves its
release available to history. The test driver forces a one-row drain to
check retry order and saved-call transfer. These are K-owned transitions
over lent row storage. The integrated Rust Books still supplies typed
capabilities and the actual collections to history and selection.
The archived holder search remains with the archive provider. The
standalone build imports the unchanged waits condition file, adding its
base_validate import in scratch. The session build resolves waits in the
joined graph. Number, text, fields and checksum come from base 007.

The initial scene replay attempted a row slice window, which K rejected.
Passing the two live lengths separately also made it possible to test
out-of-range prefixes and refusal before the first store.

## Checkpoint search

The actor keeps a physical turn count and a distinct count of movements.
The between-turn fold consumes length-delimited canonical Debug images
and skips resets. A search continuation enumerates possible prefixes,
including all equal moved counts in chronological order and the latest
presentation first. Selection checks each offered prefix in its own
history. Rust still supplies Debug encoding and typed selection history.
The current adapter builds dense rows and a byte tape per checkpoint.
No timing comparison of that allocation-heavy projection is available.

## Replay and query boundaries

A rejected rebuild that wrote both files asks for the old design and
then the old source. A failed second initial write leaves the first
write visible. The order matters to the two-file audit in state_tests.
After a successful rebuild, reads instead refresh the preimages.
The adapter executes the operations requested by K. Typed edit staging
and the actual engine replay still depend on the original owners.

A pending call that was already dispatched can acquire a saved reply
on rewind. Returning the normal dispatch action for this case initially
passed because both actions published the same payload. The extra test
observes the action before draining the row. The other replay tests
cover stale generations, empty prefixes, overlapping stamps, a
non-call reply, missing files and partial output credit. The projected
actor does not measure memory for the caller's tables or enforce the
lifetime of an external handle.

For Until::Settled the Rust harness uses a real reissued request,
checks it before delivery and after answering it, and also probes zero
and the largest ticket. K owns the exact diagnostic and capacity
refusal. The numeric style selector accepts Rust's optional plus sign
and falls back to the original test id on overflow. Digits, parsing
and UTF-8 validation use snapshot 007. The standalone adapter includes
the session API checkpoint provider unchanged from api/checkpoint.lsrk.
Raw identifier parsing belongs to that provider. The linked group
interface consumes a parsed count.

## Measurements and limits

The last seven paired samples in bench.json had median times of
157,902,209 ns Rust and 129,774,333 ns K for 10,000 digests. Both
produced 6498737743360762661 in each pair. These samples varied widely
on the shared machine. The memory baseline covers 4,096 input bytes
and zero heap bytes per operation by inspection of the two loops.
It does not measure RSS, the allocator inside the session engine or the
cost of the adapter's temporary byte tapes.

There are 131 frozen Rust vectors and 30 private or refusal tests.
All 161 passed native O3, ASan and UBSan, Pilot and wasm32. The native
and wasm graphs each had 85 approved sites and 99 residual runtime
checks. All 40 hand-seeded mutations failed during wasm execution.
All 28 binding bypasses failed in the probe driver. These probes check
individual linked calls. They do not establish that every test in the
Rust suite traversed each binding. The automatic sweeps over the eight
files rejected 316 of 319 mutations. Three equivalent survivors are
explained in mutation-survivors.tsv. The independent joined build
checked all 49 shared records and verified the eight groups with 3,466
approved sites and 2,357 residual checks on each target.

## Comparison against the pin

A clean sequential comparison had 427 passes, 16 failures and 76
ignored in exact-session on both sides, with identical failure names.
Both dependent runs had 14 passes. The assigned cases had 45 passes,
one fixture mismatch and one ignored Chromium case on each side.
Forcing the latter separately confirmed the missing playwright-core
module in both builds. The stock fixture failure is a change in the
actual verification advice. The output now also suggests bounding
the state slot. No diagnostic files or test expectations were changed.

An earlier simultaneous oracle harvest in a second source tree caused
Cargo documentation tests to lose local crate artifacts. That run
was discarded. The final proof stage restored the extra test file
before the two integration runs. Both suites used a single scratch
workspace and Cargo target in sequence. All diagnostics for the
unfiltered failures are in evidence.json. The private K tests still
cannot establish that the full sequence of engine effects, typed
payload equality, selection queries or cleanup is correct. This is why
coverage.csv gives the source build credit only.
