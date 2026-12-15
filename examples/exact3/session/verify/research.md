# Session verification experiment

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Interop, Verification
**Author:** Codex
**Date:** 2026-12-15

Local companion to LLP 0042. The lane permits no reviewers or remote commands.
Astra 6.3, Fable and Neon have open seats.

## Canonical projection

The primary section workload is appending a present 33-byte provider key and
hashing a 4096-byte core, 4096 projections per batch. Include input allocation,
adapter and output disposal on both sides. Compare optimized shipping Rust
with release K, alternating order after warmup for 21 pairs. A second Rust run
estimates noise. Report the median paired percentage change and a distribution
free interval from order statistics 6 and 16. Keep Rust on any unresolved
result and until a full walk also clears the performance gate.

[observed] The initial median time difference was +53.9% on this shared
machine (interval +34.0 to +69.8%). The repeated Rust control moved −2.0%.
This is section evidence only. Both sides start with a 4096-byte vector and
grow to a capacity of 8192 for 4138 useful bytes. K initializes the entire
suffix loan and uses stack storage in the shared digest. Rust may select
hardware SHA instructions. Neither CPU dispatch nor an isolated adapter cost
has been established. Measure them before attributing the difference.

[observed] A mutation writing seven length bytes survived zero-filled loans.
Initializing the loan with a nonzero sentinel before copying the core made
the missing high byte visible. All 44 projection mutations were then refused
(oracle/canonical.tsv). K needs an explicit width conversion for the
little-endian shifts. No syntax change is warranted for that conversion.

## Comparing the index and scanner

Use the same pairing rule for a projection followed immediately by index
lookup (128 states, 64 unique, 128 fresh indexes per batch), and a scan of
128 repeated cfg-test and public static pairs, 256 scans per batch. Measure
live output capacity and inline state sizes separately. The projection and
index comparison includes the K adapter on every call. It still excludes
building and driving an engine, so it cannot establish parity for the walk.

[observed] The scene checkpoint (bbb881421) gave the following
paired differences. Positive values mean K took longer. Each control
compares two Rust times from the same triplet.

| Work | Median | Interval | Control |
|---|---:|---:|---:|
| Projection | +50.0% | +37.8 to +70.9% | −0.1% |
| Projection and index | +30.3% | +4.8 to +50.1% | +0.7% |
| Source scan | +186.9% | +159.5 to +240.2% | +6.1% |

[observed] Both projections kept 8192 bytes of capacity. The index itself
occupied 40 bytes inline in Rust, 144 in the adapter. The adapter also
reserved 9728 bytes of row storage and 32768 bytes of retained payload.
The shipping BTreeMap's internal node allocations were not measured.
The scanner retries with a larger loan when it finds more than eight
declarations. That gives the scanner two passes on this input in addition
to UTF-8 validation and per-line Unicode trimming. The Rust input is
already a string. Try a single-pass cursor and a validated ASCII fast path
in the optimization pass. No language change is needed to test these.

[observed] K stores stable indices, rehashes in reverse insertion order and
requests a loan of each candidate for full digest and byte equality. A
mutation could replace a bucket head while inserting a second row and
still pass a test that rebuilt the table immediately afterward. The revised
test checks links before rehash and replays lookups against the original
Rust index. A separate trial could keep a packed arena for small states
and fall back to loans when the aggregate exceeds the portable slice range.
That is a representation choice, with no compiler change proposed.

## Hostless checks

Use the two scene fixtures from the D5b test. The primary workloads are
1024 complete pointer reports over the clean snapshot and 1024 over the
occluded snapshot. Include the snapshot queries, hit tests, result vectors
and drops. Use the same paired timing rule and versions as the projection.
The snapshots are constructed before timing. Record inline report sizes,
vector capacity and job bytes. Production adoption also needs the walk.

[observed] At the scene checkpoint the clean run took 31.6% longer in K (29.2 to 33.3%,
control −0.1%). The occluded run took 19.7% longer (7.3 to 24.2%,
control −0.2%). Inline reports were 48 bytes on each side. Both allocated
zero output slots on clean and four control slots and five hit slots on
occluded. The K job uses another 72 bytes. The compiled dependency code
is shared by the two arms and is in the Cargo development profile. This
comparison isolates changes to the optimized verifier on those inputs.
It cannot predict optimized whole-engine costs.

