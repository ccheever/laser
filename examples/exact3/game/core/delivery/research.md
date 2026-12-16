# Delivery experiment

The first join admits four Rust names including both Belfry declarations,
a zero-length name and UTF-8 with a NUL. The invalid suffix is a K boundary
test. All three arms agreed. Names use the lead's copies of game/data text
and digest. Keep the ordered join for the nested GcCueKind and GcSpan.
The adapter and outbox were absent from this first replay.

The primary baseline appends one tick of repeated and distinct cue
keys, consumes its confirmed rows and compares the final digest, count and
keys. Alternate optimized K and Rust, report raw times and memory and
make no shipping decision from shared-machine timings.

Nine state traces now compare every emission byte, step count, ordinal,
pending count, digest and transferred list against the private Rust
Outbox compiled unmodified alongside the public crate. Six traces use
a deterministic xorshift stream. Three force distinct numbering modes.
They cross the 8 and 32 entry growth boundaries. A missing source and
the maximal entity share hash bits. The extra presence comparison matters.
The table rebuild uses the same final comparison as partition_point.
The message and cue streams use canonical bytes as their keys and
payloads, avoiding a second persistent payload store. A drain compacts
only streams with a nonempty confirmed prefix. The full fixture runs exercise the same operations through the Rust interface.

The load path reconstructs offsets and validates both lists on detached
storage before installation. The frozen GcCue and GcMessage hold ranges
into those stores. The data port supplies codec.lsrk and shape.lsrk
unchanged, with GDReader projected from types.lsrk. The base already
owns GDSip. No local hash, UTF-8 library or allocator dependency is needed.

A Rust stable const fn cannot directly call a Laser export (E0015). The
test adapter uses const_eval_select in a separately compiled bridge.
Only that rustc process sets RUSTC_BOOTSTRAP=gc_names. Constants remain declarations using game/data's const
fnv1a. The generic Rust Data implementation materializes validated bytes.
K handles its shape, length and scalar admission. Arbitrary custom Rust
decoders, the caller's lifetime Rc, store and confirmation logic remain
outside the port. The independent audit later challenged this boundary.

## Earlier differential and negative controls on 378c10b8

The recorder links the pinned core crate and compiles the original private
outbox module alongside it. The small state vectors carry the admitted
row, expected key, work, lengths, digest and both transferred lists.
That replay had 51 tests, including private refusals and retry,
a loaded maximal ordinal, stable ordering after a nonmonotone load and
typed error precedence. They passed native -O3, forced ASan/UBSan, Pilot
and freestanding Wasm. Lean approved 467 of 786 sites on each production
target. The remaining 319 retain runtime checks. The test join has 687
approvals and 380 residuals. Both production targets built again with
RUST_TREE unset.

The base join uses the lead's committed 480 draw records and 166 small
codec examples. The recorder adds 20 compression inputs and three sparse
blocks that repeat a four-byte word at distances 65,534 through 65,536.
Each expected compressed stream comes from the original private module.
K reconstructs the long input from the distance to avoid large literals.
Every one of the 21 base tests passed all three native arms. Wasm passed
all 16 portable tests. The two Garden laws and three additional Arena
tests run natively. A second copy of the law uses a test provider that
can refuse either history, repeat a draw or change a single field. It
checks the comparison against faults impossible in the two fixed runs.
The production base files remain unchanged.

A separate scratch harvest records calls at World and Sim boundaries
while the original tests run. It includes the ignored cue measurement.
Of 15 cases, 12 emit or take an entry. The two Garden cases have their
own lead evidence. The immediate capability rejection has no delivery
trace. The 129,318 distinct digest inputs replay in 173 K tests per arm
and again in Wasm. Deduplication is by prior digest, tag and complete
canonical row. Only the integrated comparison checks the full fixture
histories' cue work and transferred lists. The standalone traces give
three-arm coverage of those operations at smaller sizes.

The first mutation trial reported surviving or invalid edits in generation,
tablelimit, payload and order. The first two lacked a distinguishing
generation and a last admissible table growth. The payload edit caused
LSR1003 by reading an exclusively borrowed cursor. The order edit was
equivalent because the insertion pass repaired the merge tie. The
revised trial adds both missing cases, drops the trailing-byte check
and reverses the final equal-tick comparison. Those 49 individual edits
failed runtime tests in the earlier build. A compiler error alone earns no credit.

The trial also exposed a Lean cutpoint failure in the replay's inner
comparison loops. Moving them into a slice helper and spelling the
five policy setup calls directly allowed the entire test join to verify.
A failed direct rustc link (E0463) required Cargo's artifact directories.
Using the default Bun 1.3.14 failed the registration check. The runner
selects installed 1.4.5 from the workspace pin. Enabling the intrinsic
on the whole core with nightly or a feature-enabled stable build changed
ten compile-fail diagnostics. Nine gave E0271 in place of E0277. One
gave E0061 in place of E0057. The isolated adapter preserved all 74
ordinary doctests.

## Earlier Linux cue baseline

The original Linux samples in commit 97826410e compare eight fresh 8,000-cue histories
per timed sample, with one warmup, reversing the first arm each pair.
The wrappers construct the same entities and payloads, take the confirmed
lists, check count and compare the emitted digest and an order-sensitive
checksum. Rust uses -O and checked overflow with one codegen unit. K
uses the Lean release library and its actual Rust ABI adapter. Both
include setup, host storage, transfer and drop. The K path also pays for
decoding the canonical output to the host's public types.

