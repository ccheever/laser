# Carry values through more than one iteration

[LLP 0049.017.013.006](../../../../llp/0049.017.013.006-groups.rfc.md)
lets the author choose how many consecutive pairs to process at once.
Keep the same [portable Lift](../visit/lift.lsrk). Run the following
with an Arm64 Darwin build and a fresh output path.

```sh
v=examples/crossing/entry
target/debug/laser build "$v/visit/lift.lsrk" --release --prove-asm \
  --machine-entry "$v/groups/lift.lsrm" --observe-values \
  --emit-abi chosen --static-lib chosen/lib.a --json
```

In [Lift](lift.lsrm), the two declarations describe how to recover the
source variable `total` at different points in the same loop.

```text
	group full 8 remaining w1 carry total=v4+%v5
	group tail 1 remaining w1 carry total=w4
```

At `full`, total is the wrapping sum of eight words held in V4 and V5.
The author seeds one lane, subtracts from both vectors, and finally
adds and reduces them. At `tail`, W4 must already hold this sum, even
if zero pairs remain. The source knows nothing about these decisions.
The compiler inserts no load, register move, reduction or cleanup.

* [Three](three.lsrm) uses scalar instructions for three pairs. In
  [Mixed](mixed.lsrm) a call to `difference` survives for the first
  pair in each full group. It uses the [private calling convention](../visit/README.md#write-a-local-procedure).
* [Repair](repair.lsrm) keeps the mask in W5. The additional
  `keep v6=w5` requires all four V6 words to equal W5 at entry and
  on every full backedge. A per-lane zero test controls which values
  change. The first buffer remains read-only.
* [Ribbon](ribbon.lsrm) carries two individual words between groups.
  `prev=v3.s[3]` defines only the high word of V3. The first `ext`
  reads exactly this word and three new samples. Compare [four](four.lsrm)
  and [sixteen](sixteen.lsrm) with the same [source](../values/ribbon.lsrk).
* [Echo](echo.lsrm) overlaps sample arithmetic with a serial feedback
  chain. See the [independent author trial](author.md).

## Write a group

Use [value observation](../values/README.md) in the machine file and
at build time. These examples replace `iterate` with two `group` declarations. Name
the actual test labels, first for 2–16 pairs and then for one. Keep
the same list of carry names at both. W1 counts pairs in these examples.
Use a compare followed by `b.hs` or `b.lo`, or `cbz` or `cbnz` for
the single-pair test. On the miss path for the original length check
neither view is accessible. Use straight paths between the tests,
with unconditional branches, scalar private calls and conditional
selection. Give every instruction a reachable position.

X0 and X2 now point to the next words. Use scaled literal offsets
and advance both by exactly four bytes per consumed pair when
continuing. [Final edits](../returns/README.md) may return directly
once the incoming count equals the number of consumed pairs. Loads and
stores, including both halves of a paired load or store, must fit
in the current group. All reads see preceding stores. Preserve the
result pointer. Keep live words in distinct declared slots. At the
next label no other scratch register or lane is available. Use X0–X15,
V0–V7 or V16–V31 and declare all clobbers including NZCV. Private
scalar calls can retire an entire X alias. A leafless entry needs no
stack. Retained helpers use the existing 16-byte frame. Selection
limits include 256 instruction words per fragment, 1,024 charged
steps and 256 nodes per checked expression. See [joins](../joins/README.md)
for multiple widths and larger procedures.

The export here is `laser_k_groups__laser_lift`. Use the generated
bindings. The host supplies initialized, stable, aligned ordinary
u32 words for both entire spans. Both one-past addresses must fit in
64 bits. All edits are exclusive and disjoint from other views.
Provide a separate aligned writable result even on a miss and a
16-byte-aligned stack with any private frame disjoint from every
view and the result. No concurrent changes, intermediate observers,
faults or device memory. Skipped cells can be read and written back
unchanged. Raw calls require the host to establish these conditions.
For exact access and call order use [strict selection](../visit/README.md).

Check `selection.json` for `group_pairs`, `tail_pairs`, frame,
premises and instruction words. Rerun the build into a second fresh
directory with `--require-linked-entries IMAGE` to demand this
implementation at link time. The check makes no runtime binding claim.

## Reproduce

Use the [Darwin Arm64 prerequisites](../visit/README.md#reproduce)
and Python 3.9 or newer. From the root run

```sh
cargo build --offline -p laser-cli -p laser-ir -p laser-pilot
g=examples/crossing/entry/groups
python3 -B "$g/trial_groups.py"
python3 -B "$g/costs.py" "$g/times.csv"
```

The last command analyzes the checked-in timings. Substitute the
printed temporary directory for `$g` in the CSV path to analyze your
own. Keep the calibration file next to the scored file. Use
`--rounds 0` for checks alone, otherwise a positive multiple of 60.
`LASER_ENTRY_COMPILER` can pin a separate CLI. Preserve the matching
debug libraries under `CARGO_TARGET_DIR`.

[Selection](selection.py) replays Lean, cross-checks the identities of
each source and verifies the exact linked intervals in two object
orders. [The driver](trial_groups.py) also reassembles all eight
schedules through LLVM, retaining unused copies so the linker cannot
discard evidence. It compares the complete authored instruction spans
and changes one word per group in nonexecuted copies. The common
[client](../visit/client.rs) checks results, buffers and canaries
against Pilot and a wide signed oracle. It checks the inverse stencil
for Ribbon and conservation of the stereo pair sum for Echo.

## Read the timings

The [arms](arms.rs) use one indirect C ABI call per buffer. `k` and
`same` share a pointer. `copy` uses identical instructions at another
address. `old` is the previous scalar value implementation. `strict`
keeps the full Lift trace. For Repair, `old` uses selection, `branch`
branches and `add` selects the contribution. For Rust, `rust` is
optimized source, `ordered` uses the original Lift reduction, `select`
uses unconditional Repair stores and `tuned` uses [explicit NEON](tuned.rs).
`scalar` and `simple` disable both vectorizers on the ordinary and
unconditional loops respectively. [Echo](echo.rs) has only ordinary
and scalar Rust. All Rust uses `-O -C target-cpu=native`.

Each row records arm order and elapsed ns in that order for a whole
batch. Reset both buffers outside each timing and check all final
words and the accumulated result afterwards. Size zero means a mix
of lengths 0–21. Otherwise the size is the number of pairs per call.
`repair` uses about 25% zeros, `cluster` a contiguous quarter, `dense`
none. Use one unscored warmup per run. The first 12 calibration rounds
with separate seeds choose a Rust pointer for `repeat` in each image
and case. Calibration is separate from the 60 scored rounds.

[Analysis](costs.py) checks that each scored block uses every arm at
each position once and every ordered distinct adjacent pair once
within rounds. A block spans as many rounds as there are arms.
Ratios below one favor the numerator. Report the median of paired
ratios, the middle 95% of 2,000 medians from whole-block resamples
and the range of block medians. Resampling keeps every round of each
drawn block together. These intervals describe one run with few
blocks. For a win require every block median and the upper interval
endpoint below one against every Rust arm and its repeat in both
images. Median improvement must also exceed 2% and the largest
quartile departure from one of both duplicate ratios. The assembly
copy is a placement diagnostic, with no independent algorithm design.

## Challenge the ordinary Echo result

Run the [follow-up](echo_trial.py) separately with the same compiler.
It keeps the exact K words and uses four Rust schedules with [explicit
chunk widths](unroll.rs). Each one processes the remaining pairs in
order. It repeats the oracle, linked demand and timing checks with
two new images and ten arms. Here `three`, `four`, `six` and `eight`
are Rust. Keep the two timing series separate.

```sh
g=examples/crossing/entry/groups
python3 -B "$g/echo_trial.py"
python3 -B "$g/costs.py" "$g/echo-times.csv"
```

## Keep the initial sum in a scalar

The [seed trial](seed_trial.py) uses the same compiler and sources.
[Scalar-seed Lift](seed_lift.lsrm) and [scalar-seed Repair](seed_repair.lsrm)
use `total=w4+%v4+%v5`. The input stays in W4. The vector sums start
at zero. They reach a temporary scalar and combine with W4 at the
tail. This costs the same number of instructions as inserting the
seed into a lane at entry.

```sh
g=examples/crossing/entry/groups
python3 -B "$g/seed_trial.py"
python3 -B "$g/costs.py" "$g/seed-times.csv"
```

Here `k`, `same` and `copy` use the scalar seed. `previous` is the
original eight-pair vector-seed K schedule. For Lift, `control`
is an assembly copy of `previous`. The same Rust choices, checked
call boundary, input lengths, disjoint calibration seeds and scoring
rule apply. Use `seed-times.csv` and `seed-calibration.csv` together.

To repeat timing of the same images, run this from the root, replacing
`RUN` with the absolute directory printed by `seed_trial.py`. This uses
a new output directory. The checked-in repeat is in [repeat](repeat/).
Both runs use the same input seeds and arm order.

```sh
python3 -B - "$g" RUN <<'PY'
from pathlib import Path
import sys
sys.path.insert(0,sys.argv[1])
from seed_trial import t
from costs import measure, seeded
images = [Path(sys.argv[2])/name for name in ("seed0", "seed1")]
for image in images:
    print(image.name, t.digest(image))
measure(t, images, 60, seeded)
PY
```