[proposal] Batch immutable snapshot metadata for a paint pass while
preserving the order and short circuit of offset calls. Compare the extra
memory traffic against the current per-request ABI. The paint-order loan
and integer parent indices already express this in K. A language extension
would need stronger evidence. The ad hoc local helpers are vfy_same for
exact byte equality, vfy_copy for bounded diagnostic output and the static
source scanner. No dependency source was regenerated from Rust.

## Failure views

The local vfy_guard recognizes the entire accepted instruction pair
directly. The K plan checkout supplies a general reader but no equivalent
whole-pair predicate. The oracle checks it against the pinned general
decoder including extra bytes, truncation, wrong index, high bits and
the wrong target family. The adapter still obtains resolved nodes and
aliases from contract. Schema and engine implementations retain their own
state and are separate dependencies. The position in an iterator never
has to cross the ABI as a stored loan.

The witness comparison looks up the tail and head 1024 times each on
the same compiled pagination example. The tail has a witness. The head
does not. Run the Rust private module at -O and K at release settings.
Both sides use the same dependency builds. The first comparison showed
a 4.9% reduction on tail (3.8 to 6.7%, control −0.8%) and an unresolved
head difference of −3.5% (−4.8 to +2.2%, control +1.3%). Both targets
occupy 16 bytes and both reserve four bytes for the returned tail ID,
zero for the head. Measure allocations inside UseViews and time the
integrated failure replay before drawing a conclusion. Inlining the
six-byte recognition into the Rust comparison is a useful control to
separate algorithm choice from language costs. No syntax change proposed.

## Panic restoration

The seeded engine delegates ordinary traits directly to CoreEngine. Its
two checked exits request the turns, then the last detail, then a loan for
the panic string if needed. The current ABI needs two substring scans for
a panic to get exact storage without allocating on the ordinary path. A
single pass could return the prefix and a reason offset as a formatting
job. The K language supports that representation today. A short output
returns its required size without a partial write.

[observed] The routed fixture produced two panics in six launches including
replay. The payloads agreed byte for byte. For timing, compile the fixture
once, then start 16 engines, open the route and post the selected press
per batch with the logging hook disabled on both arms. Catch and check
the payload. Each engine holder occupies 5040 bytes. K needs eight bytes
for the ordinal or required length, and one 161-byte temporary message
before raising the host panic. The host's panic allocation is additional.
These measurements exclude stack unwinding metadata and peak heap use.

The first nine-workload run is in bench.json. The table reports percentage
changes in elapsed time, followed by the same Rust control comparison.
The original shipping private modules and their K adapters both use the
same optimized rustc settings for this harness. Full release linkage and
integrated allocation costs remain open.

| Work | Median | Interval | Control |
|---|---:|---:|---:|
| Projection | +41.4 | +37.2 to +53.1 | −0.4 |
| Projection and index | +42.0 | +30.5 to +47.5 | −0.7 |
| Source scan | +192.2 | +180.2 to +196.7 | −0.6 |
| Clean pointer | +35.9 | +35.5 to +37.1 | −0.4 |
| Occluded pointer | +21.2 | +20.0 to +21.6 | −0.2 |
| Tail | −4.3 | −6.3 to −2.9 | −0.8 |
| Head | −4.0 | −5.3 to +2.2 | −0.5 |
| Restored panic | +2.2 | −5.8 to +7.1 | +0.1 |
| Ordinary event | −3.6 | −11.6 to +5.8 | +1.2 |

## Journal and child process

A borrowed line cursor and ten u64 slots suffice to parse the record.
Rust supplies handles for processes and files. K advances on each result
without repeating prior effects. The current journal keeps all duplicate
paths with an ordinal search from the end. A file with many updates to
one path retains more memory than the original map. Compare an index and
one retained value per path in the optimization pass.

[observed] The parser agreed on one million generated lines including
signed and overflowing unsigned keys. An independent million generated
panic logs agreed with the private Rust extractor. A first test trapped on
a prefix comparison longer than its haystack. The corrected recognizer
checks remaining bytes before each eq_at. A mutation consumed an extra
empty line after the last LF. Final trimming hid the difference. Test the
private length before trimming as well as the public message.