The medians were 27.34 ms Rust and 33.69 ms K. The median paired change
was +35.83%, ranging from +17.39% to +60.78%. A second Rust process
versus the first varied from -20.30% to +36.57%. Median peak RSS was
3,072 KiB in each arm. These process high-water marks cannot isolate
outbox storage. The small noisy sample shows a regression and cannot
establish shipping parity. Keep the Rust engine in production. A future
measurement should separate the cross-language call and materialization
from table and digest costs.

## Earlier Linux integrated result

The unchanged core tests passed through the shared base and the delivery
adapter. Cargo reported 887 passes, including 74 doctests, and 19 ignored.
The Drift dependent passed all 16. The separate harvest passed 15 of 15
in both builds, including all six cue cases and seven hash cases. The
12 histories matched byte for byte across 149,976 cues, 852 messages
and 316 takes. The original receipt is in commit 97826410e. The adapter passes the two output lists back to Rust for
typed construction. The host still checks lifetime, confirmation, sealing
and fork restrictions. These runs cover the delivery group in the shared
core crate. The other groups retain their own coverage decisions.

Of 1,080 assigned Rust lines, 341 are the lead's three previously
verified base rows. The new source row covers 289 lines and the two
replayed Rust test rows cover 450. No K reimplementation of the Rust
tests is counted for these new rows. Independent review remains with
the coordinator.

## Typed declarations on 378c10b8

Rust's Shape encoding erases sequence and string capacities. With only
those bytes, an overlong Seq could report an invalid growing count before
the declared capacity was checked. The adapter now projects the declaration
limits as LE32 words in preorder. K installs them on the decoded nodes and
checks the fixed sequence length before reading elements. It checks a
string's UTF-8 before the byte limit, as Str::new receives a decoded str.
Fixed zero-width arrays and sequences need no repeated reads. A growing
list with a nonempty count and zero-width elements is invalid.

The additional immutable game/data dependency is fixed.lsrk for
gd_seq_length. sequence.lsrk projects GDSeq from the existing types file
for that library. The codec and shape snapshots remain the ones used by
the lead's prelude. No compiler change or duplicate shared core type is
needed. The Rust adapter still supplies T::shape and materializes T after
admission. The declaration must describe the payload. Arbitrary custom
Data hooks with a wire format that disagrees with their declared Shape
are outside the shape reader's evidence.

## Earlier mutation checks on 378c10b8

The 55 targeted faults all failed a runtime test. The six new controls
remove fixed sequence admission, move the string bound, reject zero-width
fixed elements, drop declared capacities, ignore extra capacity words
or skip string UTF-8 validation. The targeted runner requires an actual
failing test name, so a syntax error cannot pass this check.

The independent kmutate command exercises a broader sample. Its refusal
count includes traps, compiler rejections and nontermination under the
Wasm runner's CPU limit. It uses a fresh copy of each manifest and its
inputs, isolating the mutated source from the real tree. The first pass
found checks missing for released prefixes, an exact empty output, unequal
stream lengths, source words when absent, table-free scans and policy
ties on disordered restore. The revised tests make the reader's first
error, zero-width work and capacity requests observable. Another test
lends nine bytes to the encoder. A rejected match must return immediately
even when the last literal would fit if written at zero.

The previous sweep covered eleven implementation files in
delivery and the shared base. Of 397 edits, 383 were refused. The
remaining 14 leave behavior unchanged under
the documented preconditions. The trials ran in batches. After a driver
exited early, the audit checked each saved result against its current
source line and compared every survivor with the explanation list.
No trial has a kmutate timeout. The Wasm runner can reject a mutant
earlier for exceeding five CPU seconds.

## Previous Apple silicon verification and cue baseline

Laser 378c10b8 and the pinned Rust 1.100.1 workspace on Darwin arm64
produced the receipt at be94b1717. The 887 core passes
include 74 doctests, with 19 tests ignored in the default run. All 16
Drift tests passed. A separate example compared runtime naming and
both public value methods with the data dependency in 27 checks.
All 15 assigned fixtures passed with ignored tests enabled on each
side. Twelve traces matched byte for byte across 149,976 cues, 852
messages and 316 takes. The remaining three cases have no outbox calls.
The earlier Linux result used an older compiler.

Repeating the protocol for seven pairs at be94b1717 gave
medians of 13.51 ms Rust and 14.91 ms K per eight histories. The
median of the paired changes was +6.05%, with a range of −69.11% to
+96.58%. The second Rust sample varied from −56.68% to +124.71%
against the first. Median process peak RSS was 4,656 KiB Rust and
5,200 KiB K. All counts, digests and order checksums matched. The
shared host was busy during sampling. The control spread precludes
a speed conclusion.

## Update 3 audit work

The original port applied a wire schema rule to a typed call. A Rust
Option can decode None without ever traversing the inner declaration.
A 65th container therefore has no reason to force refusal. The new
K declaration builder calls gd_schema_node with a fresh local depth
per node. It reuses the pending node's cap slot until all its children
are complete. The payload walker records repetitions in the high half
of the parent link and uses subtree ends to skip unchosen variants.
These walks are iterative. They require the caller's existing node
loan, with no second stack or arbitrary depth bound.

The standalone K vectors first failed at 30, 32, 33 and 34, with both
depth-64 controls passing. The same four now fail only on restoring
the obsolete limit. Testing mutations of the new traversal exposed
a missing multi-field record and enum case. The enum has a second
empty variant so visiting a sibling after the selected variant is
observable. All 40 sampled edits to values.lsrk were then refused.

