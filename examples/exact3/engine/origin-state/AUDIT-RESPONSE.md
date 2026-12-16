# Origin state audit response

The [runner](check.sh) builds the two native components, checks the
freestanding Wasm path, regenerates the vectors from the pinned Rust
tree and runs integration against a replacement in scratch. The
[commands and results](evidence.json) come from that runner. A clean archive of `8bbd384d38` with an empty target
directory passed all 170 three-engine tests, 170 Wasm cases and 145
integrated Rust tests. All 46 dedicated mutants returned a wrong result.
The monitored build exercised all 76 adapter entries and 147 named K
functions. The host was x86-64 Linux. macOS remains untested here.

## Second review

The independent review reproduced rung 2 for the six sources and
rung 3 for the Rust fixture. It stopped before the end of integration.
The subsequent results below are local reruns.

### G1. Integration and new inputs

The check uses the Update 7 compiler and requires a complete JSON test
entry with all selected tests on all three engines. The clean archive
run includes the adapter streams, two ignored model tests, negative
controls, growth, grammar, function coverage and forced collection.
The runner records the actual command, outcome and count in evidence.

The reviewer's scratch harness was unavailable. [The state
driver](oracle/state.rs) reconstructs the 82 cases from the report.
It compares 16 depth cases at 600 and 1,500 levels, 34 row sets across
windows and pages, 16 head transitions, 14 viewport heights and two
long sessions. It uses served opens for nonzero heads so the transitions
are exercised. Each long session commits at the maximum sequence and
tries another posted commit at zero. Stock output must match K both
normally and with collection forced. Depth checks assert the change and
diff counters before printing each case.

### G2. Landed root and ninth word

Before the new cases, M2 and M3 each passed all 25 native boundary tests.
[The roots contract](oracle/contracts.lsrk) starts empty, then makes
OS_LANDED the only reference to a head above a dead allocation. It
checks the compacted size and the new addresses of the head and its
operation. For kind 9 the test measures the span with the last word
empty, then follows a live override and its value through relocation.
The hand seeds `landedroot` and `stagewidth` must produce wrong answers
on all three engines. The same contract runs on Wasm. They returned
2 and 6 respectively. In separate dynamic integration runs with
collection forced, the first substitution caused a window refusal in
adapter_state and the second trapped during reclamation.

### G3. Exactly at the landed head

M6 also passed all 25 prior boundary tests. The new landed contract
presents heads just below, exactly at and just above sequence 2^32.
Only the latter two settle the request and write the pending and
failure slots. The equality case refuses the `landedequal` seed with
result 2. In the forced integration run, served_paging also rejected it
in a_reload_replaces_the_complete_load_only_at_its_final_page with
`the reload settled as None`.

### G4. Discarded results

[The test bindings](oracle/witness.py) can flip the completed validation
bit or replace a completed field result with the absent code. The
[adapter probes](oracle/adapter/audit.rs) require those changes to
reach the caller. A separate [negative build](oracle/integrate.py)
returns the stock Rust answers. On the two extra probes it also executes
the reviewer's discarded field call in Place::validate and a discarded
call of the correct binding in WallTime::field. Both must fail with
the method-specific ignored-answer diagnostic. The original two
skipped-call controls remain. The result probes cover these two
entries. The general counter on every entry establishes K execution.

### G5. Non-literal needle

The needle contract calls the actual vendored plan_collection_text
with a nonzero offset. It checks matching and mismatched first and
last bytes, both length differences and a needle sliced from the
haystack. It runs under the three native engines and Node Wasm.

### G6. Base provenance

The text bytes matched snapshot 007 already. The vendor path and join
now use 007. The runner compares the bytes to the newest published
snapshot and records its name.

### Additional direct-application defect

The earlier review also described applying a window after admission
refused a Boolean key. I reproduced one entering row where Rust counted
two. [The window diff](window.lsrk) now checks key parts before indexing
old rows or looking up incoming rows. The typed test covers Boolean,
unit and option keys. The unkeyed contract mixes a Boolean and a text
key and checks entering and leaving through an empty refresh. The
`unkeyed` mutation restores the original indexing condition. It returns
1 in the contract and counts a spurious leaving row in adapter_state.

### Further sampled faults

The [per-file record](mutation-results.tsv) separates the earlier
compiler from the three supplemental sweeps on Update 7. Of the 120
edits in answers, collector and window, 113 failed on the first run
of the native K tests. The seven survivors were in window. The
new parts and held_steps tests rejected all seven on replay with the
[recorded results](oracle/rechecks.tsv). These two checks also run in
the three-engine and Wasm suites.

## Prior review

### F1. Nested values

The new list input failed before the change. Stock Rust completed the
driver. The K-backed driver reported `Err(Trap)` at the owner call in
vm.rs. Each list held a scalar and the next list. The iterative walk
ran out of space for pending siblings at depth 256.