Time 128 opens and reads of 64 records with two lookups per read. Both
implementations use the same warm 1998-byte file. The journal holder is
56 bytes on each side. K also uses an 80-byte row loan. Map nodes, string
capacities and resident memory remain unmeasured. A first run reduced
time by 22.5% (5.6 to 30.9%, control −2.6%). No claim covers longer files
or the process round trip. The Debug helper is vendored unchanged from
kernel/style. Its dependencies are selected by whole function without
translating identifiers or constants. No new language feature is needed.

The first adapter still chose whether to read and open an environment
journal. A separate K transition table now requests those effects,
selects the empty fallback on a failed UTF-8 read and consumes best-effort
write errors. Added actual missing-path, directory, invalid UTF-8 and
malformed-key cases to the oracle. Counterexamples for the earlier
unguarded ready-line trim now include a whitespace-only response.

## Observed state keys

[observed] Compared 512 generated write/work sets, including order,
ticket independence, duplicate slots, non-ASCII, embedded zeroes and absent
providers. The image writer agreed on 8192 sets of raw f32 words including
signed zero, infinity and NaN. The key ordering test now also checks that
a row cannot be less than itself. Insertion visits unequal ordinals only,
so the first mutation of this strict relation escaped the public tests.

For 64 complete reads of the image-routes snapshot with a repeated write,
the first paired median was +3.6% (+3.2 to +4.4%, control −0.5%). Each
Observed value is 136 bytes. The two writes use 8 useful payload bytes,
40 bytes of cuts and 8 bytes of order indices before capacity slack.
The original BTreeMap nodes and the allocation cost of formatting each
line separately remain unmeasured. Use one growing destination across
fields and compare large reversed batches before replacing insertion
sort. Current K supports this with indexed loans and a retry count.

## World and carrier

Compared the original module on 128 calls, three process replies including
a stale key before each matched reply, and eight settlement batches. The
local process protocol uses the external Carrier crate on both sides.
Its serde work is outside this module. The K step handles cancelled,
held, exhausted and stale-result paths. Real timeouts use synthetic
completions, so the check does not wait 30 seconds.

[observed] With 64 fresh worlds and 256 calls per world to 32 fixed
source/argument pairs, the median K difference was +71.9% (70.6 to 77.7%,
control −0.2%). The world itself is 40 bytes on each side and holds
192 payload bytes of keys before the container and the retained replies.
The K search currently visits retained entries in insertion order. A
hash-directed list of candidates with exact byte comparison is a plausible
improvement. Measure hit and miss distributions, then test at walk scale.
Target lookup now uses K-owned slots. Rust materializes the public
collections at the API boundary. Benchmark the retained slots in the
whole walk before considering adoption.

## Symmetry

[observed] The reference agreed on 512 orbit states including non-finite
values, repeated identifiers across entities and nested options. The
analysis agreed on 29 apps, four test declarations under four combinations
of flags and a typed call example. A nonzero last byte in the output
loan exposed a previously unobserved omitted write. Added a relative
two-segment URL to distinguish counting from the second byte. Both
mutation samples now reject every change.

[observed] In 21 pairs of 512 canonicalizations on the 32-ID workload,
the median difference was +42.5% (38.4 to 53.2%). The Rust output had
960 bytes of capacity, the K output 908. K also used 512 bytes of input
capacity, 1536 bytes of row capacity and 376 bytes for the ordinal table.
The linear lookup can make a state quadratic. Compare a byte-key index
with collision checking on larger states before changing the layout.
The adapter cost is included. There is no integrated parity claim.

## Replay

[observed] Compared step results and JSON quoting on a million generated
strings including controls and multi-byte scalars. The live comparison
checks the checkpoint, input list and key at apps/notes, a refused read
and a final input which does not close the session. Compile the reference
crate inside scratch to keep its private module paths and traits intact.
The probe includes only the adapter it is testing.

[observed] For 2048 conversions of 60 steps per pair, the median time
difference was −20.7% (−32.4 to −18.2%, control −0.5%). Output string
capacity was 6780 bytes against 630. The adapter currently lends enough
space for the worst JSON expansion. A short initial buffer followed by
retry on expansion could reduce retained capacity. The drive job uses
16 bytes plus host session handles. This measures no session startup
or integrated verification cost.

## Failure probes