The LZ decoder already validates a complete block on a short loan.
This made the fix possible without a second implementation of the
block parser. K chooses a bounded first size and permits the adapter
to request the full size after GC_BLOCK_FULL. A four-byte header for
256 MiB reports Invalid at 4 and retains a capacity of 1 MiB. The
valid, repetitive 1,048,577-byte probe exercises the second pass.

The generated comparison uses a fixed xorshift seed. It builds LZ
literal and match runs, overlap, extensions, truncations and corrupted
lengths. It generates two kinds of row lists, optional sources, text,
payloads, fixed and growing lists, scalar bit patterns and option
chains. It also compares UTF-8 admission and hashes on arbitrary name
bytes. The recorded accepted and refused totals include repeated
grammar cases. The million inputs per mode are separate from the
129,318 unique digest inputs. These are native Rust differentials.
The stored small vectors and digest inputs run on all three native
arms and Wasm. The Garden arena cases are native only.

At the first audit follow-up the adapter stopped delegating list decoding to Rust. The generic
Data value projection still calls T::decode. The underlying declaration
for Vec<()> triggers a Rust debug assertion even on empty input. The
adapter at that point explicitly supplied the declaration and K checked both
the count and progress condition. This special case does not solve
arbitrary custom declarations. The audit response records why Outbox
remains partial.

## Update 3 measurements on Apple silicon

The Darwin arm64 run used Laser 2f0700f0 and rustc 1.100.1. Lean
approved 498 of 831 sites for the production join on each target,
leaving 333 runtime checks. The final replay join has 739 of 1,133
approved and 394 residual. All 59 delivery and 24 base tests passed
optimized native, forced ASan/UBSan and Pilot. The 59 delivery tests
and 19 portable base tests passed Wasm. The Rust-free production and
171-source aggregate builds both passed on native64 and Wasm.

The pairs at c064c0799 used eight fresh histories of
8,000 cues per timed sample. K now returns individual row projections
to the adapter. Counts, digest and checksum matched in every pair.
Median process peak RSS was 4,624 KiB Rust and 4,528 KiB K. Median
elapsed time was 11.06 ms Rust and 6.63 ms K. The median paired change
was −38.83%, with a range of −60.70% to −13.64%. Repeating Rust in
the same pair gave changes from −41.55% to +88.19%. Another verification
was active on the shared machine. This is a workload baseline only.

The first clean adapter run registered an extra public free function
named gc_delivery_entries. Two hier::reads inventory tests failed with
557 passes, 2 failures and 17 ignored in the suite binary. The private
operations needed by the bypass test now become accessible only during
a separate example build, after the ordinary and traced fixtures.
The example runner saves and restores its three source files in a
finally block. The original Rust tests and their API expectations
remain unchanged.

The first follow-up receipt at c064c0799 recorded the compiler,
toolchain and hashes. The integrated run passed 887 core tests
including 74 doctests, with 19 ignored, and all 16 Drift tests.
Both builds passed 15 assigned fixtures when the ignored measurement
was enabled. Twelve traces matched across 149,976 cues, 852 messages
and 316 takes. The two Garden cases and the pre-emission capability
refusal have no outbox trace. The example made 41 public comparisons
and detected every one of 24 suppressed K calls. A second run from
an exported core tree, resumed at the adapter after isolating the
probe, produced the same production join hash, generated counts,
vectors, digest inputs and integration results. The final run also
included the additional enum and clock tests.

## Second audit on 2f0700f0

The auditor accepted the six rows at f871cbfb9. The remaining gap
appeared when both compression and decompression used the same K
binding. I replaced only decompression with the reference Rust body
in scratch. The original probe still reported all 24 calls rejected.
A single suppression per symbol only observed the first use. The
new probe chooses its fault once per process and checks the arguments
on each call. A one-sided replacement has the right outputs and must
still fail the coverage check. Five encode, decode and retry controls
exercise this property on a block one byte over the first loan.

Rust calls Data::decode without asking what T::shape would return.
An Option can therefore decode None even if constructing its inner
declaration panics. The original Vec<()> exception failed immediately
on Option<Vec<()>> under debug assertions. Commit 8de4623cb carries
the input. Building an arbitrary declaration also had costs for valid
payloads, including caller scratch proportional to the whole schema.

The new integrated path requests primitives and spans as the caller
visits them. No shape traversal or intermediate value tree is needed.
Reader::new keeps its original byte path for stock comparisons and
unrelated engine calls. The scratch adapter selects the K path only
for typed Outbox values and propagates it to section readers. This
costs a dispatch and ABI crossing per read. K returns the new cursor
even for errors. The custom decoder deliberately recovers from an
invalid bool before reading a signed word. Fixed strings report bad
UTF-8 before capacity and growing lists check even the last item.
Rust still chooses the fields, builds the concrete T, projects enums,
holds the lifetime and owns physical storage. A user-supplied decoder
can contain arbitrary Rust logic. Outbox remains partial.

The standalone declaration API still has its independent vectors
and million-case comparisons. Two additional million-case runs cover
the new field interfaces on the same generated requests. Each matched
572,176 accepted and 427,824 refused reads, including the cursor on
error. The sample of cursor mutations initially let two through. The
text flag now fails on an over-capacity malformed UTF-8 field. The
other edit changes a bound only for an operation that has already
returned. All 18 equivalent edits across 467 trials are documented.

