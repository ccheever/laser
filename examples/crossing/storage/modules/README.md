# Composing checked K across sibling files

[Selecting an import](../../../../llp/0049.009.001-selected-imports.rfc.md)
and [keeping a validation](../../../../llp/0049.009.002-edit-validation.rfc.md)
are experimental. This directory contains a small K application
and a replay which also extracts the real
[Ibex3 scan](../../../ibex3/bytecode/scan_checks/compare.py).

## Try it

With a debug compiler, the workspace Lean checker and the repository
Lean toolchain installed, run from the repository root on Darwin Arm64.
Use fresh output paths. The compiler also admits Linux Arm64 for this path.
The replay pins Darwin symbol names, offsets and the Rust toolchain.

```sh
export LASER="$PWD/target/debug/laser"
cd examples/crossing/storage/modules
"$LASER" build batch.lsrk --release --prove-asm --asm-only counts.advance \
  --symbol-prefix trial_ --emit-abi chosen --static-lib chosen/lib.a --json
python3 compare.py trial
python3 compare.py pairs.csv
```

Use `--prove-asm` alone for all declared bodies, or replace both
selection options with `--portable-blocks` for the same checked graph
without any machine bodies. Add `--force-all-checks` to that control
to retain ordinary checks. An imported project requires qualified
`module.function` names even if unique. Use the original unqualified
spelling for a single file.

`selection.json` lists the selected names and the whole proof report
per module. For example, compare the content of `counts.selection.json`
with `counts.selection.lean` and inspect the remaining bounds checks
in `counts.c`. A private function may disappear into its caller.
The archive and source evidence alone cannot establish which final
instructions a host calls.

## What the example checks

[batch.lsrk](batch.lsrk) accepts caller-owned, disjoint writable
arrays. Adding to buckets in [counts.lsrk](counts.lsrk) cannot
change keys. [keys.lsrk](keys.lsrk) receives permission to edit
them even if its current body writes nothing. Delete the indented
second `if not fits` in `batch` to see the stale validation diagnosed.
The compiler requires an immediate guard on the same inputs. The
clause grants no unchecked indexing. Exported `add_batch` retains its
own index check for arbitrary callers.

Totals must have length 256. A bad length or initial key returns zero
without changing either array. On success add `change` to each selected
bucket modulo 2^64, counting duplicate keys. Unless `replace` is the
maximum u32, replace the first key if present. If that edit makes a
key invalid return zero with **both** changes visible. Otherwise
return the length XOR the wrapping sum sampled at the final keys.
The wide counting oracle checks both arrays including sentinels.
The zero result alone does not identify a failure.

## Replay design

[compare.py](compare.py) generates temporary source controls, builds twelve
libraries and calls all of them through the generated safe Rust bindings.
It reuses the linear scan and oracle from the Ibex3 experiment. The
extraction exposes `part` as a public function and keeps `step` private.
The original cut validation, edits, halves, state and machine declaration
stay intact. The linked check requires the precise six words at the
recorded site in `study_part`, tests refusal of one-word differences
in the extracted table, and finds two direct calls from `study_split_scan`.
It inspects one particular executable.

[measure.rs](measure.rs) adds split and fused safe Rust scan controls
and a fused Rust NEON implementation. The `single` K arm calls the imported helper once. The fused loops validate the cut,
which has no externally visible intermediate result. The Rust batch
controls wrap a checked read loan and either reuse it or revalidate.
All use a fixed 256-element array view after the extent check.
The tuned Rust arm also narrows individual keys after checking them.
There is no separate shipping Rust entry for these isolated interfaces.

The first run executes the oracles. In each of 80 fresh timing processes
the harness rotates arm order and alternates direction. Each arm has
a warmup of about 200,000 elements and a timed loop of about six million.
Calls go through the same opaque function-pointer boundary. Timing
includes input validation, the generated wrappers for K, computation
and consumption of the scalar result. Buffer allocation, initialization,
final byte comparisons and the oracles are outside. Splits cycle over all
aligned cuts up to the repetition budget. Batch timings exercise the
common no-replacement path. Repeat updates carry forward. The replacement
path has correctness coverage only.

Read [pairs.csv](pairs.csv) as nanoseconds per invocation. The analysis
reports medians of within-process time ratios and 95% percentile intervals
over 10,000 bootstrap resamples of the paired processes. The Rust units
use 1.99.1, native CPU, optimization level 3, fat LTO and abort on panic.
C units use the ordinary separate `-O3` staged object build. No cross-file
inlining is promised. Code layout, frequency and scheduling can all change
the intervals. These measurements say nothing about integrated Ibex3 parity.