[observed] For 16 checks per measurement on a single release the
app-call median difference was −3.1% (−21.9 to 26.5%, Rust control
−12.4%). For HTTP it was −5.8% (−18.0 to 22.0%, control −8.1%).
Neither establishes parity. Both paths include a new engine per fork.
The inline checks were 72 bytes on both sides for calls and 152 for
HTTP. K borrows a further 48 and 40 bytes for counters respectively.
Compare long schedules separately. Folding typed engine replies into
one buffer per batch might reduce the number of ABI crossings without
allowing a probe to read the following input before its own settlement.

## Failure witnesses

[observed] The five failures produced identical replayed witnesses and
contracts. Both implementations refused a changed base key in every case.
A microbenchmark of 32768 detail strings per pair gave a median −24.1%
(−28.3 to −20.9%, control +0.3%). Output capacity was 199 bytes for K
and 68 for Rust. Both candidate values used 232 inline bytes. The
measurement excludes parsing, sessions and witness admission. Keep the
Rust path and measure those costs before drawing conclusions.

## Authored requests

[observed] The CLI option-like text fixture returned the same false claim.
Host restrictions and insufficient depth or budget gave the same unknown
claims. The private oracle compares the serialized evidence after removing
the elapsed clock reading, which differs between consecutive sessions.
The issued-request comparison includes one million deterministic byte
strings. The JSON matcher is the session checks port, including its
32-bit tape limits. The verifier retains the canonical body packet and
does not reconstitute a Rust JSON tree. The first mutation sweep found
that corrupting the invalid-byte branch could leave the cursor unchanged.
Bound both loops by the number of input or output bytes.

A second sweep let a greater-than-or-equal check survive at the
destination boundary. With a final ASCII space the output length must
shrink even on an exact fit. Added that case. The repeated 40-fault
sample had no survivors or timeouts.

### Request schedules and results

The combined build accepted 717 K tests on each of the three native
test arms and in Wasm. It rejected 88 entry bypasses and all 844 sampled
mutations. All 35 active unit tests passed. Running the same unit binary
again with --ignored passed the hourly retired-call probe. Six verifier
and one dependent failure recur on the unmodified Rust workspace.

The 21 paired samples gave these percentage changes in elapsed time.
Each row includes its interval and the Rust control median. Inline
result storage was 328 bytes on each side with a 48-byte K job. Call
ordering used 144 bytes in Rust, 176 with K and an 80-byte job.
Authored output had 24 and 54 bytes of capacity and a 40-byte job.

- results +9.6% [-8.9, +27.5], control +15.7%.
- call_ordering +3.8% [-19.6, +42.8], control -3.0%.
- authored +59.6% [+57.3, +62.5], control -0.1%.

## Properties, facts and resident verification

[observed] The property corpus compares one million generated writes
against the private Rust parser, including paired and lone surrogate
escapes, exponent overflow, negative zero, malformed escapes and trailing
bytes. The comparison checks NaNs by class. The application cases pass a
parsed component and its sidecar through both evaluators. They exercise
a holding invariant, a false invariant, a state change with old values,
a write restriction and an incomplete expression. The certificate and
loader remain supplied by the respective external Contract crates.

The first fact sweep let a five-word minimum change to six and let an
invalid termination opcode resolve to a claim. Exact-length and invalid
operation tests killed both. The resident diagnosis had the same fault
class at its last text operation. The second sweep killed that mutation.
The served receipt comparison includes both refusal kinds, clean, failed
and incomplete receipts, false and unknown properties, and a replay with
an attached source. The dependency exposes its private fields as a
sequence of events. K tracks the container frames, object keys and value
slots. Rust materializes the public return type and invokes the API's
Display implementation. The input is a typed receipt, whose schema has
bounded nesting. The visitor accepts only the field kinds in that schema.

## URL projection and traversal

[observed] One million generated strings exercised all three URL readers.
The suite checks Rust's optional plus on a list index, rejects overflow
above u64::MAX, preserves empty dotted fields, and distinguishes literal
segments from path parameters. A second million patterns checks segment
counts and substitution at the verifier entry. A malformed or missing
route remains a result. The fixture compares changes in selected tab,
a missing ancestor, an undeclared top visit, query and path values and
an empty stack.

