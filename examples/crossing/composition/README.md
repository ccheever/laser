# Composing checked operations

See [the research](../../../llp/0049.017-composition.research.md)
and [experiment decisions](../../../llp/0049.017.000-open-callers.rfc.md#assessment).
These trials operate on Darwin Arm64. Use the repository toolchain in
`lean/LaserCheck/lean-toolchain`, the LLVM 22 tools on PATH, Python 3
and absolute paths in `LASER` and `LASER_LEAN_CHECK`. The proof
examples use a build of Laser with `--open-calls`.

## Try the exporter

Run from this directory. Choose unused output directories.

```sh
work=$(mktemp -d)
"$LASER" build ../triples/ochre/selected/client.lsrk --release --json \
  --prove-asm --asm-only patch.product --emit-caller client.score,patch.plain \
  --open-calls --emit-abi "$work/model" --static-lib "$work/model/lib.a"
cat "$work/model/caller.lean" Score.lean.in >"$work/Score.lean"
(cd ../../../lean/LaserCheck && lean -DwarningAsError=true "$work/Score.lean")
```

In `caller_model.roots[].open_calls`, find the namespace, then the
fields in traversal order and their providers. Spans count bytes
of lowered source. Each ordinary live root gets its own namespace
under `Laser.Machine.Caller`. Look for `Open.M_client.F_score`,
or `Live.Open.M_client.F_score` when using a model reference.

* `Calls` contains one typed field per static direct use. Loops
  reuse the field. Callers may supply different partial functions
  to two fields even when they point to the same provider.
* `invoke` takes those fields, fuel and the original arguments.
  `actual` supplies each checked provider with the same dispatch
  and enclosing fuel. `binding` proves the ordinary closed entry
  equals this application. No alternate schedule is opened.
* The build replays the generated declarations. The separate
  proof in the second command is the author's responsibility.
  For example, `invalid` and `wiring` characterize malformed
  inputs and whole-record calls independently of the K spelling.
  `worker` proves reduction to a mathematical dot product.
  `correct` connects the selected computation to the score.

The opt-in flag requires a checked K import graph with a reachable
proved provider in every requested root. A selected machine leaf
cannot be opened as a caller. The existing model remains partial.
For the RGB example, read-only u32 words have type `BitVec 32`
and widen before multiplication. The counted loop runs from zero
to a stable slice length. Only modeled arithmetic and statements
are accepted. Iteration fuel pays for the final exit test. Every
callee gets its own bound. Failure is a single `none`. The model
cannot describe pointer identity, partial writes or native timing.
Abstract functions must obey any additional domain or range laws
needed by a client. A Lean `Nat` alone does not enforce u32 range.

The proof [script](replay.py) compares open, ordinary and no-model
builds. It checks the actual scalar selection and the [paired
bitmap client](../bitmap/wide/README.md). It also checks two
forwarders, a [different three-word implementation](triple.in)
and a [narrower binding proof](Narrow.lean.in). The last
[example](Ibex.lean.in) relates two calls through the
[Ibex register-set counter](../../ibex3/bytecode/words.lsrk)
to one traversal for exactly eight words. It replays
negative variants of the open terms. Only comparison inputs
change. The compiled programs stay intact.

```sh
python3 -Bu replay.py build "$work"
python3 -Bu replay.py prove "$work"
python3 -Bu partial.py "$work"
```

[Build observations](evidence/build.txt) and [replays](evidence/results.txt)
include single elapsed times in seconds. Concurrent compiler tests
were running. Do not infer a speed difference from them.
[AliasControl](Alias.lean.in) is deliberately weaker. It checks
only one concrete binding and still passes with swapped slots.
[The partial edit](partial.lsrk) and [its test](partial.py)
illustrate a separate limitation. A caller can read the suffix
after an early stop. The independently checked answer must also
include the correct change count.

## Frozen schedule controls

Reuse [the triples harness and compiler](../triples/README.md).
For this part set `LASER` to the original frozen binary. Use an
empty directory. Compare [new results](evidence/results.csv)
only to candidates in this same run. To keep the harness fixed,
the **fused** slot here holds four sums and the **short** slot
sixteen. Both use the full-dot client with no early return on one
triple. The earlier [original results](../triples/evidence/results.csv)
give those slots different meanings. The assembly, Rust, matched K
and scalar controls stay the same.

```sh
python3 -Bu schedules.py build "$work/bench"
python3 -Bu schedules.py prepare "$work/bench"
python3 -Bu schedules.py measure "$work/bench"
python3 -B schedules.py report "$work/bench"
python3 -B schedules.py report evidence | cmp - evidence/results.csv
```

The [linked listings](evidence/clients.txt) come from
`llvm-objdump -d` on `first0`. The [runner](schedules.py)
resolves one direct call from each new, unused pointer entry to
its own unweighted function before comparing complete object
text to the linked image. Both timed value entries must match
unmodified. No interpretation of the entire vector loop follows
from that check. To replay the negative entry comparison with
the current compiler, run `python3 -B linked_trial.py "$work/bench"`.