[heap.lsrk](heap.lsrk) now grows a local stack on demand. The portable
join changes only the persistent heap parameter. Native and Wasm both
keep the growable comparison stack. [The typed cases](oracle/state.rs)
refresh lists and options at depths 1, 254, 255, 256, 257 and 400 with
equal and changed leaves on windows and pages. The
[depth contract](oracle/contracts.lsrk) also drives the Set merge.
The host Value conversions still depend on the Rust call stack.

### F2 and A7. Checked successors

The committed guard already rejected rollover. The missing test allowed
a wrapping replacement. The typed driver now opens at each of u32::MAX,
u64::MAX minus one and u64::MAX, publishes, admits an edit and checks
the commit with the matching operation. The last case verifies the full
refusal and unchanged head. The K contract independently checks the
same boundary. The `wrapsuccessor` substitution in
[mutations.tsv](oracle/mutations.tsv) must produce a wrong result in all
three native test engines. The earlier M8 page case cannot reach an
increment past u64::MAX after the preceding order and equality checks.

### F3. Long-lived sessions

[collector.lsrk](collector.lsrk) copies the live graph with a forwarding
map. The initial declaration and site handles are pinned. The binding
rekeys surviving record mirrors and drops dead ones. The collection
threshold scales with live words. The collector tests include pending
Set fields, publication debt, a deleted compound key, shared rows and
the ability to append after relocation. The instrumented integration
pass forces collection on small sessions too.

With 256 rows and 1,000-byte titles, the Linux peak RSS for K before the
fix was 16,000, 135,788 and 535,056 KiB at 10, 100 and 400 refreshes.
Afterward both processes reported 11,648 KiB at each size. These
wait4 peaks include inherited pre-exec memory and can hide small
differences. The repeatable check compares counters and returned rows
and bounds live words and both identity maps independently of RSS.
Across 800 collections it measured at most 261,990 words and 256
entries in each identity map.
Temporary collection storage, replay input, outstanding work and the
largest live window still need space. Word offsets and lengths use u32. No 16 GiB exhaustion experiment was attempted.

### F4. Offline lock

[The integration lock](oracle/adapter/Cargo.lock) now uses siphasher
1.0.4 with the checksum in the Exact3 lock. Both manifests are built
offline and locked. Executable discovery uses Cargo messages.

### F5 and B1. Skipping K

[The integration generator](oracle/witness.py) wraps the current
adapter bodies, so replacing a body also wraps the replacement. The
check samples completed K binding calls on the current thread within
each invocation. Initialization and collection checks do not count.
The monitored run requires all entries to return through K and checks
that an immediate return carrying the same answer fails each witness.

A separate [negative build](oracle/bypass.rs) replaces Place::validate
and WallTime::field with their actual stock Rust bodies. Both must fail
with the method-specific skipped-call panic. A separate counter for
each named K function checks reachability. This guards against skipping
K. It cannot prove that a wrapper uses every returned byte.

### F6. Refusal quoting

[debug.lsrk](debug.lsrk) writes the prefix, quotes, short escapes,
lowercase hexadecimal escapes and unchanged UTF-8 bytes. The adapter
passes input and storage and returns the resulting string. The check
regenerates [the scalar ranges](debug_data.lsrk) from the pinned Rust
formatter over every Unicode scalar and compares them byte for byte.
K-only builds need no generator. Direct probes cover malformed UTF-8,
controls, combining characters, supplementary scalars and short buffers.

### F7. Grammar comparison

[The generator](oracle/grammar.rs) runs against stock Rust and against
the adapter. One million indexed trials each exercise agent_seed,
posix_locales, Place launch, validation and field lookup, WallTime
validation and field lookup, and reads_wall_clock. The runner compares
the entire output line, including refusal text, normalizing NaNs by
class and preserving signed zero. A discrepancy prints the first input
and both answers. The trial number reproduces it with either binary.

### Other reviewer mutations and shared code

A1 through A4 and A6 remain covered by the limits, validation and
state replays. A5 now has viewport 6096 with pitch 48 and neighboring
values, including the read limit. A8 has both signed zeros and a typed
capture starting at each zero. A9 has a direct positive-infinity
successor and a stamp refusal at that floor. Public projected window
validation normally rejects nonfinite order values first. The hand
seeds `viewport127`, `bothzero` and `nextinfinity` exercise these
guards. The four observed failures were limits result 57 (A5),
contract_answers result 10 (A7), limits result 59 (A8) and capture
result 105 (A9). The separate per-file campaign is recorded in
[mutation-results.tsv](mutation-results.tsv), with
[replay results](oracle/rechecks.tsv) and
[equivalence reasons](mutation-survivors.tsv).

Under compiler `91ed8193`, across 18 files, 533 of 580 changes were rejected on the first pass.
Two timed out. The new tests rejected 36 of the 45 survivors. The nine
remaining edits have individual equivalence arguments. The runner also
injects failed pushes in a disposable native build to exercise table,
collector and traversal failure paths.

The vendored base text module now matches snapshot 007 byte for byte.
The runner compares it with the newest published snapshot. The
[coverage rows](coverage.csv) identify remaining host services. The
[research notes](research.md) describe representation limits and
which suites ran.