The walk retains the public state vector and the actual engine handles
in Rust. K's head index advances only after the final offer for the
current state. The job holds 96 bytes. K inserts four-word time keys
in sorted order. The binary search is logarithmic but each insertion
can move the entire suffix. The stock tree has different insertion and
allocation costs. A representative high-budget comparison must include
descending keys before considering this representation for adoption.

The private probe compares fifteen combinations across path, key and
exact-state merging, including duplicate roots. Four exact-state inputs
panic on the unmodified implementation. The exact index can remember
the next state ordinal before the budget check declines to append the
state. A later merge then reads beyond the admitted vector. Both sides
reported the same length and index, at budgets 0, 4 and twice at 8.
The probe compares the payload and identifies mismatched returns or
unwinds. The integration check leaves the stock tests unchanged.

## Verifier entry

[observed] The entry probe compares complete public receipts or typed
refusals from a routed app, a missing-fact fault, a termination fixture
and a missing app. A separate binary links the optimized shipping crate
and the verifier overlay. Both use the same engine and dependency builds.
The integrated workloads use depth 2 and budget 8. For each sample the
timer stops when verify returns. Receipt serialization and equality run
after timing. Only elapsed_ms in walk evidence is discarded. The inputs
cover a one-state app and a routed app, without an external carrier.
They cannot establish parity for failure-heavy, stateful or deep walks.
The final column of every sample is a second stock measurement. The
interval uses order statistics 6 and 16 of the 21 paired percentage
changes. No cross-machine or independence assumption is established.

The initial bound-formatting sweep missed two faults in decimal digit
selection. Direct K tests now cover fractions, exponents, negative zero,
infinity and NaN. All 40 samples in the rerun were refused. Earlier
differential attempts failed when a mutation report was absent and
when six ABI entry points were missing from the bypass list. The
combined check rejects missing reports, changed source lines and
differences between the compiled exports and the tested entry names.
The bypass build also prints a marker before returning the default
value, so an unrelated failure before that call cannot pass its test.

### Combined time and memory baseline

The table reports the median paired change in time (K with adapter
relative to optimized stock Rust) in percent. Positive values cost
more. See [bench.json](bench.json) for the raw pairs and storage
measurements. The control repeats Rust after the pair.

| Workload | Median | Interval | Control |
|---|---:|---:|---:|
| Canonical projection | +44.0% | +34.9% to +57.4% | -0.2% |
| Index with projection | +32.4% | +25.4% to +44.8% | +0.2% |
| Source scan | +187.4% | +174.4% to +229.8% | -0.2% |
| Orbit canonicalization | +49.9% | +24.1% to +71.7% | +0.0% |
| Clean pointer | +34.1% | +24.1% to +59.8% | -0.3% |
| Occluded pointer | +20.2% | +19.0% to +20.6% | +0.0% |
| Tail target | -3.8% | -8.4% to -3.3% | -0.6% |
| Head target | -5.6% | -9.9% to +12.1% | -1.2% |
| Restored panic | -0.4% | -5.4% to +3.6% | +0.3% |
| Ordinary event | -0.4% | -7.6% to +3.3% | -1.1% |
| Journal | -16.7% | -44.2% to -7.1% | -4.1% |
| World | +73.9% | +58.6% to +89.6% | +1.9% |
| Key | +3.0% | -13.0% to +4.2% | -0.4% |
| Call failures | -5.9% | -15.2% to +4.3% | -5.1% |
| Root substitution | -56.4% | -58.7% to -51.7% | -4.7% |
| Timer formatting | +175.0% | +150.4% to +198.3% | +0.1% |
| Parameter discovery | -33.0% | -39.1% to -27.2% | +2.6% |
| Resident receipt | +24.7% | +16.1% to +46.8% | -4.8% |
| Joined paths | +83.5% | +81.7% to +87.7% | -1.7% |
| Written values | +102.7% | +93.4% to +127.0% | -0.2% |
| Results | +0.9% | -2.9% to +10.1% | -0.7% |
| Call ordering | +0.8% | -13.9% to +11.5% | +3.7% |
| Authored HTTP body | +52.0% | +45.1% to +56.6% | +2.2% |
| Failure replay | -31.8% | -36.0% to -25.7% | -0.5% |
| Request checks | -3.1% | -13.6% to +4.3% | -3.1% |
| Session steps | -5.2% | -37.1% to +38.6% | -23.9% |
| Hello verification | -22.1% | -33.7% to +7.5% | -7.7% |
| Routed verification | -27.1% | -38.4% to +13.4% | +8.3% |

