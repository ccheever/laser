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
over lent row storage. In the linked actor K now also owns the live
ticket sets, both map indices and the cancellation and ask queues.
The host keeps typed values indexed by K slots for history and selection.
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

## Persistent ticket storage and mount keys

Membership, sorted rank and payload slot serve different purposes. Ticket zero and the largest u64 are
valid. A positive slot identifies a Rust payload with a destructor.
The first index sorted a flat array. Removing the smallest ticket
shifted every remaining row. The audit measured 31.4 seconds on
80,000 descending inserts followed by removal of the lowest half.

The new index is a compressed binary trie. Branch masks decrease
strictly from the most significant differing bit. Search visits at
most 64 branches. A second traversal splices in one new split or
collapses the removed leaf's parent. Each ancestor has a leaf count
for selection by rank. No operation shifts later rows. Retaining a
subset first checks the sorted keep loan, then collects victim slots
and erases them in reverse order. The host sees ascending ticket order
and the next insertion reuses the first victim's slot.

One 40-byte arena row provides storage for an independent branch
and a leaf. The unused branch links a freed slot back into the free
list. The ticket at the same offset may still be live. The arena and
Rust value vector stay at their peak capacity until clear or drop.
A full 64-split path, a single remaining key and refill after emptying
are exercised on every test backend. The 80,000-ticket benchmark
took 6.063 ms in K and 1.733 ms in Rust on this Mac. At 20,000 the
times were 1.363 and 0.421 ms. These are single pairs on a shared
machine. The audit ran on another machine.

The mount bridge originally gave K Rust-computed key ranks. Equal
addresses now require K to compare every UTF-8 component in sequence,
including empty strings. The heap holds one index per input row. After
sorting, one pass merges duplicate groups on either side of the cut.
Reversing equal children or swapping equal parents can change which
duplicate gets copied. Both produce the same public ordered keys.
An empty vector, a vector with one empty string and two components
whose concatenation matches a single key are distinct cases.

The adapter still packs UTF-8, component offsets and row indices in
u32-sized loans. A scene whose total packed tape exceeds the ABI limit
can fail conversion even if the Rust collection fits. K guards the
index and arena limits. The host still assumes allocation succeeds.
These limits and the remaining typed values rule out full ownership.

## Measurements and limits

The last seven paired samples in bench.json had median times of
41,796,791 ns Rust and 41,818,042 ns K for 10,000 digests. Both
produced 6498737743360762661 in each pair. These samples varied widely
on the shared machine. The memory baseline covers 4,096 input bytes
and zero heap bytes per operation by inspection of the two loops.
It does not measure RSS, the allocator inside the session engine or the
cost of the adapter's temporary byte tapes.

The post-audit harvest adds ten authorization cases to the original
131 vectors. All 180 cases passed on native O3, ASan and UBSan, Pilot
and wasm32. Both targets had 158 approved sites and 167 residual checks.
The 11-group join passed 183 cases and all 49 shared record round trips,
with 4,227 approved sites and 2,857 residual checks per target.

The generator compares a million iterations on the native binding.
It extracts digest, parse_checkpoint, the numeric selector expression
and the mount types and set differences from the pinned source. The
ticket trace compares with a Rust BTreeSet, BTreeMap and FIFO. Other
projected decisions use Rust predicates derived from state.rs. They
are weaker evidence than invoking the entire engine. The trace
includes malformed UTF-8, all 256 single bytes, a 1 MiB loan and
three million viewport comparisons. Each float axis gets signed
zeros, both infinities, a NaN, positive and negative subnormals and
random bit patterns. The result is a boolean.

The original 55 targeted faults and the auditor's reordered holder
checks fail their paired wasm and native Cargo cases. Of 399 automatic
mutations, 391 were refused. The eight equivalent comparisons are
listed in mutation-survivors.tsv. Only auth and tickets were swept
again. The manifest records the assembled inputs and each result's
compiler pin. The remaining files retain the recorded sweeps under
the coordinator's unchanged-file rule.

## Comparison against the pin

The linked and stock runs matched all 47 assigned outcomes. In each
run the package passed 427 tests, failed 16 and ignored 76. The real
dependent passed all 14. A fresh process for each of the 38 cases in
the three replayed files showed between three and 23 distinct K calls
by name. All reached a journal advance, checkpoint, holder decision
or file validation. The two reviewed paths also failed original tests
when their answers were changed after K returned. The presentation
test saw revision zero. A changed lookup produced UnknownCapability
where the authorization test expected StaleGeneration.

The unfiltered controls, per-case traces, Cargo result changes and
supplementary checks are recorded separately in evidence.json.
AUDIT-RESPONSE.md explains exactly what each experiment exercises.
Matching stock failures cannot establish a green integration suite.
The actor still depends on Rust engine effects, payload equality and
the private typed history. Full State ownership remains unproved.