Repeating Q1-B in a fresh integrated copy returned the correct 131
public results and failed on gc_delivery_loan:decompress as intended.
After restoring that method the same probe rejected all 69 skips.
The five directional controls remain part of the regular check.

The 2f0700f0 pairs in d861c67e1 compare eight
8,000-cue histories per sample with all counts, digests and checksums
equal. Medians were 7.26 ms Rust and 5.76 ms K. The paired median
change was −18.10% with range −35.36% to −15.74%. The Rust control
ranged from −27.09% to +130.68% on the shared host. Median peak RSS
was 4,640 KiB Rust and 3,776 KiB K. This workload covers the cue
table and transfer. It gives no timing evidence for typed reads.


## Update 4 and the Garden arena

The compiler pin moved during the supplemental ledger comparison.
The first attempt stopped on the earlier Delivery receipt at
2f0700f0. A new run started from an export of d7c8218e6 with
9d7587d8, fresh compiler and Cargo outputs, and the same Exact3
reference. Production approvals stayed at 509 of 842 with 333
checks retained. The replay join kept 769 of 1,163 approvals and
394 residual checks. The unchanged totals hide two changes on both
targets. Two compacting bounds obligations left the residual list.
The additions of four to the Message and Cue payload offsets now
retain overflow checks. Both offsets refer to admitted length
prefixes. Admission ensures four bytes remain, but the addition now
runs before the length read can establish that bound locally.
Thirty replay checks also changed reason from nonlinear or wrapping
to conservative operation, with the same source sites and check kinds.

The Update 4 compiler supports internal Arena on freestanding Wasm.
The first trial still counted 19 portable tests because the test
assembly branch accepted only the native mode name. Including the
Garden mode also runs the two original laws, the recorded draws,
short capacity and negative controls. The runner reserves a host
page for the result before the first call and reacquires the memory
view after calls that can grow the arena. It uses no stack export.
The separate 19-test base build remains useful for the mutation
runner. The combined base and Garden build passes all 24 tests.

Commit 7608f9866 records the 9d7587d8 run.
The added Garden Wasm step ran separately while the exported check
was in progress. Running the final wasm.sh again reproduced the
release test binary, 60 Delivery tests, 129,318 folds and all 24
base and Garden cases. The five new Wasm cases exercise unchanged
implementations. The fresh sweep used the prior host view for
non-arena Wasm tests and native Garden. Rerunning both non-arena
control builds with the new view gave the same 19 and 60 passes.

All nine million generated comparisons and 63 runtime mutations
passed. The sweep on all 14 implementation files refused 449 of
467 mutations with 18 equivalences and zero timeouts. Cargo reported
887 core passes including 74 doctests, 19 ignored and 16 passes in
Drift. The 15 assigned fixtures passed on each side including the
ignored measurement. All 12 traces agreed, covering 852 messages,
149,976 cues and 316 takes. The probe compared 131 public outcomes
and observed each of the 69 suppressed calls. Regenerating both
JSON receipts from their underlying logs gave identical files.

The [Update 4 pairs](oracle/bench.csv) measured 7.02 ms Rust and
5.43 ms K at the median. Median peak RSS was 4,624 KiB Rust and
5,056 KiB K. All counts, digests and checksums matched. The median
paired time change was −24.34%, ranging from −31.90% to −14.32%.
The repeated Rust control ranged from −19.96% to +6.95%. This
shared-host comparison cannot establish a general speedup.

## Update 7 · retaining the outbox in K

The reference is game/core/src/outbox.rs at fa6a2bcc0b30. With
compiler 3214567e, commit bd16bf38ca records the pre-change check.
The [new receipt](evidence.json) covers the portable join, the
private native entry and the adapter. The reference stays unchanged.

### State, growth and failure

[GcPending](pending.lsrk) retains messages and cues in arenas of the
lead's GcMessage and GcCue. [The private build](oracle/owner.py)
uses the same transitive record declarations as the other Core owners.
It includes the portable encoder, hash, size and equality functions
without public ABI exports. The generated session is the only field
of the host Outbox. Canonical bytes live in two K arenas. Their
lengths and live row counts are committed with the digest. The cue
table stores indices and is rebuilt from typed keys on a cold start
or growth. The transferred message topic and cue payload remain
owned Rust values at the public interface.

Growing a stream with fill destroyed earlier bytes. Both native arms
and Pilot caught the resulting out-of-range store on the next append.
The byte arenas now grow by pushing into the spare suffix. The first
owner replay also failed the Wasm Lean cutpoint gate. Separating
the row comparisons into a helper made the proof check pass without
dropping comparisons. The owner keeps its spare capacity until the
generated session drops. A failed reservation can grow that spare
capacity but cannot publish a new row or change the digest. The
allocator denial test exercises a separate copy of the transfer
helpers with a failing push. It does not exhaust real process memory.

The adapter takes a temporary image for equality, snapshots, planning
and draining. The portable K functions perform the decisions and
compaction. The owner retains the table if a drain removed no cues.
Loading validates both input streams before creating a new session.
Only private K-produced spans reach install. Snapshot buffers copy
both live streams even for a single-stream read. These copies and
per-append scratch allocation are possible costs on a long history.
No raw pointer or host cache survives a call. Large projected streams
still have the portable u32 limit with four bytes reserved for a count.

### Differential and fault coverage