The update 6 run used compiler 335a4d45. Each of 28 workloads has
21 pairs and a repeat Rust measurement. The intervals use the sixth
and sixteenth ordered percentage changes. Separate processes ran
both apps once apiece. Peak resident size was 45,514,752 bytes for
stock Rust and 45,219,840 for the adapted build. These high-water
marks include shared dependencies and the executable. One RSS pair
cannot establish a memory advantage.

The Hello and routed medians favored K. Both intervals include a
regression and the repeat controls moved in opposite directions.
Neither workload establishes parity. Source scanning, canonical
projection, world, property parsing, timer formatting and path
joining all took longer with K. The scanner now also widens the
small-source result offsets for the common interface. The inline
index size was 168 bytes against 40 bytes for stock Rust. The K
index buffers used 9,728 bytes, plus retained payload capacity of
32,768 bytes. Keep Rust in production.

The largest avoidable output reservations observed in these sections
were 512 bytes for a 16-byte Rust clock string capacity, and 1,068 bytes
for a 52-byte joined path capacity. The property probe uses an 8-byte
scalar loan. The resident receipt uses 96 bytes for nesting metadata.
The route scanner returned vectors with capacity four on each side.
The root result had 54 bytes of capacity with K and 11 in Rust.

## Language and ownership follow-up

Two draft sub-RFCs cover [bounded prefix queries](prefix.rfc.md) and
[retained exact-state rows](retained-rows.rfc.md). Neither is a compiler
dependency for this experiment. The prefix query has a library spelling.
The row experiment needs a comparison with the current host loans before
an ABI extension can be justified. Update 6 handles shared numeric records, cross-file edits and
borrowed arenas inside one invocation. The exact-state store here
must retain variable-length bytes across calls from the host. Named
K function parameters cannot stand in for a captured engine or a
stateful host provider. We keep the loan protocol and retain the
host handles. The compiler update does not resolve these lifetimes.

The adapter is larger than the Rust source being replaced. It traverses
typed dependency data, packages events and report objects, retains paths
and engine handles and drives requests synchronously. This leaves real
Rust execution and allocation costs in every integrated sample. Detecting
a skipped export establishes that the differential tests observe that
call. It cannot prove the adapter has no remaining policy, establish
complete branch coverage or substitute for independent ownership review.

## The regular integration failures

[Stock observations](oracle/stock.json) cover the unmodified verifier
and the failing dependent fixture. Run Cargo offline and locked with
`test --no-fail-fast -p exact-session-verify` and with
`test -p exact-cli --test fixtures -- --exact every_cli_id_is_produced_by_its_fixture`
in the reference workspace. Build the debug exact binaries first. The
counts on stock Rust include all regular verifier targets. The original dependent control covered the one failing fixture.
The new check also reruns the macOS table filter in the stock tree.
All nine stock names passed in both builds on macOS 27.2.1. This
does not resolve the three extra failures on the audit host.

* Notes returns nine held and one unknown. Two expectations still use
  eight held and two unknown. The save case expects a newline
  immediately after the action name. The app now has a colon there.
  The old save guard used word operators where the app uses symbols.
* The closed-static inventory assigns ACCOUNT_SOURCES to origin_hooks.rs.
  The definition is now in core-link/src/development.rs at line 14.
* The property measurement reaches the retired boolean operator
  `or` before it can drive the remaining certifier inputs.
* The CLI diagnostic for push.evolution-refused says “compatibility
  check”. Its fixture expects “persisted-state compatibility check”.

Keep both the expectations and production behavior intact in the lane.
Rung 3 requires both complete suites to pass, including those cases.

## Separate integrated allocation trial

[Observed profile and pairs](oracle/loans.json). The four instrumented
writers requested 218,841 bytes to return 14,360 bytes in 416 calls.
These numbers sum requested vector lengths over time. They exclude
allocator rounding and give no estimate of simultaneously live storage.

