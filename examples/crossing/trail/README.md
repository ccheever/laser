# A stateful trial with the compiler and proof library frozen

[LLP 0046.048](../../../llp/0046.048-frozen-trial-loop.rfc.md#trail-rehearsal)
records the conditions. [The common brief](brief.md) defines two
operations over caller-owned storage. This is development evidence.
The [freeze record](freeze.txt) begins with the commit, followed by
the Git trees for examples, crates, Lean and LLPs, in that order.
Build the compiler from that commit with `cargo build --offline -p
laser-cli` and use the pinned Lean checker. Use a fresh output
directory and the arm64 toolchain in the record. No shared proof
library change from this trial belongs in the author kit.

## Exercise the evaluator

From this directory, with Homebrew LLVM 22 first on PATH, use a fresh
temporary directory. The C files form the fixed evaluator. Run the
incorrect control only against the oracle.

```sh
t=$(mktemp -d)
clang -std=c11 -O3 -mcpu=native -DWRONG time.c check.c smoke.c -o "$t/bad"
"$t/bad"   # expected feed mismatch, visit 27, exit 3
clang -O1 -fsanitize=address,undefined -fno-sanitize-recover=all time.c check.c smoke.c -o "$t/test"
"$t/test"
"$t/test" 1 2939190 >/dev/null
python3 -B trial.py "$t/cal" build
python3 -B trial.py "$t/cal" calibrate
python3 -B results.py "$t/cal/calibrate.csv.gz" > "$t/calibration.csv"
```

[The oracle](check.c) keeps an independent logical stack and a physical
shadow. It compares the entire allocation including initialized dead
slots and canaries, read-only input, both results and both statuses
after each call. Each exercise has four feed and fare pairs. The
caller shortens the prefix after the second pair. The explicit masks
and direction bits apply only to the expected storage. The timed driver
never converts an input or a result. Equality of final bytes cannot
exclude a transient read or a same-value store.

[The timing loop](time.c) starts logically empty on each iteration
and intentionally reuses initialized storage. Each process uses one
seed for all candidates. Data-dependent branches can learn this
workload. A pair of passes reverses candidate order. Six trial positions
rotate the initial order. Each block uses both placements of both link
orders. The calibration copy repeats the same entry. The planted control
executes a quarter more work and divides by the original count.

[The launcher](trial.py) checks file digests, local dispatch tables,
link order, symbol positions, text bytes and disassembly. It challenges
the dispatch check with the other feed address. Use `--layout` only
for a different physical mapping. It takes four comma-separated
`backward:mask` pairs in elm, rain, gale, gold order. A separate
[ABI probe](upper.S) sets unspecified upper halves of 32-bit arguments
and tail-calls the unchanged implementation. It stays outside timing.

[The summarizer](results.py) reports each primary (`full=1`) and
each update-only diagnostic (`full=0`). Times are ns for a pair of
updates plus any consumers. A ratio below one favors the first named
arm. The point estimate aggregates paired ratios. It need not be the
ratio of the two displayed median times. The interval resamples
whole blocks, without a claim of independence between blocks or a
correction for selecting across comparisons.

## Locked submissions

All three independent authors chose forward slots with mask zero.
The [portable definition](elm/trail.lsrk), [writer](elm/feed.lsrm),
[consumer](elm/fare.lsrm), [proofs](elm/Facts.lean), [safe Rust](rust/rain.rs),
[tuned Rust](rust/gale.rs) and [Arm64](gold/gold.S) are the locked sources.
The four objects in [build.json](data/build.json) are in elm, rain, gale,
gold order. Each named implementation owns the complete two-call ABI.

Use absolute paths. Place the two kit executables at the root of an
archive of the frozen commit. Use the proof files in that archive.
From this directory run

```sh
t=$(mktemp -d)
bash entries.sh "$kit" "$t"
cmp data/linked.csv "$t/linked/linked.csv"
bash replay.sh "$kit" "$t/linked"
python3 -B trial.py "$t/linked" confirm
python3 -B results.py "$t/linked/confirm.csv.gz" > "$t/results.csv"
python3 -B results.py data/confirm.csv.gz | cmp data/results.csv -
```

[entries.sh](entries.sh) tests portable K separately. The comparison
uses the author's two private implementations wrapped by [words.py](words.py).
The wrapper contributes no executable code. The compiler emits a
diagnostic listing with access bounds, termination and equivalence
outstanding. Its ordinary build refuses the requested entry.
[replay.sh](replay.sh) regenerates the Lean input from each final
executable and compares the two linked bodies. It requires a changed
increment to fail at word 18 without running the changed implementation.
The positive checks include concrete executions. There is no universal
equivalence proof or authorization to ship these words.

The [calibration](data/calibration.csv) uses smoke bodies throughout.
In both that table and the [locked run](data/results.csv), `reps` in
the raw file is the nominal repetition count. `actual_reps` and
`ref_reps` in the tables count calls to the two-batch operation per
pass. `extra` does a quarter more work. Its `ns` includes that extra
work per nominal operation so the planted ratio is visible. Use
`ns * ref_reps / actual_reps` for its time per executed operation.
The raw files preserve the placement, pass, order, block and seed.
The [linked extents](data/linked.csv) can include padding. Gale's
consumer includes four bytes of padding in the first order.

## Replaying the winning schedule after disclosure

Use the same `kit` and `t` after `entries.sh` above. The two
[direct](transfer/feed.lsrm) [transcriptions](transfer/fare.lsrm)
are refusal tests. [The rebuild](transfer/rebuild.sh) checks both
diagnostics and then assembles the inspector output from the
[adjusted writer](transfer/adjust-feed.lsrm) and
[adjusted consumer](transfer/adjust-fare.lsrm). It checks those
words against each of four links. Generating a Lean input checks
the requested words and locations. It leaves the proof obligations
open.

```sh
bash transfer/rebuild.sh "$kit" "$t"
for mode in adjust portable; do
    python3 -B trial.py "$t/$mode" confirm
    python3 -B results.py "$t/$mode/confirm.csv.gz" > "$t/$mode/results.csv"
done
```

The same `elm` label now means either the adjusted private entry
or the original portable K compiled through the ordinary native
path. Each comparison includes all three original rival objects.
The order, placements, seeds and repetition counts follow the same
plan. Link addresses can change. Interpret ratios within a run.
The replay author knew the winning implementation and the timing
results. Neither replay counts as an independent success.

The [portable run](data/portable/results.csv) passed timing controls.
The [adjusted run](data/adjust/results.csv) failed three duplicate
checks. The full [assessment](../../../llp/0046.048-frozen-trial-loop.rfc.md#replaying-the-arm64-design-in-k)
retains those comparisons for diagnosis only.

## Proving the original pair after disclosure

After `replay.sh` above, use a fresh `*-ranked` directory for
each link. [ranked.sh](ranked.sh) creates these directories and
regenerates each input with the frozen compiler. It compares
that input against the frozen replay before loading the new
proof library from this checkout.

```sh
bash ranked.sh "$kit" "$t/linked"
```

[The pair theorem](proof/Trail.lean) starts the writer with
arbitrary readable IDs, a live prefix, disjoint regions and two
result slots. It relates every ordered write and the packed
result to portable K. The reader receives the new low word and
the same storage. [The receipt](proof/Receipt.lean) states what
the caller can still read after publishing the sum. Both error
paths have separate theorems. [The sample](proof/ClientTests.lean)
gets 27 from the general result, including the overwritten append.

The [assessment](../../../llp/0049.017.010.003-shared-operations.rfc.md#a-ranked-rule-at-loop-headers)
explains the assumptions. The proof targets the original private
entries, before the schedule replay. It assumes a caller that
supplies the right reader arguments. It grants no ordinary build
permission and no score to the frozen author.

## Checking the caller and a second visit

After `entries.sh`, point `current` at the directory with
`laser` and `laser-lean-check` from a281de46c or a compatible
later build. Keep `t` from the locked submissions. Each command needs a fresh
`charge-<case>` subdirectory name under `t`.

```sh
bash charge/replay.sh "$current" "$t" cell
bash charge/replay.sh "$current" "$t" reg
bash charge/replay.sh "$current" "$t" clear-cell
bash charge/replay.sh "$current" "$t" clear-reg
```

The [portable wrapper](charge/charge.part) composes the two
unchanged functions and specifies the 16-byte receipt. The
[memory](charge/cell.lsrm) and [register](charge/reg.lsrm)
callers differ in where they obtain the new live length.
[Clang's control](charge/control.S) supplies the relocations.
The K inspector checks the linked instructions, including
the two call destinations. The driver also requires the
opposite declaration to fail against the same image.

The last two runs above clear w6 **only** after the writer has stored
the correct rejection result. The slot caller still works.
The register caller passes the structural check. [Lean](charge/Refusal.lean)
computes the wrong result on a capacity of three with four
entries claimed. The script requires the forwarding proof to
fail and never runs that caller.

[The common proof](charge/BridgeCalls.lean) runs the machine
caller and carries a result through both entries. The
[normal case](charge/Through.lean) establishes what remains
readable. The [error case](charge/Reject.lean) requires no
input cells. [Two visits](charge/Twice.lean) change just the
first two input words and use the previous receipt and buffer.
The [native comparison](charge/compare.c) has six arms and
an independent C model. Its last build instruments the driver
only. See [the assessment](../../../llp/0049.019.007-linked-callers.rfc.md#trail-caller)
for what the proofs cover and what remains open.

### Replaying the handoff matrix

Run the four cases above and these eight in the same directory.

```sh
for kind in next copy-cell copy-reg copy-next lost-cell lost-reg upper-reg one-cell
do
    bash charge/replay.sh "$current" "$t" "$kind" || exit 1
done
```

Each run produces a separate linked image, `Image.lean`, per-module
logs and the specific `Request.lean`. The route is the source of
the low word. `next` reads x7. `copy-` moves the writer result
into x7 and clears w6 on both paths. `lost-` clears the slot base
only on rejection. `upper-` clears the upper half of x6 there and
`one-` leaves 1 in w6. Each changed writer lives in the output
directory. The original entries and their score stay fixed.

Expect `next`, `copy-reg` and `clear-reg` to refuse delivery.
Both `lost-` cases must refuse arrival. Each of those five builds
requires a kernel-checked impossibility proof and checks the
independent obligation. `Forward.log` in these directories is an
intentional failed attempt to prove the impossible claim. The
other seven run the native comparison twice.

See the [decision](../../../llp/0049.017.011-composition-by-contract.rfc.md#trial-and-disposition)
and [recorded output](data/handoff.txt.gz). Use
`gzip -dc data/handoff.txt.gz` to read the logs, differences
from the original fixtures and linked caller words. The x7 freeze
describes commit `ff1364fc9`. Check it against that tree. Later
provider work refactored the proof files.

```sh
# From the repository root
d=$(mktemp -d)
git archive ff1364fc9 examples/crossing/trail/{charge,proof,data/handoff-freeze.txt} | tar -x -C "$d"
(cd "$d" && shasum -a 256 -c examples/crossing/trail/data/handoff-freeze.txt)
```

### Switching writers between visits

After `entries.sh`, run this from `examples/crossing/trail` with the
same `current` and `t` as above. Use a fresh `$t/switch` directory name.

```sh
bash switch/replay.sh "$current" "$t"
gzip -dc data/switch.txt.gz
```

[The new writer](switch/feed.lsrm) keeps the last ID in w7 after
an append. [The proof](switch/Cached.lean) must connect that value
to the store before the next comparison can skip its load.
[The client](charge/Twice.lean) consumes a prefix, three ID facts
and the memory footprint. [The joint check](switch/Joint.lean)
passes the original writer's memory to the second caller in one
linked image. [Two further cases](switch/Hot.lean) append once or
twice and check the ordered writes, even to vacated slots.

The inspection command emits one caller at a time. [Staging](switch/stage.py)
compares the exported portable definitions apart from the writer
name, then scopes two independent copies of the proofs. Each checks
its own binding. A declaration for the wrong call must fail.
The count-copy variant runs only in the model.

The native driver compares the original and replacement paths,
including a switch only on visit two, against a C reference, two
Rust entries, handwritten Arm64 and portable K. Only the C driver
is instrumented in the second link. See the
[scope and decision](../../../llp/0049.017.011-composition-by-contract.rfc.md#provider-substitution).

### Checking the consumer once

From the same directory, use the same kit and object directory after
`entries.sh`. Leave `$t/open` free. This Arm64 development replay also
uses Python's `blake3` package to identify the optimized executable
independently of the K inspector. For example, with a temporary environment
outside the checkout, run

```sh
python3 -m venv "$t/venv"
"$t/venv/bin/python3" -m pip install blake3==1.0.10
PATH="$t/venv/bin:$PATH" bash open/replay.sh "$current" "$t"
gzip -dc data/open.txt.gz
```

[The shared client](open/Application.lean) sees the two portable K
definitions, a contract and proofs supplied as arguments. It checks
the ordered edits, the price and the prefix available to the next
call. [The example](open/Sample.lean) starts with no initialized
trail cells and drains and refills the same buffer. Removing an
overwritten edit preserves final memory and fails this check.

[The script](open/replay.sh) builds the consumer once and moves the
source out of the import path. [Each binding](open/bind.sh) checks
a fresh link with two writers and one reader. The cached writer
returns the packet in x6 in the first link. In the second it copies
to x7 and clears w6 on both exits. Check `open/core/imports`,
`open/{x6,x7}/imports` and `open/{x6,x7}/reused` under `$t` for
dependencies and artifact reuse. The `bytes` file beside each
binding records [the independent comparisons](open/check.py).
[The result](open/Bound.lean) covers any finite schedule of these
two implementations within one image. The host chooses the schedule
and replaces the input. See the [scope and decision](../../../llp/0049.017.011-composition-by-contract.rfc.md#checking-the-consumer-once).

### Checking the K caller

After `open/replay.sh`, keep `$t/open` and the four comparison objects
in place. Leave `$t/settle` free. Use a current compiler build in
`$current` and the Python environment above. From `examples/crossing/trail`
run

```sh
PATH="$t/venv/bin:$PATH" bash compose/replay.sh "$current" "$t"
gzip -dc data/compose.txt.gz
```

[The K client](compose/settle.part) chooses a writer, consumes its
receipt and returns the price and live count in a single word.
[The inspection](../entry/README.md#following-a-k-call-through-a-record-result)
tracks calls to `feed`, `refill` and `fare`. The [client proof](compose/Use.lean)
is shared by two original and two fresh bindings. The script checks
where Lean resolved each import, including the replay after extracting
a private helper. [The controls](compose/controls.py) check specific
differences in the call trace, result or field offsets.

The new native K client runs as a separate comparison arm. The
linked instruction checks cover two callers, two writers and one
reader. The client selector and final packing are covered by the
source proof and native tests. See the [claim and limits](../../../llp/0049.017.011-composition-by-contract.rfc.md#checking-the-k-caller).

### Following the outer call

After `compose/replay.sh`, leave `$t/outer` free. From this directory
use the current compiler and the same Python environment. The
comparison also needs rustc 1.99.1. Run the timing commands after the
two links and their checks finish.

```sh
PATH="$t/venv/bin:$PATH" bash wrap/replay.sh "$current" "$t"
for route in x6 x7; do
    "$t/outer/$route/joint" paired > "$t/$route.csv"
done
python3 wrap/report.py "$t/x6.csv" "$t/x7.csv"
gzip -dc data/outer.txt.gz
```

[The outer K procedure](wrap/settle.lsrm) branches, lends a private
receipt to one of two callees, reads it and publishes the result.
[The script](wrap/build.sh) asks for a [graph listing](../entry/README.md#inspecting-a-machine-caller-and-its-helpers)
and links it for this experiment only. The x7 link also reverses the
procedure order. Inspect `plan.json`, `linked.json`, `linked.txt` and
`ImageData.lean` under each route. [The comparison](wrap/listing.py)
checks the symbols, file bytes, disassembly and target of every
external branch. [The proofs](wrap/Final.lean) relate the decoded
outer words to the quoted source and the existing two provider proofs.
[The controls](wrap/variants.py) change the source declarations only.
None of the alternative programs is executed.

Each timing measures two visits, with the second consuming the live
count from the first. [The driver](wrap/paired.c) compares the linked
K graph, ordinary native K, C calling the same two K helpers, C calling
handwritten Arm64, and [two inlined Rust strategies](wrap/paired.rs).
The report gives nanoseconds per pair and median paired time ratios.
A ratio above one means the linked K graph took longer. See the
[assessment and limits](../../../llp/0049.017.011-composition-by-contract.rfc.md#following-the-outer-call).

### Replacing the reader

Keep `$t/outer`, `$t/settle`, `$t/open` and the comparison objects from
the preceding steps. Leave `$t/vector` free. Use the same compiler and
the same Python environment. From this directory run

```sh
PATH="$t/venv/bin:$PATH" bash vector/replay.sh "$current" "$t"
python3 -B vector/paired.py data/vector.jsonl.gz
gzip -dc data/vector.txt.gz
```

The first command builds, checks and times four fresh links. It
reuses the scalar trial's portable K definition, Rust library, inputs
and compiled consumers. The second command recomputes the published
statistics from the archived batches with only the Python standard
library. The third shows the proof logs, disassembly, digests, earlier
attempts and the final report.

[The K reader](vector/fare.lsrm) processes sixteen words, then four,
then single words. [Its proof](vector/Blocks.lean) replaces the
private `ScalarEntry` section of [the original proof](proof/Fare.lean)
during staging. The scalar tail proof and `agrees` are shared.
[Four controls](vector/Controls.lean) exhibit specific wrong answers
in the instruction model. Only the unmodified programs are linked
and executed.

[The layout check](vector/positions.py) compares two copies of the
call graph. The reader implementations swap slots across two images
for each register choice. [The measurements](vector/paired.py)
pair results by input across successive launches in both orders.
`ratio_same` compares the new and old reader at the same address.
The remaining ratios use the named competitor in the same image,
so `previous` compares different addresses. All ratios divide the
new time by the control time. See [the decision and limitations](../../../llp/0049.017.011-composition-by-contract.rfc.md#replacing-the-reader).

### Replacing the writer

After completing the reader replay, leave `$t/batch` free. Run

```sh
PATH="$t/venv/bin:$PATH" bash vector/replay.sh "$current" "$t" batch
python3 -B vector/paired.py batch data/batch.jsonl.gz
gzip -dc data/batch.txt.gz
```

The first command uses the preceding reader links as controls and
adds a [matching Rust algorithm](batch/matched.rs). The second
recomputes the archived results. The third prints the proof logs,
disassembly, input identities and measurements.

[Feed](batch/feed.lsrm) falls through to a two-word store.
[Refill](batch/refill.lsrm) advances the cursor earlier and falls
through to cancellation. Both use the same [proof](batch/Pairs.lean).
It replaces only `SingleWriter` in the private [scalar proof](proof/FeedMachine.lean).
Both fall back to the scalar loop when fewer than two input words
or two guaranteed free cells remain. Near capacity a matching input
can still remove the live top.

`writer` measures two writer calls and consumes both packets.
`paired` measures two whole visits, including the reader. Both use
the same input split and storage. As above, `ratio_same` compares
the new K implementation with the preceding K implementation at
the same address. For the comparator columns see the
[assessment](../../../llp/0049.017.011-composition-by-contract.rfc.md#replacing-the-writer).
[Both missing-write controls](batch/Controls.lean) run only in the model.

### Carrying state through blocks

Keep the preceding links and leave `$t/wide` free. The four-input
trial uses the two-input writers as its baseline. From this directory
run

```sh
PATH="$t/venv/bin:$PATH" bash vector/replay.sh "$current" "$t" wide
python3 -B vector/paired.py wide data/wide.jsonl.gz
gzip -dc data/wide.txt.gz
```

[Feed](wide/feed.lsrm) takes the fallthrough path for distinct inputs
and [refill](wide/refill.lsrm) for a cancelling pair. They share
[one private proof](wide/Four.lean) of the register holding the live
top. Both the two-input and four-input proofs use [the same runner](batch/Pairs.lean)
to connect successive groups to the portable K program. [The controls](wide/Controls.lean)
exercise a stale top, a missing write and a pop that the fast path
mistakes for an append.

In the report, `previous` is the preceding K algorithm at another
address. Use `ratio_same` to compare K at the same address. `matched`
retains the earlier two-input Rust comparison. `four` runs the
[corresponding four-input Rust algorithm](wide/four.rs). `tuned`
is Gale. [The retained version](wide/retain.py) forces both writes
on its double-cancellation path. The raw batches record the timed
order for each task. The analysis checks the permutations and
matches the order within each crossover pair. Each implementation
runs in every timed slot three times and immediately precedes
each other implementation three times within a task. The ten
directly measured Rust and assembly symbols must have identical
addresses and disassembly words across all four links. The
[assessment](../../../llp/0049.017.011-composition-by-contract.rfc.md#carrying-state-through-blocks)
records the comparison limits.

### Consume a pop after two appends

Keep the preceding builds and leave `$t/step` free. From this
directory run

```sh
PATH="$t/venv/bin:$PATH" bash vector/replay.sh "$current" "$t" step
python3 -B vector/paired.py step data/step.jsonl.gz
gzip -dc data/step.txt.gz
```

[Feed](step/feed.lsrm) and [refill](step/refill.lsrm) can resume
after three inputs. [The proof](wide/Four.lean) also covers their
predecessors. It uses [the read rule](../entry/ForwardReads.lean)
and [a shared pop after a prefix](batch/Pairs.lean). See
[the controls](step/Pop.lean) for equal final memory with different
edits and a stale top that changes the answer.

Here `previous` is four-input K, `step` is Rust with the new branch
and `four` is Rust without it. Use `ratio_same` for the comparison
with previous K at the same address. The separate instrumented
driver also runs every split of eight inputs over three values
from four initial states. Those cases have no timing claim.

For the [Ibex3 transfer](../../../llp/0049.017.011-composition-by-contract.rfc.md#transfer-to-ibex3)
use the [decoder replay](../resume/modules/README.md#native-comparison).
To recompute its field results, decompress `data/step-fields.csv.gz`
and pass the CSV path to `python3 -B ../resume/modules/measure.py field-results`
with `LASER` set to the compiler path.

### Reusing a loop before linking

For `batch`, `wide` and `step`, the commands above run
[the loop build](batch/loops.sh) once per experiment before either
placement. They require a fresh output directory on one filesystem
with hard links. No additional command or cache setup is needed.

- `loops/source/` contains the quotes, generated proofs and a
  changed portable program. `loops/compiled` records the artifacts.
- Each link's `imports` lists the inodes it consumed. The four links
  use the same objects for each schedule. The linked entry, exit,
  caller and image checks run each time.
- [Changed](batch/Changed.lean) alters the portable answer while
  holding the machine code fixed. [Boundaries](batch/Boundaries.lean)
  checks edits inside and outside the fragment. These variants execute
  only in Lean.

To measure just the binding step, copy `elm.lean`, `fir.lean`, `joint`
and `linked.txt` from a finished link into an empty sibling directory
under the same placement. From here, with `dir` absolute, run

```sh
/usr/bin/time -lp bash open/bind.sh "$dir" x7 step
```

Use `x6` for a link with the original return. Count the loop build
separately. Read the process results and binding checks with
`gzip -dc data/loops.txt.gz`. The [assessment](../../../llp/0049.017.011-composition-by-contract.rfc.md#reusing-a-loop-before-linking)
gives the comparison and limits.

### Reusing the induction across branches

In `wide` and `step` the second proof now imports the first. The
[adapter](batch/Redirect.lean) uses [a checked branch relation](../entry/MoveCut.lean)
and the same entry invariant. For `batch` see the
[transfer across data operations](#moving-data-across-branches) below.
In `step`, [a third schedule](step/reordered.lsrm)
moves both boundaries. [Moved](step/Moved.lean) checks that
transfer and three refusals on the unlinked quote. Only the
first two modules enter the normal links.

Read the [assessment](../../../llp/0049.017.011-composition-by-contract.rfc.md#moving-blocks-between-proved-boundaries)
and recompute the timings with

```sh
gzip -dc data/routes.txt.gz
python3 -B vector/paired.py step data/reordered.jsonl.gz
```

For an optional linked replay, use two copies of this source
tree at the same revision. Keep the first `step` build as
`$objects/step`. In the disposable second copy, replace
`step/refill.lsrm` with `step/reordered.lsrm`. From that copy's
Trail directory, use a fresh absolute output path `$second` and
the same kit, Lean version and Python environment as above.

```bash
set -eu
mkdir "$second"
for item in open outer settle batch gold.o rain.o vector wide;do
    ln -s "$objects/$item" "$second/$item"
done
bash vector/replay.sh "$current" "$second" step
```

That reproduces the second graph and the address checks. To
bind those four linked images to the **original** compiled
induction, set `fresh` to a new absolute path on the same
filesystem. Run the following in Bash from the first Trail
directory with Lean 4.36.0. This rebuilds only the second loop
module and the per-link bindings. The full replay above also
checks the outer caller and runs the native comparisons.

```bash
set -euo pipefail
mkdir "$fresh" "$fresh/loops"
core="$objects/open/core"
lib="$objects/step/loops"
alt="$second/step/loops"
scripts="$PWD/open"
(cd "$lib"; shasum -a 256 -c compiled)
(
    cd "$fresh/loops"
    export LEAN_PATH=.:$core
    cmp "$lib/source/reordered.quote" "$alt/source/refill.quote"
    cmp "$lib/order" "$alt/order"
    cp "$lib/order" .
    for m in $(cat order);do
        if [[ $m == FirLoop ]];then
            cp "$alt/source/FirLoop.lean" .
            lean -j2 -M2400 -DwarningAsError=true -o FirLoop.olean FirLoop.lean > FirLoop.log
            cmp FirLoop.log "$lib/FirLoop.log"
        else
            cmp "$lib/source/$m.lean" "$alt/source/$m.lean"
            cp "$lib/source/$m.lean" .
            ln "$lib/$m.olean" .
        fi
    done
    python3 -B "$scripts/audit.py" "$core" $(cat order) > imports
    mkdir source
    mv ./*.lean source/
    shasum -a 256 ./*.olean order > compiled
)
for place in front back;do
    mkdir "$fresh/$place"
    ln -s "$core" "$fresh/$place/core"
    for r in x6 x7;do
        src="$second/step/$place/$r"
        dst="$fresh/$place/$r"
        mkdir "$dst"
        cp "$src/"{elm.lean,fir.lean,joint,linked.txt} "$dst"
        bash open/bind.sh "$dst" "$r" step
        cmp "$src/bytes" "$dst/bytes"
        cmp "$src/Bound.log" "$dst/Bound.log"
        test "$dst/ElmLoop.olean" -ef "$lib/ElmLoop.olean"
    done
done
```

### Moving data across branches

After the `batch` replay, keep its directory intact. This optional
experiment changes the ordering of the SIMD reader in the two
visits. From this directory run

```sh
PATH="$t/venv/bin:$PATH" bash vector/replay.sh "$current" "$t" early
python3 -B vector/paired.py early data/early.jsonl.gz
gzip -dc data/early.txt.gz
```

The first command extends the existing proof library with
[one reader](batch/early.lsrm), checks four freshly linked
images and collects timings. The last two reproduce the recorded
statistics and display the proof and placement evidence.

1. In K, mark corresponding boundaries. Here `combine16` and `combine4`
   follow the last load on each path. Move scalar arithmetic and the
   comparison ahead of the vector operations. Keep the branch after them.
2. In [ReaderSchedule](batch/ReaderSchedule.lean) pair these labels
   and the return points. [Reschedule](batch/Reschedule.lean) uses
   the same rule to move the writer's count update across a branch.
   The bound on `align_blocks` counts instructions between boundaries
   including the branch. It puts no limit on loop iterations.
3. Inspect `batch/loops/FirLoop.log` and `early/loops/Early.log`.
   The diagnostic gives zero-based word positions, starting at
   entry, and the first differing operations as decimal words.
   These differences need a proof. Matching flags, register banks,
   continuation and ordered edits can discharge it automatically.
   See [writer](batch/RegionTests.lean) and
   [reader](batch/ReaderTests.lean) counterexamples.
4. Check the link's `ElmFare.log`, `Bound.log` and `Witness.log`.
   A local comparison says nothing about whether the executable
   actually calls that reader. The [assessment](../../../llp/0049.017.011-composition-by-contract.rfc.md#moving-data-across-branches)
   explains what is checked and why the earlier reader remains the control.

### Restoring room after a pop

To run the independent author's [two writers](reopen/) after
`batch`, keep the `batch` directory on the same file system. Run

```sh
PATH="$t/venv/bin:$PATH" bash vector/replay.sh "$current" "$t" reopen
python3 -B vector/paired.py reopen data/reopen.jsonl.gz
gzip -dc data/reopen.txt.gz
```

The first command builds fresh writer proofs, reuses the other
compiled modules from `batch` and checks four new programs. The
second recomputes the recorded statistics. The third prints the
author's account and checks, the import records, disassembly,
negative controls and measurements. The author's paths in that
account are relative to the private kit. See the
[assessment](../../../llp/0049.017.011-composition-by-contract.rfc.md#restoring-room-after-a-pop)
for the mapping to this tree.

The `writer` and `paired` rows use the original tasks. Their
`tight-` counterparts start the second visit with a full
destination. [Four additional families](reopen/tasks.h) cover
draining and refilling, repeated cancellation, a bounded random
walk and alternating pairs of removals and appends. For each
workload `ratio_same` compares the new writer against `batch` at
matching addresses. The `renew` column is [policy-matched Rust](reopen/renew.rs).
`tuned`, `four` and `retained` are the three existing Rust controls.
`gold` uses the independent assembly entries.

[Eligible](reopen/Eligible.lean) checks which instruction is
reached under the loop invariant. [Recovery](reopen/Recovery.lean)
shows why testing results alone can miss a failure to reopen.
Read the two logs under each placement and register choice.
These checks apply to the inspected programs. Ordinary builds
still use the portable implementation.

To compare [pair first](reopen/pairFirst.lsrm) against both
controls, use absolute paths for `current` and `t`. From this
directory run the following after the commands above.

```sh
python3 -B reopen/layout.py "$t" "$t/layout" reopen
(cd "$t/layout/src/examples/crossing/trail" &&
    PATH="$t/venv/bin:$PATH" bash vector/replay.sh "$current" "$t/layout" reopen layout)
python3 -B reopen/layout.py "$t" "$t/revised" batch
(cd "$t/revised/src/examples/crossing/trail" &&
    PATH="$t/venv/bin:$PATH" bash vector/replay.sh "$current" "$t/revised" reopen)
```

The first replay holds `feed` fixed and changes the block order and
branch direction in `refill`. The second compares both new writers
directly with `batch`. In each copy, `reopen/refill.lsrm` contains
the new layout and `batch/` holds the control writers. Both use
the same `reopen` statistics format. Recompute the recorded results
and inspect the listings and proof logs with

```sh
python3 -B vector/paired.py reopen data/reopen-layout.jsonl.gz
python3 -B vector/paired.py reopen data/reopen-revised.jsonl.gz
gzip -dc data/reopen-layout.txt.gz
```

The records keep the order used in each trial. The original
negative tests named word positions. The replay now obtains the
entry positions from labels in both layouts. See `CheckMotion.lean`
in the archive for the earlier versions.

### Carrying the cache through every edge

The [incremental writers](increment/) update the previous end
instead of subtracting the live count again. An [independent
version](increment/shared/) shares one update block between
cancellation and both pop paths. See the
[proof and assessment](../../../llp/0049.017.011-composition-by-contract.rfc.md#carrying-the-cache-through-every-edge).

Run after `batch`, `reopen` and the direct pair-first replay
in `$t/revised`, on the same file system. The first replay uses
the pair-first implementation as its control. The next two use
`batch`. Each uses the same proof files and the
[incremental Rust policy](increment/renew.rs) in the `renew` column.

```sh
python3 -B reopen/layout.py "$t/revised" "$t/policy" pairFirst increment
python3 -B reopen/layout.py "$t" "$t/baseline" batch increment
python3 -B reopen/layout.py "$t" "$t/shared" batch shared
for run in policy baseline shared; do
    dst="$t/$run"
    (cd "$dst/src/examples/crossing/trail" &&
        PATH="$t/venv/bin:$PATH" bash vector/replay.sh "$current" "$dst" reopen) || exit 1
done
python3 -B increment/compare.py "$t" "$t/revised" "$t/policy" "$t/baseline" "$t/shared"
```

The [comparison](increment/compare.py) checks both generated loop
proofs across all five builds. It allows the three literal lists
containing the K instructions, label positions and names to vary.
It requires the inherited proof objects to be the same files.
Use the per-link `Bound.log`, `Eligible.log` and `Edges.log` for
the linked checks. The two new writers' `program.S` files retain
the exact requested bodies. The comparison harness pads the
shorter body after return in `previous.S` or `candidate.S`.

To replay the archived statistics and inspect the proof and
independent author records, run

```sh
for run in policy baseline shared; do
    python3 -B vector/paired.py reopen "data/increment-$run.jsonl.gz" || exit 1
done
gzip -dc data/increment.txt.gz
```