The [debug differential](oracle/bench.rs) compiles the unmodified
Outbox beside the generated binding, using a deterministic xorshift
sequence. It compares the digest after each operation, every cue
key and accumulated step count, every delivered list and the retained
rows after transfers. The million operations include 7,877 clones,
7,763 restores, 38,841 takes, 31,306 discards, 156,682 messages and
757,531 cues. Restoring the original on the Rust side uses its cold
clone. A separate check compares admitted and rejected wire lists.

The [owner replay](oracle/pending_replay.lsrk) takes its nine inputs
from the same Rust record run as the loan replay. The owner cases
exercise high-water reuse, refusal, saturation, an invalid topic,
short replies, short transfers and a cold search with equal ticks.
The earlier portable cue vectors missed a one-byte-short sourced cue
loan. The new case tries every size from 25 through 33 bytes.
The native float probes use to_bits for both zeros, a subnormal,
both infinities and two NaN encodings of each width.

The [edited-file sweep](oracle/update7-sweep.json) replaces the
earlier counts.lsrk result and adds pending.lsrk. The [prior sweep](oracle/sweep.json)
remains pinned to 9d7587d8 for unchanged files. Its base results are
historical for any lead-owned sources that have since changed. The first
owner sweep had nine survivors. Growth, limits, transfer, partition
and allocation cases now cover the consequential changes. Two
[equivalent changes](mutation-survivors.tsv) remain on the new owner.
The earlier result for counts had one survivor. The final result
rejects every fault in its 40-edit sample.

### Remaining boundary

Message::value and Cue::value accept arbitrary Data implementations.
The custom decoder in [the integration probe](oracle/adapter/probe.rs)
can recover after a rejected field. A schema and a closed list of
named operations cannot determine that behavior or construct an
arbitrary T. Rust still dispatches that call and builds the result.
K owns the requested field reads and final position check. The host
retains Rust derives, enum projection, Rc lifetime and compile-time
name hashing. Runtime names still use K. The outbox stays partial.

### Apple silicon timing and memory

The workload remains eight histories per sample. Each emits 8,000
cues in one tick, then takes all confirmed cues. The optimized Rust
and K programs each include construction, transfer and destruction.
Seven pairs alternate order. A second Rust process in each pair
measures noise. Count, digest and checksum matched throughout.

| Compiler 3214567e | Rust median | K median | Median paired change | Median peak RSS Rust / K |
|---|---:|---:|---:|---:|
| [Borrowed storage](oracle/bench7-before.csv) | 11.34 ms | 7.84 ms | −18.64% | 4,656 / 5,104 KiB |
| [Persistent owner](oracle/bench7-after.csv) | 16.25 ms | 22.32 ms | +47.54% | 4,672 / 6,832 KiB |

The owner run regressed on both medians. Its paired changes ranged
from −41.29% to +121.02%. Repeated Rust changed by −72.42% to
+46.74% on the same run. The earlier pairs ranged from −43.93%
to +20.72%, with Rust control changes from −19.12% to +131.92%.
The shared machine was also running verification. This evidence
cannot isolate the cost of each allocation, the extra copy on take
or the owner binding. It establishes no performance parity.

### Verification totals

The [receipt](evidence.json) records 524 approvals of 860 portable
sites on both targets, 235 of 390 for the owner entry and 789 of
1,186 for the replay join. Before this change the portable join had
522 of 858 and replay had 782 of 1,179. All remaining checks are
retained. The standalone production build also passed without a
Rust tree. The 61 portable replays, 15 owner cases and 25 base and
Garden cases passed on all three native arms and Wasm. The release
Wasm replay checked 129,318 distinct folds. All 63 targeted mutations
and five directional compression controls were detected as expected.

The integrated run passed 887 Core tests including 74 doctests, with
19 ignored. Drift passed all 16 tests. All 15 assigned cases ran on
both sides including the ignored cue measurement. Twelve traces matched
byte for byte across 852 messages, 149,976 cues and 316 takes.
The example compared 159 public outcomes and rejected 80 bypasses,
including construction and all owner methods. The separate packed
append probes compare canonical bytes and digest with the persistent
session. These probes do not turn generic dispatch into a K operation.

## Shared Data codecs at aa4e82d684