| Writer | Calls | Requested bytes | Written bytes | Trial first loan | Retries |
|---|---:|---:|---:|---:|---:|
| Entry | 14 | 4,900 | 598 | 128 | 0 |
| Walk | 58 | 29,804 | 746 | 64 | 0 |
| URL | 223 | 70,012 | 3,357 | 64 | 12 |
| Fact | 121 | 114,125 | 9,659 | 256 | 8 |

The trial rounded the observed 90th percentile for each writer up to
a power of two. A short buffer triggered a new allocation and a second
call with the required capacity. Applying that rule to the observed
sizes predicts 54,840 requested bytes including the retries, a 74.9%
reduction. The separate timed build used those sizes without profiling
prints. Both normalized receipts matched optimized stock Rust in each
of 21 pairs per workload.

| Workload | Median | Interval | Control |
|---|---:|---:|---:|
| Hello verification | −1.8% | −34.3% to +23.3% | +9.6% |
| Routed verification | +6.8% | −7.1% to +26.7% | −3.5% |

Peak RSS was 45,301,760 bytes in the stock process and 44,941,312
in the trial. This single pair includes the engine. The trial sizes
were fitted on the same two inputs. The baseline and trial ran at
different times on a shared host. The controls moved, the intervals
are wide and the routed median regressed. No speedup or peak memory
advantage follows from the smaller cumulative request count in bytes.
Leave the adapter unchanged and keep shipping Rust.

## Replaying the additional release inputs

The four readings passed. The release session test failed at line 56
after receiving the false claim for a restored panic. It expected
`open /items/1` followed by `press node 26`. The receipt named node 28.
The regular verifier test at tests/verify.rs line 348 expects 28.

For the control, restore the pinned verifier directory and original
Cargo.lock in the same temporary workspace, build exact-cli in release
mode and set EXACT_SESSION_BINARY to that executable. The unmodified
release test reported the identical mismatch, recorded separately
in [stock.json](oracle/stock.json). The failed assertion prevents the
original follow-up URL request. The additional release probe replays
the same app, seed, depth, verification, wait and URL operations. It
confirmed the false claim and a successful URL response. This covers
the input sequence for release.rs without making the original test
pass.
[Release results](oracle/hourly-release.json) carry the same native
archive and source digests as the regular integration run.

The early debug carrier failure was a build-path problem. The carrier
uses its embedded manifest path to generate a new dependency graph.
Cargo reused an artifact referring to the stock path after the source
was copied with its timestamp intact. That put two exact-canvas paths
in one graph. Refreshing the timestamp of the identical builder in
scratch forced Cargo to use the current workspace. No fixture or
dependency source had to change.

## Final evidence and adoption

The rebuilt debug suites passed all eleven ignored cases, including
the seven carrier cases, depth-12 device walk and Caltrain. All sixteen
ignored test names are accounted for across the two extra runs. The
regular verifier reported 114 passes and six failures. The dependent
reported 166 passes and one failure. All seven regular failure names
match the unmodified controls, and the additional release failure
matches its stock control. The check exits unsuccessfully.

The optimized, forced-check sanitizer, Pilot and Wasm runs each
passed 1,010 tests. Lean approved 3,000 of 4,262 sites on both
targets and emitted 1,084 checks. The harness refused all 115 entry
bypasses, a forced digest, reversed scroll subtraction and a
discarded-result adapter. Across 29 files the fresh sweep refused
1,164 changes. The compiler refused 21 and test execution refused
1,143. None timed out or survived. See the [audit response](AUDIT-RESPONSE.md)
for case selection, remaining ABI limits and the host control.

The ledger covers all 39 files and 12,614 physical Rust lines. Rung 2
covers 21 implementation files and 15 replayed test files, totaling
10,254 lines. Three test files covering 2,360 lines remain at rung 0.
The Notes CLI and guard tests require edits using obsolete syntax.
The original property loop aborts on its second input. Separate
diagnostics reached the modern equivalents, without changing the
status of those files. In exact_state.rs the scanner input after the
inventory failure runs in the differential corpus. The Notes verdict
in verify.rs fails after the case's only verification input.

No row reaches rung 3. The audit of the earlier revision found no
clean wrong answer and no instance of Rust deciding a claimed K
operation, but its adapter inspection was incomplete. The earlier
walk verdict depended on a now-refused multi-scroll change. Only
the coordinator assigns rung 4. Keep shipping Rust until the suite,
ownership and performance gates can all be satisfied.
