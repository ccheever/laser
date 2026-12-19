# Replace an imported edit without rebuilding its consumer

[LLP 0049.017.009.000](../../../../llp/0049.017.009.000-call-contracts.rfc.md#assessment)
asks how to separate the proof a caller needs from an author's choice
of implementation.

[The observer](app.lsrk) needs a committed count and the destination
*after* the edit. [A](provider.lsrk) splits the task at a supplied cut.
[B](single.lsrk) checks the same cut and processes the entire input
once. Both turn the worker's pending count into a committed count.
On `[7,0,8,9]` the worker over the whole view returns 3, the provider
returns 1 and the observer returns 7. A reader of the old heap can
silently get a different value even with the correct count.

## Reproduce

Run [the earlier check](../README.md#replay-on-apple-silicon) first
on Apple silicon. Keep its environment, `work` and current directory
(`examples/crossing/resume`). Use absolute paths.

```sh
"$LASER" query region modules/app.lsrk one.lsrm --value-input \
    --caller worker.checked --project-clients provider.split,app.last
python3 -B modules/check.py "$work/bind" "$work/results"
```

The last client names the entry module. List dependencies first.
Call sites are numbered in traversal order **within a client**,
including both worker and other imports. For each site, one of
`_hooks i` or `_imports i` supplies its action. Names are UTF-8 bytes.
`ids` carries the source function ID, lowered span start and end,
and target function ID. IDs are local to a module. They help locate
a regenerated call, and can change after a private edit.

The driver resolves one provider to export the open client. It then
compiles [Consumer](Consumer.lean) in isolation with the generated
quotation, before building any provider proof. Each binding checks the open and closed
commands and site data. The test changes the hook on one open call
while leaving the closed code untouched. [Copy](Copy.lean) asks for
a particular semantics. The generated `Pin.lean` asks for particular
words. Both are additional requirements. Only the flattened control
runs `test-region`. The ordinary imported builds below use portable K.

## Native comparison

Set `BEFORE` to the absolute path of a compiler without the new query
(e.g. built at `317e5d227`). Use Rust 1.99.1 via rustup, LLVM
`llvm-objdump`, Apple Clang and a checkout of Ibex3 with the release
`ibex3c` already built. See the [recorded revision](../../../../llp/0049.017.009-composition-across-modules.research.md#baseline-before-the-swap).
Use the default Cargo target directory for the scratch Rust program.

```sh
unset CARGO_TARGET_DIR RUSTC RUSTDOC
python3 -B modules/measure.py copy "$work/copy" "$work/results" "$BEFORE"
python3 -B modules/measure.py variations "$work/copy"
python3 -B modules/measure.py ibex "$work/pc" "$IBEX"
```

Only the scratch copy of the decoder makes `Boundary` public.
[The independent author's code](observe.lsrk) is copied there.
No production file changes. The driver compares complete scratch
and a canary, including cases where an invalid instruction or an
incomplete instruction wins over exhausted output capacity.

[Samples](data/) are group, paired round, path and nanoseconds per
call (copy) or batch (PCs). `ia` and `ib` are imported A and B.
`la` and `lb` are local, `ra` and `rb` their Rust counterparts.
`ia2` and `k2` repeat the same function as noise controls.
`tuned` fuses copy and observation or uses a byte-width table.
`full` means full traversal for copy and full capacity for PCs.

`copy.csv` and `pc.csv` are the main runs. `earlier.csv` and
`firstpc.csv` retain earlier runs to show between-run variation.
`inline.csv` permits Rust to inline. `lto.csv` recompiles the
imported modules' emitted C with Clang link-time optimization.
`both.csv` varies both together. Each output directory retains
`linked.s`, `samples.csv`, `run.log` and `results.txt`. To recompute
paired intervals, put one CSV in a fresh directory as `samples.csv`
and run `python3 -B modules/measure.py summarize DIRECTORY`.
The cache, scratch files and machine instructions are local to a
run. None of these experiments changes ordinary build selection.

## Reuse and retry

[LLP 0049.017.010](../../../../llp/0049.017.010-composing-verified-programs.research.md#assessment)
extends the same commands above. Use a fresh work directory.
`check.py` compiles [the conditional law](Publish.lean) separately
and checks its axiom reports. The edits include a second import to
an identical provider. Distinct abstract returns expose an accidental
change to the second ordinal even if both providers return equal data.

`measure.py ibex` regenerates the two Ibex3 apps, checks the table
against Rust, reproduces the machine query refusal and tests
[retries](retry.lsrk) on the same storage. It compares the guarded
observation and [direct variants](bounded.lsrk). These variants
preserve the sentinel and scratch contract only. `guard2` repeats
`guard`, `direct` uses the full table and `table` uses the extracted
widths. `bounded` limits stores by both lengths. `advancing` also
uses a guarded modular addition. Rust `flat` and `tuned` observe
a record. `word` and `byte` return the value directly. `limited`
uses the same length bound as K. `abi` and `limit_abi` call the
byte and bounded Rust bodies across a separate object boundary.
Keep the rustup proxies on PATH ahead of an installed toolchain
so the explicit `+1.99.1` arguments select the intended tools.

[Final samples](data/retry-pc.csv) include the independent poisoned
case in setup. [The preceding run](data/retained-pc.csv) has the same
timed arms. The `*-pc.csv` files starting with `direct`, `width`,
`bounded`, `repeat`, `limited`, `subtract`, `advance` and `finish`
are successive development controls. Only `finish` and later use
separate Rust object code for ABI timing. Earlier constant statuses
could disappear. The summarizer also recognizes the removed
subtraction and early-return arms. See [costs and limits](../../../../llp/0049.017.010.001-published-storage.rfc.md#paired-results)
before comparing any columns.

## Typed edit proofs

After the Ibex3 run, use the same environment and the [pinned Lean
toolchain](../../../../lean/LaserCheck/lean-toolchain). The first command
prints the generated document. The second regenerates it in a fresh
directory, including the comparisons and the independent layout data.

```sh
"$LASER" query edit "$work/pc/observe.lsrk" decode.decode_pcs \
    observe.last_pc decode.advancing_last observe.retry --proof-input
python3 -B modules/measure.py proof "$work/proof" "$work/pc"
```

List public K definitions in dependency order and end in the file's
module. Each `open` service parameter stands for one static import site.
The corresponding `closed` term supplies the resolved services. The
exporter accepts read-only byte parameters and one edited u32 slice,
unsigned scalar or flat record results, a subset of word expressions,
checked views and local constant byte tables, counted loops, breaks
and early exits. The [emitter](../../../../crates/laser-cli/src/verify_cmd/edit/body.rs)
defines the exact subset. It rejects unsupported operations before
printing the document. A successful query has made **no proof**.

Read [the cursor](typed/Cursor.lean), [provider](typed/Decoder.lean),
[fused loop](typed/Fused.lean) and [observer](typed/Observe.lean)
in that order. [Retry](typed/Retry.lean) instantiates three calls
on one shared word heap. [Contract](typed/Contract.lean) pins the
metadata, checks widths, proves separation and reuses the observer
with an unrelated [staging function](typed/plate.lsrk).
[Memory](typed/Memory.lean) obtains byte views directly from
successive heaps. [Examples](typed/Examples.lean) exercises changes
to the source, including two writes to the same location. The driver
also runs [arithmetic controls](typed/logic.lsrk) with Pilot and both
native test arms. The universal proofs use the original programs.

The generated equations describe portable typed IR. They assume
live loans, valid view extents and byte separation. They do not
prove the translator, physical ABI, instruction selection or any
linked image. See [the assessment](../../../../llp/0049.017.010.001-published-storage.rfc.md#typed-application-results).

## Linked byte schedules

After `measure.py ibex` above, use the same toolchain and absolute
paths from `examples/crossing/resume`. Use a fresh output directory.

```sh
python3 -B modules/measure.py cursor "$work/cursor" "$work/pc"
python3 -B modules/measure.py cursor-native "$work/cursor-native" "$work/pc"
```

[walk.lsrk](cursor/walk.lsrk) takes the width table as a third
argument. [walk.lsrm](cursor/walk.lsrm) names the physical registers
and gives two indexed byte reads. The inspector reports their roots,
widths and index registers. It does not establish bounds or authorize
selection. [joined.lsrm](cursor/joined.lsrm) changes the loop exit
to use one conditional back edge. [capacity.lsrm](cursor/capacity.lsrm)
tests the remaining trip count before branching on the cursor.
[flags](cursor/flags.lsrm) reuses Z from a W subtraction and
[moved](cursor/moved.lsrm) puts the failure block before the store.

[trial.py](cursor/trial.py) varies three independent choices in the
first file. From left to right the bits in `k101` indicate an early
subtraction, indexing through the saved copy, and an X-register sum.
A zero keeps the original choice. The eight combinations include
the original. Eight additional alternatives bring the
total to sixteen. All keep the same portable K source. [Saved](cursor/saved.lsrm)
uses the copied cursor for indexing and writing. [Recover](cursor/recover.lsrm)
computes the last cursor from the updated cursor and width at exit. [Twice](cursor/twice.lsrm)
uses two copies of the guard and update helpers. [Pair](cursor/pair.lsrm)
reverses the first continuation test to remove the intervening jump.

Each `runN` contains the linked executable, its disassembly, a JSON
record per schedule, a refused mismatch, `Plans.lean`, `positions.csv`,
`samples.csv` and `time.txt`. The driver rechecks each executable
in reverse order and records `repeat.csv` and `repeat.txt`. The
[exits table](data/exits.csv) records ns per paired round
for 25 arms with native tuning of the four external Rust controls.
[Values](data/values.csv) and [native](data/values-native.csv)
preserve the 22-arm comparison at `e74807356`.
[route.csv](data/route.csv) preserves 18 arms at `6b7044b29`. [capacity.csv](data/capacity.csv) preserves the earlier
16-arm run at `e63a207a5`. The driver checks the actual
entry offsets and prints paired ratios for each placement. The compiler build, Lean
and the differential tests run outside the measured inner loop.

[model.py](cursor/model.py) reuses the generic Arm64 declarations
without importing an unrelated word-only application. Its source
sections depend on the current declaration names. [WalkSource](cursor/WalkSource.lean)
relates the typed query to a table-parameterized scan.
[ByteAccess](cursor/ByteAccess.lean) adds a byte step with a range
witness. [Schedule](cursor/Schedule.lean) pins the instructions and
storage relation. [Steps](cursor/Steps.lean), [Advance](cursor/Advance.lean)
and [RunWalk](cursor/RunWalk.lean) check the execution.
[LinkedWalk](cursor/LinkedWalk.lean) states the theorem instantiated
for each linked image. [Controls](cursor/Controls.lean) checks why
adjacent views and a stale snapshot matter.

See [the assessment](../../../../llp/0049.017.010.001-published-storage.rfc.md#linked-byte-results)
for assumptions and costs, and [the frozen follow-up](../../../../llp/0049.017.010.001-published-storage.rfc.md#testing-capacity-first)
for the branch order comparison.

### Changing control flow without a new loop proof

[The trial](../../../../llp/0049.017.010.003-shared-operations.rfc.md#moving-machine-control-flow)
uses the same command and the same compiler. The first nine layouts
still have direct proofs. For three more,
[Relayout](cursor/Relayout.lean) applies [MoveBytes](cursor/MoveBytes.lean)
to the linked `k000` certificate and checks the new frame.
[PlacedWalk](cursor/PlacedWalk.lean) checks code size at the reported
link address. Its write exclusion theorem requires the actual loaded
interval to fit and to be separate from scratch and the output slot.
Read `runN/Plans.lean` for the exact address and word list.
[Refusals](cursor/refusals.py) generates `proof/Wrong.lean` without
executing changed code. The same input can fail against one reference
and succeed against another. A failed search alone gives no verdict
on the algorithm.

### Reusing the result after a register change

The same commands also check [two register choices](../../../../llp/0049.017.010.003-shared-operations.rfc.md#following-values-across-register-choices).
Read `proof/Choices.lean` for the explicit live register pairs
and width premise. [CarryValues](../../entry/CarryValues.lean)
checks those facts on entry and every back edge. It uses the
decoder and [instruction effects](../../entry/Observation.lean)
on both lists of words. [ValueBytes](cursor/ValueBytes.lean)
carries a terminating trace to the other image. The link checks
still require placement and the original register contract.

Each invocation starts in a new directory. Within that invocation
the driver checks the local Lean sources, objects, K sources in
the proof folder and toolchain pin for changes before and after
each `Plans` check. It tests refusal of a changed source and a
changed object separately. See [Rattle's stale import](../../../../llp/0050.001.006-proof-reuse-trial.rfc.md#implementation-decision).
No proof cache is shared between invocations.

[Recovered Rust](cursor/recovered.rs) tries both cursor widths.
`cursor` uses the same CPU defaults as earlier runs.
`cursor-native` applies `-Ctarget-cpu=native` to matched Rust
and both recovery controls, building the latter separately.
It also tunes the [two-copy Rust helper](cursor/twice.rs).
All four linked Rust bodies must match their object words.
The native placements depend on rustc 1.99.1 on the recorded
host. A changed loop offset can stop the experiment. Check the
actual disassembly before adjusting the padding.

### Extracting branches

Use the `cursor-native` command above. Compare
[caller branches](cursor/conditions.lsrm) and
[helper branches](cursor/extract.lsrm) against [recover](cursor/recover.lsrm).
The helper receives explicit labels for failure, full scratch and
the next iteration. It has no implicit knowledge of the caller's
labels. The inspector must report the same edges and memory
operations. All three spellings have to match one linked symbol.
The benchmark counts that symbol once.

[Two copies](cursor/twice.lsrm) must match a [flat control](cursor/flat.lsrm)
in the same way. Read `Choices.lean` in the proof directory for
the loop relation. In `Plans.lean` each `twiceProof` uses the
single-copy `recoverProof`. Then `pairProof` inverts the first
continuation test through the existing route checker. Each
placement has separate final word and address obligations.
[The report](../../../../llp/0049.017.010.002-return-continuations.rfc.md#passing-exits-to-machine-helpers)
records the Rust comparison and evidence limits.

### One observer over words or records

Start with the dense declaration in [walk.lsrk](cursor/walk.lsrk)
and the [two-copy loop](cursor/twice.lsrm). From this directory run

```sh
"$LASER" query entry cursor/walk.lsrk cursor/twice.lsrm --json
```

A machine procedure can place a logical slice in one field of a
local K record with explicit size, alignment and scalar offsets.
Write the placement after the clobbers and before any register bindings.

```
	place pcs=Slot.pc
```

The physical pointer points to the beginning of the first record.
The length is in records. Use `#(sizeof(Slot))` for its byte stride.
Use `#(offsetof(Slot.pc))` for a byte displacement and
`#(log2(alignof(Slot)))` for the alignment's base-two exponent.
You can pass these constants to inline helpers. Inspect the
`placements` array for the parameter, base and count registers, edit
mode and physical fields. Check the expanded instruction rows too.
This command inspects a proposed implementation. It does not certify
that each access hits the requested field. No placed entry is eligible
for ordinary selection or the existing logical proof export.

If the field moves within the record, select the adjustment in
the machine entry block. The caller still passes the original root.

```
	entry:
		comptime if offsetof(Slot.pc)!=0:
			add pcs,pcs,#(offsetof(Slot.pc))
```

For placed entries the inspector accepts up to three independent
comparisons before assigning labels. A missing else emits nothing
on that path. Keep only ordinary instructions inside each arm and
dedent the next label. Inside loops and inline helpers, both arms
are still required. Check `layout_choices` for the selected arms
and `layout_variants_checked` for the number of complete expansions.
All combinations must assemble and pass register and control-flow
checks with the current constants. `layout_scalar_crosschecks`
reports whether the optional whole-procedure scalar encoder also
ran. The first boolean describes the actual expansion. Subsequent
ones follow the ascending bit mask of flipped choices, starting
with the first choice in the low bit. False means skipped. A
disagreement fails inspection. Inspect each actual layout too.

Use a fresh directory after the Ibex3 run, from
`examples/crossing/resume` with `LASER` and `work` as above. Use
Apple silicon, LLVM 22 and the pinned rustup and Lean tools. The
record comparison depends on the direct calls for each layout in the demangled
rustc 1.99.1 output. All executable images stay in the work directory.

```sh
python3 -B modules/measure.py fields "$work/fields" "$work/pc"
python3 -B modules/measure.py field-results modules/data/schedules.csv
python3 -B modules/measure.py field-results modules/data/lanes.csv
python3 -B modules/measure.py field-results modules/data/placements.csv
python3 -B modules/measure.py field-results modules/data/placements-relink.csv
```

Read [Field](cursor/Field.lean) for the relation between abstract and
physical word addresses. [FieldTrace](cursor/FieldTrace.lean) proves
the exact sequence of stores. [ObserveField](cursor/ObserveField.lean)
combines the real typed observer, the BL, an optional private entry
branch, the body and the return to the next instruction. [FieldCases](cursor/FieldCases.lean)
supplies calls with zero through three slots. In the two- and
three-slot examples two writes precede failure. [Entrance](cursor/Entrance.lean)
checks the first instruction. [Embed](cursor/Embed.lean) transports the
loop proof after checking the decoded operations and branch destinations. The generated
`run0/Plans.lean` and `run1/Plans.lean` have the proofs for the two
linked placements. Inspect `bypass/Plans.lean` for a dense entry sent
to a tagged body, an unwanted alternative and a middle-field call
that skips the ADD. `proof/Prefixes.lean` checks missing, altered and
extra instructions against the chosen field. No altered executable runs. `proof/Stride*.log` shows the failed transfer for each wrong
post-increment. [Offset](cursor/offset.lsrm) addresses both records
relative to the root of the pair. [Offsets](../../entry/Offsets.lean)
relates the two cursors. `proof/FirstLane.log`, `SecondLane.log`,
`Swapped.log` and `NextPair.log` show the arithmetic obligations left by
a wrong first or second displacement, reversed locations and a short
advance. `proof/Failure.lean` compares the original consumer
with a fresh one that incorrectly reads an unpublished PC.

[The five placements](cursor/placements.py) use one machine source
per schedule. The driver substitutes the record declaration at the
end of the K file with [two](cursor/tagged.lsrk) or
[three](cursor/triple.lsrk) words. The PC can also go in the
[middle](cursor/middle.lsrk) or [last](cursor/last.lsrk) position.
The driver requires identical quoted
computations. Each placement generates Rust checks on the
[real storage types](cursor/record_slots.rs) and becomes part of
[the Lean statement](cursor/Physical.lean). Look for the result in
`proof/BodyDense.lean` through `proof/BodyLast.lean`.
Each link rechecks the precise bodies, calls, selected branches
and returns. `proof/Stale.log` shows the attempted use of the
tagged proof at a dense call.

[The driver](cursor/fields.py) checks the local text symbols, section
bytes and disassembly. It never exports a record entry with a dense
signature. [The Rust fixture](cursor/records.rs) owns the real
storage and checks full buffers, tags and neighboring canaries. It
supplies a verified module's exact instruction count before timing
the successful consumption pass. The consumer is a checksum. The
half-capacity failure path has no published records to consume.

[Current samples](data/schedules.csv) store each complete rotation block in
one row. The first five columns give link number, process, case,
block and starting order. Each of ten rounds has ten measurements
in execution order, in ns per batch. Rotate the order left one place
after each round. The driver checks that unpacking reproduces the
original stream. [Field order samples](data/lanes.csv) have eight
arms including a padding control. The [previous samples](data/placements.csv) and
[second collection](data/placements-relink.csv) have seven arms,
three layouts and no padding control. The second collection used
an earlier first executable after fresh link checks. Keep the runs
separate. The same command also reads the earlier uncompressed
[five-arm sample](data/fields.csv).

`k` and `k2` repeat the same linked body through an entry branch.
`direct` calls the same post-index body directly. `offset` and
`straight` reach the same offset body through an entry branch and
directly, respectively. For the ten-arm run, each line gives the
selected arm followed by paired percentage changes against each
comparison. Positive numbers mean slower. The `resolved` lines
apply the two-link rule to the unrounded estimates. In the earlier
eight-arm run `pad` calls a separately
checked copy at the same alignment modulo 64 with a NOP at the
front. `native` and `twice` use
inlined Rust with one and two iterations per loop. `matched` and
`pair` use a [separately compiled Rust object](cursor/record_control.rs)
with the same argument and result convention as K. `typed` uses Ibex3's
instruction decoder. Compare within a case and placement. See the
[assessment](../../../../llp/0050.001.008-one-contract-through-linking.rfc.md#one-contract-across-store-schedules)
for assumptions and interpretation.
