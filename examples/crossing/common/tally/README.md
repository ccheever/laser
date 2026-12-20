# One contract across a split and two procedures

[Plan](../../../../llp/0049.017.014-machine-control-across-languages.research.md#frozen-counter-trial).
A development comparison. The [common brief](brief.md) went to fresh
K, assembly and Rust authors working separately, each with up to
ten minutes. They get no results, reference source or competing
implementations before declaring their work frozen. The problem was
public. O2 and O-Astra are sealed earlier experiments, not new blind
authors. The benchmark adapts their public interfaces privately.
No unfinished O tree is a build input.

[Following a first update](../internal.md) replays both linked K
placements from word 1 through the first write, preserving incoming
flags until overwritten and appending to an existing transaction log.
[Testing back edges](../cycles.md) uses the same linked inputs to
compare the K remainder loop and O2’s full add_counts procedure.
[Composing the ordinary update](../bulk.md) carries K dispatch,
all eight-key groups and the remainder through one execution.
[Reusing it through return](../through.md) adds K’s saves, result
store and restores with an explicit caller layout.
[The caller proof](../caller.md) checks both linked calls for short
packets and the rejection path for every invalid width.

## Before measurement

Use K compiler SHA-256
`334569303ae682d242d7f0a6c4483445731ac8f0d8e24cc53a3129ef5d0f1e47`
and checker `431d2ba27a0c69c9085947fa20b3d35c971327feeed2f5f3271779e2fc844159`
from the previous VM comparison. Use the pinned [O sources](peers.sh).
Interpreting code requires the declared ownership and no-write
conditions in the brief. Test every entry against the same [Rust
oracle](../packet.rs), incorporating canaries. Check repeated calls
on the same storage against a reference after the timed loop. Record
missing variants, diagnostics and verification boundaries. Final state
equality cannot prove that a failure made no transient write.

Primary workloads are rotating tiny calls, 257 and 4096 distributed
keys, a single hot bin at 4096, a late invalid key at 4096, and a
batch with input copy, call and consumption of all words at 1024.
Keep early failures and mixed alignment. The synthetic task has no
shipping product. Use both tuned and ordinary Rust as well as an
independent Arm64 control. Test 21 paired processes per placement
with randomized ordering, a duplicate Rust arm, seed 25163, two
different link orders and 10,000 paired resamples. Report paired
medians and 95% intervals per workload. A lead requires an upper
endpoint below one in both and median savings greater than 2% and
the duplicate interval's maximum distance from one in each. No
adoption or qualification claim. Measure time inside the process,
process peak resident memory and explicit buffer bytes separately.
Count caller adaptations. Record whether physical calls survive
linking. Keep the original freezes separate from any development
repairs.

## Reproduction

Darwin Arm64 on Apple M5 Ultra, Clang 21, Rust 1.99.1, Lean 4.36.0,
Python 3.9. Use LLVM 22 on PATH for `llvm-objcopy` and `llvm-mc`.
See the [VM freeze](../README.md#reproduce) for K compiler provenance.
From this directory the following checks need only Python, Lean and
the stored data. Each theorem is checked again from the recorded
words. Replaying an observation trusts the saved extraction.

```sh
work=$(mktemp -d)
python3 -B bind.py
python3 -B bind.py --sensitivity
python3 -B sample.py "$work" --replay
```

For a fresh run supply `O2` and `ASTRA` as paths to repositories
containing the public commits in [peers.sh](peers.sh), `LASER` and
`LASER_LEAN_CHECK` as paths to the frozen executables. Git archives
leave both trees alone. Local Cargo dependencies must be present.
The Astra archive uses its own sources in a reduced workspace. O2's
second arm renames a local helper to keep both programs linkable.
The K split archive gets a distinct public name at object level.
The host translates O2 errors and Astra's pair of result and status.
The measurements include those adapters. The peer audits run on the
final benchmark images. One trailing blank line was trimmed from `calls/passes.lsrk`. A
clean, uncached build produced the identical submitted archive.

```sh
for mode in main matched
do
    run=$(mktemp -d)
    sh peers.sh "$run" init "$O2" "$ASTRA"
    cp "$LASER" "$run/kit/laser"
    cp "$LASER_LEAN_CHECK" "$run/kit/laser-lean-check"
    sh peers.sh "$run" build
    sh link.sh "$run" "$mode"
    python3 -B sample.py "$run" --measure
    python3 -B measure.py "$run"
    python3 -B bind.py "$run"
done
```

[Main evidence](results/build.json) and [sensitivity](sensitivity/build.json)
are separate series. The latter adds two [Rust controls](matched.rs)
after review. Both use the K algorithms and thresholds. One uses safe
indexing in the kernel. One uses unchecked scatter after the same
validation. Both use the same foreign boundary. Rust and K differ
in source organization, iterators, integer widths and generated code.
The [statistics](sample.py) compute each ratio **before** taking
the median over processes. The interval uses the 250th and 9,750th
ordered resampled medians. `ns` is the marginal median in ns per
call. Peaks in the CSV repeat one process observation per group.
[Separate measurements](measure.py) isolate one batch arm per
process, five runs each. Static calls and stack operations come from
`otool`. They do not establish dynamic reachability or maximum stack.

The [K](k-notes.md), [Rust](rust-notes.md) and [assembly](asm-notes.md)
notes are contemporaneous private logs. Unpublished scratch paths and
scripts in them are local to the authors. Use the commands above for
the combined run. [check.c](check.c) keeps the K author's correctness
suite, adds boundary and immutable-prefix cases and drops calibration.
Only the K entries use that test, including the read-only pages.
The Rust controls use writable storage. To see both K refusals, run
the following with fresh output directories. The two builds should
fail. The intervening query succeeds and reports pending obligations.

```sh
run=$(mktemp -d)
cp first-attempt.txt "$run/tally.lsrk"
"$LASER" build "$run/tally.lsrk" --release --lean --emit-abi "$run/out" --static-lib "$run/first.a"
"$LASER" query entry tally.lsrk tally.lsrm --json
"$LASER" build tally.lsrk --release --lean --prove-asm --machine-entry tally.lsrm --emit-abi "$run/rejected" --static-lib "$run/refused.a"
```

## Proof boundary

[bind.py](bind.py) quotes little-endian words using `nm`, `otool` and
the final text mapping. It checks symbol addresses, ranges, image and
capture digests and asks Lean for axiom dependencies. The K cut currently
uses the observed `_laser_update+0x15c` for setup and `+0x16c` for the
body. A new layout can require a new capture rule. No claim of reachability
from the K entry follows. The decoder, event model, cut choices, object
extraction, aligned valid live exclusive storage and execution environment
are trusted. The memory model has 32-bit cells at word addresses expressed
as byte offsets. It cannot detect unaligned partial overlap.

* [Calls](Calls.lean) observes private calls and normal returns.
  [Lap](Lap.lean) logs reads and writes in reverse order and models
  functional updates. Unhandled instructions and unprovided effects fail.
* [Frame](Frame.lean) gives the repeated update, exact count and register
  preservation. [Scan](Scan.lean) establishes the first failure or a
  valid prefix. Reuse requires equal key contents, the same base, count
  and suffix bound, and a representable suffix pointer even when empty.
* [Tail](Tail.lean) checks the setup and remainder loop up to the exit
  before the result store. The transfer theorem quantifies over a
  later memory with equal keys. No K path actually calls O2.
* The scalar O2 caller, validator and updater have linked proofs at
  explicit cuts. The four-key validator has a separate O2 audit.
  Its words are recorded, with no Lean interpretation here. The caller
  observations use the private O2 answer. The host conversion, K vector
  loops, K validator and ABI result delivery remain outside these proofs.
  Mutations run in Lean only.

## Carrying a vector result

[Follow-up and limits](../../../../llp/0049.017.014-machine-control-across-languages.research.md#carrying-a-vector-result).
The K **outlined** entry has two real calls. This replay extends the
earlier proof across the first call and into the second. It checks
the exact first invalid position, including the ordered retry after
a vector rejection. Separate the kernel proofs on captured words
from the Rust test of an actual archive.

Run from this directory with Python 3 and Lean 4.36.0. The first
command uses the committed captures for both builds and both layouts.
On Darwin Arm64, run the next two after `bind.py "$run"` in each
build above. The last command uses Rust 1.99.1 and the renamed
`outlined.a` from that build in a fresh executable.

```sh
python3 -B producer.py
python3 -B producer.py "$run"
python3 -B producer.py --probe "$run"
```

* [Capture and proof client](producer.py) checks addresses, image and
  record digests, disjoint fragments and prior setup and tail words.
  Live capture reads the files. Offline replay trusts the saved
  [primary](results/producer.json) and [sensitivity](sensitivity/producer.json)
  records. Named boundaries and the association of consecutive
  fragments are inputs supplied by this client.
* [Lane expressions](../Lanes.lean) identify every input contributing
  to a pure unsigned minimum or maximum, require an attained result
  and account for read order and register writes. [Vector execution](../Vector.lean)
  replays the same words on four-lane registers and the scalar file.
  Replay uses the shared decoder and operation definitions. The model
  uses low 32 bits for input lanes. The agreement theorem starts from
  a realized register file.
* [Envelope](Envelope.lean) combines exact extrema.
  [Batch](Batch.lean), [Remainder](Remainder.lean),
  [Short](Short.lean) and [Search](Search.lean) establish traces
  for the four loops. [Producer](Producer.lean) ties the cases to
  the length branch, the two early probes and a first error or a
  checked prefix. The result includes bounds on the addresses read.
* [Register preservation](Saved.lean), [slot](Slot.lean) and
  [rejection](Denial.lean) connect the outcome to actual return
  writers and reloads. `badWidth` covers an invalid split.
  `handoff` covers a valid split, including failing keys. `frameBound`
  checks every cell, including both halves of the initial stores,
  given space for the aligned private frame. Both outcomes retain
  the frame bound, access lists and SP. A report carries the exact
  error in `x8`.
  Success delivers the split and valid indices to the updater,
  plus extrema from 64 keys onward. The proved scalar tail can use
  those indices in a later state with the same split and keys.
* [Rust probe](probe.rs) compares every result field to a separate
  computation. It checks for unchanged input and canaries on return,
  changes bins before update on successful validation and checks
  all output. It varies the upper argument bits. It compares all
  validator, caller and updater words to the benchmark
  captures before execution. See the [primary](results/probe.txt)
  and [sensitivity](sensitivity/probe.txt) counts.

At this stage of the proof, the caller starts after the prologue
at offset 20. Coverage stops at the call to the updater or the report
branch destination. The next two sections extend these cuts. Assumptions
include nonoverlapping live packet and stack, initialized storage,
the entry convention and the extraction and instruction model described above.
This first stage ends before the public return.

## Comparing the updates

[Write counts](../../../../llp/0049.017.014-machine-control-across-languages.research.md#counting-writes-across-two-schedules)
use the `bind.py` commands above, including `--sensitivity`. Each
image now has 29 named statements and 37 controls. The new imports
are ordinary Lean libraries. The captured words, decoder, step laws
and trusted dependencies stay fixed.

[Scatter](Scatter.lean) counts how many times the original keys
target each address. Every untouched cell retains its entire value.
Every other cell receives the original value plus its count modulo
2^32. The two loop proofs project different cursors into this
postcondition. [Join](Join.lean) combines adjacent segments and
permits reordering a segment's destinations with multiplicity.

* `sameRemaining` and `sameRemaining4` start the O2 loop bodies
  with the cursor K would compute at tail setup. Both O2 bodies have
  identical words at different addresses. Neither O2 entry exposes
  such a cursor to its caller. The starting memory is arbitrary under
  `Rights`, which requires valid keys and keys before bins.
* `sameOutput` compares the O2 update loop from zero to the K
  setup and residual given the exact earlier prefix result. The
  latter includes unchanged non-targets. This supplies stability of
  every key. `smallOutput` needs no prefix premise below eight keys.
  `reorderedOutput` allows a prefix schedule with the same multiset
  of destinations. `anyO2Trace` and `anyKTrace` establish the
  pointwise result for each completed trace in the respective models.
* This comparison assumes the grouped K prefix and leaves the
  dispatcher to the next stage. The reordering rule compares
  final memory only. Intermediate observations, access permissions,
  execution cost and the public return are separate questions.

## Grouped updates

Run the three `producer.py` commands above for this stage too.
[Research and scope](../../../../llp/0049.017.014-machine-control-across-languages.research.md#grouped-updates).
This stage contributed to a total of 38 axiom-audited statements
and 74 examples per image. The next stage extends that run.
A live replay re-extracts both archives' contributions from the final
executable and checks the original image digest. Saved evidence
retains the extraction assumption.

* [Mapped](Mapped.lean) constructs the validation, caller, updater
  and peer cuts from four lists of words. `aligned` checks that
  the quoted steps used by the client equal this construction.
  `bound` includes the lengths, call target, O2 initialization and
  the step rules. `whole` runs the [chain](Chain.lean) on those cuts.
* [Segment](Segment.lean) sequences transactions in the same memory.
  [Rows](Rows.lean) binds eight indexed instances to six instructions
  each, with negative and positive displacements. [Groups](Groups.lean)
  proves entry, guard, back edge and exit to scalar setup for every
  allowed length. [Choice](Choice.lean) covers dispatch and combines
  identical destinations into a single addition. [Flow](Flow.lean)
  connects each covered path to a real return sequence.
* [Boundary](Boundary.lean) proves an exact exception on a validated
  packet. For at least 64 keys and max minus min in 1 through 3 the
  main proof reaches updater word 22. `frontier` excludes completion
  via another path. `narrowStart` follows words 22–24 to the start
  of word 104. The vector accumulator itself remains open.
  [Stack](Stack.lean) and [Wrapper](Wrapper.lean)
  account for the private spill, status slot and public frame.
  [Regions](Regions.lean) joins the packet and stack at the report
  cut. Given `Layout`, the store and restoring loads use one memory.
  Earlier cuts in this stage have separate views. These are
  existence proofs with
  observed register projections and explicit interpreter policies.
* The [native test](probe.rs) links the outlined entry and five Rust
  variants, including separate calls and validated unchecked indexing.
  On rejection it requires the exact error and unchanged packet. On success the bin oracle counts all
  keys for each bin and adds modulo 2^32. Counts by path classify
  inputs by the specification. They are not hardware observations.
  The 41 caller words, 184 validator words and all 242 updater words
  must match both layouts. Both caller BL targets must also resolve
  to the expected addresses. The accumulator from word 104 onward
  has native output tests only.

Assume live, initialized, aligned storage and the specified ABI.
The decoder models the D projection only where the updater saves or
restores it. It cannot carry arbitrary live Q registers through a
D load. The O2 result covers the scalar updater from zero. No public
O2 agreement, arbitrary ISA refinement, production selection or
timing result follows.

## Carrying a local step

[Assessment](../../../../llp/0049.017.014-machine-control-across-languages.research.md#carrying-a-local-step).
At this stage the same `producer.py` commands checked 42 named
statements and 93 examples per image. Use the live mode to bind both the K and O2
words to the final executable. The saved replay needs neither compiler.

[LocalStep](LocalStep.lean) takes any instruction graph, fuel, state,
address predicate and replacement memory. The interpreter policy
must satisfy `Traced`. A successful result with a log free of replaced
cells replays with the identical outcome, registers and events, with
the replacement memory still present. The premise covers the entire
history and both members of a pair. It concerns four-byte cell starts.
It says nothing about partially overlapping bytes. A byte request can
terminate this interpreter without performing a memory load.
`explicitHeader` checks that the actual peer agrees with an observer
that rejects these requests, for both initialization and the loop.

[Layers](Layers.lean) applies this rule to O2.
[Carry](Carry.lean) proves it for sequences with a stable packet view
and applies it to the repeated K groups. [Residual](Residual.lean)
preserves the actual last registers of the tail. [WholePath](WholePath.lean)
combines the covered K paths. [Shared](Shared.lean) establishes that
the stack is outside both parts of the validated packet and that the
spill and status stores affect only the stack.

In the generated `shared` theorem, `Chain.Outcome` still covers
incorrect splits and the original projected proof. For valid splits
the added conclusion is rejection or a delivered call with either
the explicit open path or a shared-memory execution of the updater.
The latter includes the actual resumed registers and memory through
the public store, reloads and return. The join still begins **after**
validation. The scalar peer runs separately, starting with the same
packet and saved frame and ending at the same memory before the K
updater reports. The two procedures have different calling conventions.

## One memory at validation

[Assessment](../../../../llp/0049.017.014-machine-control-across-languages.research.md#one-memory-at-validation).
Repeat the same [three commands](#carrying-a-vector-result). The
cumulative check at that stage covered 51 named statements and 113 examples
per linked image. The saved captures and native probe are unchanged.

The generated `unified` theorem requires one initial memory, an
arbitrary register file, vector inputs and `Regions.Layout`. The
caller logs initialization, then applies those stores to the actual
prologue memory. The validator, record writer and subsequent calls
use that memory and its successors. [Writes](Writes.lean) checks
the footprint of successful runs under the write-only policy.
[Stores](Stores.lean) places every recorded field in the frame.
[Report](Report.lean) follows the public error reload, result store,
register restoration and return.

[Unified](Unified.lean) exposes two useful ways to apply the result
for a valid split. Both start with the original input.

* `Outcome.rejects` takes the first bad index as `Producer.Bad`.
  The error is 2 × 2³² plus that index. The packet is unchanged.
  A split past the end has its own branch with error 2³².
* `Outcome.runs` takes `Producer.All` and excludes `Chain.Narrow`.
  The public result is zero. [PacketView](PacketView.lean) gives
  preserved u32 keys and a per-cell count from the input snapshot
  with u32 wrap. The updater returns with the same SP and D8/D9 as
  on entry to that procedure. [Peer](Peer.lean) also supplies a concrete O2
  comparison for any return link. Both O2 cuts must distinguish a
  byte request from a real arrival at the loop. Only the scalar
  update is compared, before K writes its private status.

These statements compose named interpreter executions. Separate
policies still govern calls, returns, scalar observations and
vector operations. Memory is indexed by four-byte cell starts.
The theorem assumes the ABI, initialized storage, alignment and
disjointness. The vector accumulator for valid inputs with at
least 64 keys and a span of 1–3 remains open. The tests exercise
that arm natively. Capture, decoding and the correspondence to
hardware remain outside the Lean guarantee.

## Replaying the first call

[Assessment](../../../../llp/0049.017.014-machine-control-across-languages.research.md#replaying-effects).
Use the [same commands](#carrying-a-vector-result). The cumulative
check now covers 58 named statements and 114 examples per image.
The `skipped` theorem changes one initializer, with SP at 96. A
callback reading address 24 distinguishes zero from the old seven
even though both sequences target the reserved frame.

[Stamp](Stamp.lean) checks the 14 linked caller instructions up
to the first status test, with a normal call abstracted by its
return registers and declared writes. Every outcome carries
`Installed` on the same validator output that feeds the continuation.
The saved registers, initialization and declared edits fit the frame.
[Journal](../Journal.lean) projects that history to the direct memory
result. The listed edits summarize the final record. A validator
implementation may have additional internal reads and stores. The
existence of a compatible callback for one input does not establish
a single implementation on all inputs. Validation under the previous
policies and the open narrow arm retain their limits.