[Core's Data handoff](../NEEDS.md) points to the published values,
shapes and records modules. [The K entry](registered.lsrk) imports
them directly. [The builder](oracle/registered.py) hard-links the
published modules as siblings in the output directory. A symlink to
the provider failed the unique sibling check. No generated or local
declaration of a Gds record is needed. The native and Wasm builds
each certified 628 of 1,480 sites, leaving 852 checks at runtime.

### Which code runs

The original Message, CueKey and Cue shape bytes occupy 29, 56 and
79 bytes. The check compares them with the declarations produced by
unmodified Rust. The longest shape requires 644 words by the provider's
bound of 12 + 8 times its byte length. K uses a 768-word local graph
buffer and a 16-word traversal stack for at most four open containers
(Cue, CueKey, Option and Entity). These bounds apply only to these
fixed shapes. There is no corresponding bound on an arbitrary
decoder's nesting or the number of items in a payload.

A short output returns its required size without writing. The writer
opens each container, validates fields, emits scalars and text and
closes the containers. On decode the event cursor consumes one value,
keeping the absolute position, including on failure. The adapter
converts the scalar words and admitted spans to the public Rust types.
The new scratch derive opts only the three outbox records into this
path. Their original metadata and schema evolution handlers survive.
For a standalone typed scalar or String, K also rejects trailing bytes
through gds_read_fail. Raw float results are compared by bits.

The provider does not specify caller-defined Data bodies. The existing
custom probe deliberately has no usable shape and continues after a
rejected child field. It cannot use a sticky graph refusal. These
callers still use K field reads through the scratch Reader, and Rust
chooses the order and constructs the result. See [the request to the
lead](NOTES.md). This keeps outbox.rs at partial rung 2.

### Differential and negative controls

[The native differential](oracle/registered.rs) links the unchanged
Rust library. Its one million generated records each exercise a
short write with unchanged bytes and a full write. Reads begin at a
varied offset in original, truncated, corrupted and suffixed streams.
They match 695,336 successes and 304,664 failures, including error
arguments and cursor positions. Another million leaf reads match
546,323 successes and 453,677 failures. Explicit bit patterns cover
both zeros, both infinities, two NaNs and a subnormal at each width.
The three K cases repeat the exact wire examples, all short prefixes,
size arithmetic and cursor refusal on native, sanitizer, Pilot and Wasm.

The first sweep rejected 34 of 40 faults. Missing checks included a
short destination for an invalid tag, the unused range of a key
without payload, the 32-bit size limit and the final writer close.
The [new sweep](oracle/registered-sweep.json) rejected 38 of 40.
[Both remaining edits](mutation-survivors.tsv) are equivalent for
these registered shapes. Prior receipts and pins remain separate.
Reproduce with the two subset commands in README.md using only
delivery/registered.lsrk.

The additional omission probe covers all 15 read tags and the three
write tags on both sizing and writing. A second control perturbs the
successful ABI result for each of those 21 paths. The example must
fail on the changed answer even when the K call executes.

### Cost of a public record round trip

Use a fresh output from `./check.sh build` and run
`bash oracle/record_bench.sh "$out"` with RUST_TREE set. Both
executables link optimized Core with overflow checks enabled. Only
the second uses the integrated adapter. The [workload](oracle/record_bench.rs)
constructs 8,192 message and cue pairs, encodes and decodes both,
reads a u32 payload, compares every result and hashes both streams.
Each process warms up once, times one more run including allocation
and drop, and reports digest and peak RSS. Each pair alternates order
and repeats Rust for a noise control.

All [seven pairs](oracle/record-bench.csv) agreed on the digest.
Median time was 4.91 ms for Rust and 71.24 ms for K. The median of
paired K/Rust ratios was 13.62, ranging from 1.51 to 28.74. Repeating
Rust gave ratios from 0.16 to 1.09. Median peak RSS was 2,192 KiB
for Rust and 2,320 KiB for K. Concurrent checks on the shared machine
add uncertainty. K lost every pair. K constructs the graph on each
read and write and visits every byte of a growing byte sequence.
The bridge requests size first and copies the written bytes into the
Rust Writer. This experiment does not separate those costs. A retained
graph and a provider bulk-byte operation are candidates for later
measurement. There is no evidence for replacing the shipping path.

## Detached image backing at 9103dc16d5

The storage seam separates the live Outbox from a checkpoint. GcPending
still owns live rows, ordinals, digest and the probe table. The adapter
used to carry a detached Image of two Rust streams while portable K
functions calculated a cut and compacted those same buffers. Now
[GcDetached](detached.lsrk) owns GcOutboxImage, both row arenas, both
byte arenas, reader tickets, a private loan and its cut. It imports
[shared/mail.lsrk](../shared/mail.lsrk), including the producer's
validation of offsets, byte lengths, UTF-8 and source tags. The provider
owns the generation and serial. The host issues a distinct u64 identity
per new Outbox with a checked atomic increment. A clone gets another
identity. Reopening the same object keeps its image identity but resets
live numbering. No pointer is used as an identity.

A capture takes the digest, offsets and streams from one borrow of the
live session or a successful open of both lists. Rust crosses the session
boundary with temporary slices and reuses these buffers for output.
A take reads both confirmed prefixes, projects the host records, and
reads both suffixes under the same K loan. A discard needs only the
suffixes. Their offsets are relative to the returned byte arrays.
A full read does not use a confirmation tick. In particular, a record
emitted at u64::MAX survives a save. Save and autosave writers use
checkpoint() to get both canonical lists and the digest together.
Restoring either list with an invalid public encoding returns the
original Reader error before replacing live state.

The direct graph imports mail_ops from the lead's mail_provider.py
and data_shape from shape.py. The native session compiler on 3214567e
only permits declaration siblings. Its private entry uses the lead's
internal projection of mail, the same mail_ops and the three UTF-8
functions from the generated Data module. It has 67 of 122 check
sites approved. The portable test with the explicit imports builds
with 373 of 581 Wasm sites approved. The residual checks stay enabled.

The private test cases exercise a nonmonotone suffix, a present source,
empty recapture, rejected ownership, duplicate calls, bad UTF-8, an
invalid source tag, short loans and successful retry. The first sweep
missed three false-to-true edits on loan, cut and ticket failures.
The added test uses a separate owner built from the same method bodies
and injects failed slot growth and a stale ticket. All 40 seeded
edits to detached.lsrk then failed the fast Wasm check. The native,
forced-check and Pilot tests pass on the unmodified graph. The
[receipt](oracle/detached-sweep.json) hashes the exact staged inputs.

With seed 8332128805811602833 the native differential takes one million
message images and one million cue images through capture. It rebuilds
the Rust list count from the supplied row count and checks that each
offset agrees with the length of the previously encoded Rust values.
On success it compares every output byte, offset, extent and digest.
Messages had 709,815 accepts and 290,185 refusals. Cues had 646,854
accepts and 353,146 refusals. The independent million-operation live
history includes 7,877 clones, 7,763 restores, 38,841 takes, 31,306
discards, 156,682 messages and 757,531 cues. It checks values and
digest against the pinned Rust Outbox after transfers.

Only detached.lsrk changed among production K files. The earlier
registered sweep is historical because shared/records.lsrk gained
GdsSort, GdsOrder, GdsField and GdsFields. The check pins the full
new hash and still checks the exact former 3,133-byte declaration
prefix. The new records are outside the registered consumer's imports.
The registered differential and parity cases still run on the new
provider. No unchanged file was selected for kmutate.

Seven optimized [benchmark pairs](oracle/detached-bench.csv) each
ran eight rounds of 8,000 cue appends and a confirmed take. All counts,
digests and checksums matched, including the second Rust samples.
Median time was 20.83 ms for K and 8.47 ms for Rust. Median peak RSS
was 7,584 KiB and 4,656 KiB respectively. The second Rust median was
11.38 ms. This workload includes live numbering, copying across the
session boundary, the detached arenas and projection to host types.
It does not isolate the cost of an individual call.

The first two-session version passed the standalone Cargo suites.
The lead's combined native adapter exposed a stricter constraint in
ten_thousand_seeded_header_mutations_load_the_same_world_or_refuse.
Mutation 26 took 129 allocations against the bound of 128. Reusing
the live session moved that failure to mutation 56. An independent
count over the same input sequence found all 420 successful loads
used 129 allocations. A second owner allocation did not fit.

The final native builder joins the two independent field lists and
the original method bodies into one owner. Shared types and helper
bodies occur once. The combined native entry has 290 of 481 sites
approved. The isolated GcDetached build still provides a direct
binding for generated invalid frames and offsets. A checkpoint
restore uses clone_from on the existing target and clears its live
cue index through install, even if the incoming length is unchanged.
A fork starts a distinct session. The original joined test then
passed all 10,000 mutations with 128 allocations at most. After
naming the detached fields explicitly for this join, a fresh sweep
of detached.lsrk again refused 40 of 40 edits with no timeouts.

The open Data and derive boundaries remain in [NOTES.md](NOTES.md).
The generated native session binding also guards each individual slice
at i32::MAX. These checks and the u32 portable extents preclude a claim
of unrestricted large-stream parity.

### Joined native check of the Simulation and Saves clients

The 310-source Core join at 9103dc16d5 compiled with 9,500 of 17,199
sites approved. I used the lead's joined World and Schema overlays
together with Delivery's overlay from 5d336ec974. The original tests
passed 887 Core cases, including 74 doctests, with 19 ignored by
default. All 16 Drift cases passed. The joined test of the 10,000
header mutations passed as described above. The lead's bypass
executable refused 98 omissions. Its separate Delivery audit matched
185 public outcomes and rejected 109 omitted K calls, 21 substituted
Data results and eight substituted detached results. The latter
include both capture modes, four reads, initialization and release.
The probe also checks distinct fork identities and retained identity
through open and checkpoint restore.

Run the following from Delivery in a shell with the lane environment,
RUST_TREE, CARGO_TARGET_DIR and LASER_CACHE_DIR set. This is a
targeted native integration run. The lead owns the complete per-group
suite and aggregate coverage.

```bash
set -euo pipefail
export GC_ROOT="$(cd .. && pwd -P)" PYTHONDONTWRITEBYTECODE=1
source oracle/bun.sh
j=$(mktemp -d "$CARGO_TARGET_DIR/joined.XXXXXXXX")
export TMPDIR="$j" CARGO_TARGET_DIR="$j/cargo" CARGO_PROFILE_RELEASE_LTO=false
cd "$j"
python3 "$GC_ROOT/oracle/join.py" "$j"
python3 "$GC_ROOT/oracle/adapter/owner.py" "$j"
"$LASER" build joined.lsrk --lean --release --target=native64 \
    --emit-abi combined --static-lib libjoined.a
(cd "$GC_ROOT" && xargs cat < base/join && cat oracle/base/growth.lsrk) > gc.lsrk
bash "$GC_ROOT/oracle/adapter/test.sh" "$j"
```

The joined source SHA-256 was
`2a45622875c4599ca0c27053bcc93d7ae6a6713b2c8935334976db9ac3c11c85`.
In the standalone run and the joined run the private pending owner,
its field declarations and registered Data client matched byte for byte.
The owner SHA-256 was
`da393415bc3af46a794b257d92bd5e75f6cabe96d90752f6137a63e4f439adf7`.

## Derive and typed payloads at 2eb275736a

The three former shape literals now live only in the portable test
vectors. Core's gdr_core_register selects Message, CueKey and Cue by
their declared names. The contacts setting is immaterial for these
three types. K exports both name columns alongside the shape wire.
[The projection](oracle/adapter/declaration.rs) uses three immutable
buffers for static labels and converts the K wire to Rust Shape. The
stock Rust oracle compares full shapes including nested fields and
types, then writes the header bytes for comparison with the vectors.
The 79-byte Cue header needs 12 + 8 × 79 scratch words. A trial with
256 words refused both CueKey and Cue. All three now use 768 words,
with 256 bytes for at most 143 bytes of labels and type names.

Canonical skip calls gdr_skip. Key reads delimit one prefix, stage it
against the trusted CueKey id and retain the seven or eleven events.
The key contains no text, so the required retention pool is empty.
The key writer supplies those events to gdr_encode. A growing Vec
would need one event per byte. Message and Cue stream their bodies
through the registered Graph reader and writer to avoid imposing a
fixed event count on payloads. The Rust projection copies the
validated spans before the caller releases the source.

The payload reader is a separate K root because its generated GDReader
and the private derive reader have different layouts. The named Custom
handler passes a span to gc_outread_custom. K catches a rejected bool,
continues at the next byte in the child, checks both endings and
retains both output spans before the adapter constructs Custom. The
probe inserts a dispatch method into only the integrated caller. The
stock helper extracts the original decoder from probe.rs. Both shape
and encode are unusable for this caller. An array of one Custom also
runs through the open Reader callbacks. The generic caller, evolved
plans and other limits are detailed in [NOTES.md](NOTES.md).

### Differential and fault tests

One million custom inputs with xorshift seed 0x8cc107b2fa61e575
matched stock Cargo. The [generator](oracle/custom.rs) varies the
enclosing span, tag length, child width and bool byte, signed bits,
binary body, text, cuts and suffixes. It also corrupts lengths and
UTF-8. There were 367,382 successful results and 632,618 matching
refusals. Refusals preserve destination bytes. Short output storage,
invalid enclosing spans and relative errors have separate fixed
tests. The original million record comparisons now also compare skip
progress and errors on the same nested inputs. Both operations matched
695,336 successes and 304,664 refusals. One million encodes and one
million standalone leaf reads also agreed. The five record cases and
two custom cases passed optimized native, forced checks with ASan and
UBSan, Pilot and Wasm. The lean builds reported 1,062 of 2,259 sites
approved for the record graph and 187 of 254 for the payload graph
on each target.

The [current sweep](oracle/registered-sweep.json) covers only
registered.lsrk and payload.lsrk. It checks all provider bytes
including shared/records.lsrk, replacing the earlier prefix check.
The first payload sweep exposed four unused result fields in the
test. Assertions now check all cleared fields and success diagnostics.
The final sweep rejected 38 of 40 record edits and 13 of 15 payload
edits without timeouts. The [four equivalents](mutation-survivors.tsv)
change the unused contact flag, an unreachable refusal and two
initializers overwritten by the provider. The fixed test runs on
Wasm first. Native parity runs on each survivor.

### Public record cost

The [new seven pairs](oracle/derive-bench.csv) use the same 8,192
message and cue workload described above. All 21 digests matched.
Median Rust time was 3.58 ms and median K time was 37.85 ms. The
median paired K/Rust ratio was 11.15 with a range of 9.01 to 11.86.
Repeating Rust gave ratios of 0.73 to 1.65. Median peak RSS was
2,192 KiB for Rust and 2,304 KiB for K. These shared-host timings
include graph construction, ABI conversion, allocation and drop.
The workload excludes the named Custom operation. K remained slower
in every pair.

### Combined native allocation check

I repeated the joined native recipe above using the 383-source graph
at 2eb275736a. Its SHA-256 was
`556d252a8637b5c39354ee309b67d36954d22a6f087edb7721d66e27a377adac`.
Lean approved 11,632 of 20,828 sites. The first check failed in
`ten_thousand_seeded_header_mutations_load_the_same_world_or_refuse`.
Mutation 56 allocated 129 times, over the limit of 128. The preceding
Delivery overlay from 2eb275736a with the same joined library failed
at the same mutation and count. The standalone check passed.

The generated GcPending session allocates its slot on the host.
The host now holds one empty session block per thread at most. On
normal drop, restart releases all fourteen K arenas and invalidates
the old slot before the block is available for reuse. Unwinding or
thread teardown drops the block. A new owner always runs create,
start and mail_start with its own identity. Live forks have disjoint
sessions. This saves a host allocation on sequential loads. The
unchanged header test passed all 10,000 mutations with a peak of 128
allocations. The earlier record benchmark constructs public values
without using a pending owner, so it does not measure this change.

After this change the full joined overlay passed 887 Core tests
including 74 doctests, with 19 ignored by default, and all 16 Drift
tests. The joined bypass check rejected 98 omissions. The Delivery
example matched 243 public outcomes and rejected 118 omitted calls,
29 substituted Data results and eight substituted detached answers.
For the new controls it perturbs the declaration id, skip position,
Custom integer or empty-input error offset. A suppressed restart
leaves a live slot and causes the next create to return Occupied.
The example also checks the fresh history, empty checkpoint, cold
ordinal and independent retained fork after dropping a populated
outbox. The large Custom input has a 1,048,577-byte body, i32::MIN,
a rejected bool and a three-byte name. A second run corrupts the
last UTF-8 byte and checks the public error. The standalone and
joined native owner source, owner declarations, both K clients and
combined Data binding matched byte for byte.

The [session benchmark](oracle/session-bench.csv) includes this
reuse. Each of seven pairs timed eight complete 8,000-cue histories
after warmup. The count, digest and checksum matched on every sample.
Median time was 11.14 ms for Rust and 15.41 ms for K. Median peak RSS
was 4,592 KiB and 7,552 KiB respectively. The median paired time ratio
was 1.38, ranging from 0.99 to 2.55. The second Rust samples had a
median of 9.53 ms and ratios of 0.66 to 1.19. The shared-host timing
spread does not establish how much of the cost is due to reuse.
