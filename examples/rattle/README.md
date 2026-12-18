# Rattle experiments for Laser K

See [LLP 0050.001](../../llp/0050.001-rattle-lessons-for-laser.research.md).
These are disposable builds against the Ibex3 analyzer at
`3b2d0647aca335cf4da8cc4eff19e0099bf731fa`. The checked K candidate
is [scheduled.lsrk](scheduled.lsrk). Nothing here selects a solver in Ibex3.

## Screen fixed before timing

The decision is whether to pay for confirmation. Use the two actual
apps separately as a rejection screen. They are no longer held out.
A qualifying follow-up would need fresh workloads and the full
[placement protocol](../../llp/0050.001.002-ibex3-speed-trial.rfc.md#decision-rule-for-this-experiment).
No PC-list deployment client was identified. Stop that arm at correctness
and scratch costs. The four-word linear scan is also a correctness control.

Time each prepared corpus with reused, reset outputs, then each complete
liveness computation from analyzed instructions with fresh graph, map
and result allocation, consumption and drop. The primary comparison
pairs the checked K schedule with the tuned safe Rust worker. Both use
the same builder. Prepared calls validate input geometry on both sides.
In integration give Rust credit for the graph its builder already checks.
Also compare to the unchanged shipping computation on its own representation.
Inspect the existing exact loop with and without the two redundant step
checks separately. Use it only to estimate headroom. Do not install the
modified C. Repeat Rust against itself for timer noise.

Run ten new processes per image. Each process pairs twelve batches in
balanced shuffled order, twelve corpus iterations for prepared and two
for integrated. Use the median paired log ratio in each process and
bootstrap the median across processes with 10,000 resamples, seed 17.
Advance only if both integrated upper 95% limits against tuned and
shipping Rust fall below the reciprocal of the largest multiplicative
noise excursion in the respective integrated repeat. Any missed primary
cell leaves adoption open. Report every miss. This single link has no
relocation control. Collect allocation counts and extra peak requested
bytes in a separate instrumented link. Give no speed credit to changing
failure or output semantics.

## Follow-up after the first screen

Separate the first sweep from subsequent sweeps in the same checked K
source and rerun the same tests and comparisons. Keep the same rejection
rule and label this exploratory. Time fresh zeroed versus reused dirty
initialized PC storage as a separate proxy on the same function bodies.
Use one word per byte of input capacity. Read every published start.
Charge the fresh vector on each function and record the largest retained
capacity on reuse. Neither choice can justify replacing a full decoder.

## Review follow-up

Hold the link fixed across both K candidates, then try tracking only
incoming changes for propagation in K and tuned Rust. Every after
change must still affect convergence. Require the original snapshot
tests before repeating the screen. Add the native shipping result
without normalization, tuned Rust with both validation choices, and
the cost of converting shipping results. Preserve the decision rule.

The final diagnostic adds a handwritten C worker behind the same
validating Rust graph adapter, a forced-check arm, and an original
versus bounded decoder comparison with the same retained storage.
The new link repeats the earlier comparisons. Use these as diagnostics
for the measured implementations. None isolates an entire toolchain.

For the last K comparison, run two isolated screens with the same
pairs as the original. First reduce the scratch-zero scan with OR.
Then also call the original proved Arm64 helper on adjacent rows.
Compare each to the paired tuned reference and original exact loop
in its own link. Do not divide estimates across links to claim a win.

## Reproduce

Use an Apple Silicon Mac, Xcode command line tools, LLVM 22, Python
3.9+, Rust 1.100.1 for Laser, Rust 1.99.1 for the host and the Lean
toolchain pinned in this repository. Run from the Laser root with a
sibling Ibex checkout and its pinned Cargo dependencies available
offline. The commands use a clean archive and disposable build trees.
The C guard diagnostic deliberately refuses a different generated C
file. Reinspect both call sites if the lowering changes.

```sh
set -eu
export PATH="/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH"
work=$(mktemp -d)
mkdir "$work/ibex"
git -C ../ibex archive 3b2d0647aca335cf4da8cc4eff19e0099bf731fa | tar -x -C "$work/ibex"
cargo +1.100.1 build --release --locked --bin laser
(cd lean/LaserCheck && lake build)
export LASER_LEAN_CHECK="$PWD/lean/LaserCheck/.lake/build/bin/laser-lean-check"
cd examples/rattle
python3 -B build.py "$work/control" --followup
python3 -B suite.py "$work/control" "$work/ibex" --c
python3 -B results.py "$work/control/screen.txt"
python3 -B audit.py "$work/control"
python3 -B negatives.py "$work/control"
python3 -B proof.py "$work/proof"
for mode in base split followup reduce combined; do
  python3 -B build.py "$work/$mode" "--$mode"
  python3 -B suite.py "$work/$mode" "$work/ibex"
  python3 -B results.py "$work/$mode/screen.txt"
done
python3 -B installed.py "$work/split"
```

The first three commands in the example directory suffice for the
most comprehensive timing comparison. Each build needs a fresh output
directory. Use the recorded logs directly to inspect results without
a build, e.g. `python3 results.py controls.txt`. The historical links
predate later additions to the harness. Their executable and source
digests record the original builds. The commands repeat the comparisons,
with conditional compilation for the later arms. Timings and binary
identities can vary.

| Files, with corresponding memory logs | Mode |
| --- | --- |
| [screen](screen.txt), [memory](memory.txt) | Original schedule |
| [split](split.txt), [memory](split-memory.txt) | Separate first sweep plus PC proxy |
| [paired](paired.txt), [memory](paired-memory.txt) | Follow-up with both schedules, native shipping, validation controls and propagation |
| [controls](controls.txt), [memory](controls-memory.txt) | Follow-up plus handwritten C, forced checks and decoder control |
| [reduce](reduce.txt), [memory](reduce-memory.txt) | OR reduction when checking empty scratch |
| [combined](combined.txt), [memory](combined-memory.txt) | Reduction plus checked inline Arm64 on adjacent rows |

For `ns` lines the fields are corpus, pair name, process, batch,
left nanoseconds and right nanoseconds. The order is reconstructed
from the process ID by [pairs.rs](../ibex3/bytecode/pairs.rs).
In the same harness's memory output, Rust and K mean left and right,
even in same-language pairs. The last two columns count allocation
requests and peak additional live requested bytes.

| Suffix | Left | Right |
| --- | --- | --- |
| rust | tuned Rust | K candidate for this link |
| noise | tuned Rust | same |
| baseline | original exact K | K candidate |
| guard | original exact K | private C guard diagnostic |
| shipping, native | shipping converted, shipping native respectively | K candidate |
| convert | shipping native | shipping converted |
| validate | tuned integrated Rust | same with geometry validation |
| checked | validating Rust | K candidate |
| split | tuned Rust | K with split first sweep |
| delta | Rust propagating incoming changes | K with same rule |
| rchange, kchange | tuned Rust, scheduled K respectively | same language with incoming propagation |
| clang, lowering | validating Rust, handwritten C respectively | handwritten C, scheduled K respectively |
| forced | scheduled K | forced checks |
| decoder | original K with retained storage | bounded K with retained storage |
| pcs | bounded K fresh | bounded K reused |
