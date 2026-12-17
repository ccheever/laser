# Replace the code, keep the result proof

Build two revisions of `read.pair` and `read.checksum` against
the same [old graph](../lanes/read.lsrk). Both use the original
[carry](../lanes/Carry.lean) and [loop](../folds/Folds.lean)
proofs unchanged. The [new result proof](Success.lean) makes
one rewrite per operation. It never names a module index,
function number, packet slot or comparison number.

* [The live entry](read.lsrk) imports the four-word update from
  the [previous extraction](../split/variants.lsrk). The second
  build instead calls `count_batch`, which extracts the inner
  loop. Both stop before a packed byte counter can overflow.
* The other caller can wrap. It imports a two-word result from
  [a different lanes module](lanes.lsrk) and feeds the words
  back through a loop. The same proof interface handles both.

## Reproduce

Use the [Darwin Arm64 setup](../README.md#run) with absolute paths
for `LASER` and `LASER_LEAN_CHECK`. From this directory run

```sh
work=$(mktemp -d)
python3 -Bu check.py "$work/check" --negative
```

[The script](check.py) stages the siblings, compares native plans
and archives with and without the reference, uses the first build's
reference ID for the second, reverses the live roots and comparisons,
then separately replays both mathematical results. The two negative
builds change a field and a guard. To demand an independently recorded
reference from the start, supply `--pin HEX` with the 64 hex digits.
These are the reference IDs from this study.

| Reference and ordered roots | ID |
|---|---|
| `lanes` · `read.pair`, `lanes.checksum`, `read.run` | `da95cc099c90acc4b3d85df57988e0f6cac41af5b4d44df6ab94298e8f21ecb8` |
| `batch` · `read.cleared` | `2c07f4e94a53e71aab6e123c65c35cdf5a24860e30a281bccac6c09cf6722023` |

If a future build reports a different ID, check the old project,
proof generator and toolchain before accepting the replacement.

Here is the proof part of the first build in isolation, without
the experiment's native layout demands.

```sh
mkdir "$work/current"
cp read.lsrk lanes.lsrk ../split/{reduce,variants}.lsrk "$work/current/"
"$LASER" build "$work/current/read.lsrk" --release --prove-asm \
  --model-reference ../lanes/read.lsrk \
  --emit-caller ref.read.pair,ref.lanes.checksum,ref.read.run,read.checksum,read.pair \
  --require-model-eq read.pair=ref.read.pair,read.checksum=ref.lanes.checksum \
  --emit-abi "$work/out" --static-lib "$work/out/lib.a" --json
cat "$work/out/caller.lean" ../lanes/Carry.lean ../folds/Folds.lean Success.lean > "$work/Check.lean"
(cd ../../../../lean/LaserCheck && lean -DwarningAsError=true "$work/Check.lean")
```

## What the build establishes

The reference is a separate K entry checked from source. Only
the current graph participates in native compilation. Reference
mode checks the declared machine alternatives in the old graph.
`--asm-only` and `--asm-for` select live code. A reachability
check still excludes unsupported selected operations from the
caller equations. Numbering and import resolution are local to
each graph. `ref.twice` names the live module `ref`, while
`ref.ref.twice` names its reference counterpart.

List each live root exactly once on the left of `--require-model-eq`.
Use a reference root with identical positional input types and
the same scalar result on the right. Extra frozen roots are
allowed so an old proof can keep its original entry numbers.
The `caller_model.reference` object in `selection.json` lists
the old entry, ordered roots, packet bindings, ID and preparation
time. The current roots and bindings stay on `caller_model`.
The checked rewrite uses the current module and function name.
For example, `Current.M_read.F_pair.agrees` relates the current
function to `Reference.M_read.F_pair`.

The first run discovers an ID. To require the same baseline
on later builds add `--require-model-reference-id HEX`. Keep
the ID with the reviewed reference. Its scope includes the
old sources, generated declarations, library, Lean pin and
reference roots in order. Moving the graph does not change
it. Changing a comment can. The ID excludes the live graph
and which comparisons were requested. Check the mapping in
`model_equalities` as well. Two distinct entry files can
share sibling files. Discovery alone does not protect against
editing both graphs together. Use a separate copy and a pin
when replacing an implementation.

Equality covers optional results in the typed IR model for
all common mathematical loop bounds. It includes precondition
failures and can hold even if both implementations always fail.
Error identity, shared execution budgets, the translation to
Lean, native lowering, ownership outside the modeled inputs
and linked execution remain outside the equality. The compiler
only runs its own generated proof. The final command above
separately establishes success for valid inputs.

## Ibex3

Set `IBEX3` to the [pinned offline tree](../batch/README.md#reproduce-the-study)
for the measurements. The timings include an original K control
as a separate archive with its own symbol prefix. It is absent
from each standalone replacement archive.

```sh
unset CARGO_TARGET_DIR
python3 -Bu check.py "$work/timed" --measure
python3 -B ../lanes/results.py "$work/timed/samples.csv"
python3 -B ../lanes/results.py samples.csv
python3 -Bu empty/emitter.py "$work/emitter"
python3 -B empty/emitter.py
```

[The paired trial](measure.py) compares two independent replacement
libraries with the original count, shipping Rust, equivalent Rust,
and several tuned Rust schedules. It checks all instructions of
both exported operations in each archive and final executable.
See [raw times](samples.csv) and [memory counters](memory.txt).

[The emitter trial](empty/emitter.py) changes the load order and
register assignment of the [empty-set operation](empty/words.lsrk)
in a scratch copy of the [full earlier project](../batch/words.lsrk).
The short [entry](empty/read.lsrk) also works with the same reference
and [functional proof](empty/Emitter.lean). The experiment calls
the checked K operation at four real Ibex3 emitter sites. It compares
every byte of emitted C and times the complete emitter separately
from an [all-sets scan](empty/consumer.rs). See [raw times](empty/samples.csv),
[memory counters](empty/memory.txt) and the [assessment](../../../../llp/0049.012.004-proof-only-reference.rfc.md#assessment).
