# Check a result through its K callers

[The two schedules](../lanes/README.md) count the bits in Ibex3
liveness sets. Both call verified machine blocks. The question here
is whether the actual loop visits the right words and uses the right
results, through the public import.

## Replay

Use [the parent setup](../README.md#run) with absolute paths for
`LASER` and `LASER_LEAN_CHECK`. From this directory on Darwin Arm64
with the study toolchain, run

```sh
work=$(mktemp -d)
"$LASER" build ../lanes/read.lsrk --release --prove-asm \
  --asm-only lanes.split,lanes.finish,lanes.mix,lanes.duo,lanes.both \
  --codegen-group lanes,read --symbol-prefix carry_ \
  --value-result read.run,lanes.delayed,read.pair,lanes.paired --value-calls \
  --require-loop-words read.value_pair=lanes.duo@34 \
  --emit-caller read.pair,lanes.checksum,read.run \
  --emit-abi "$work/out" --static-lib "$work/out/lib.a" --json
cat "$work/out/caller.lean" ../lanes/Carry.lean Folds.lean > "$work/Proof.lean"
(cd ../../../../lean/LaserCheck && lean -DwarningAsError=true "$work/Proof.lean")
```

The object demand of 34 instructions is specific to this schedule
and toolchain. The result proof does not depend on that count.
The standalone file `caller.lean` includes the provider's machine
proofs. The build automatically checks substitution through each
requested caller. The last two commands check additional functional
theorems written by the programmer. The build never runs those files.

| Export in request order | Source | Independent functional obligation |
|---|---|---|
| `entry0` | `read.pair` | The paired loop counts all bits, including an odd final row. |
| `entry1` | `lanes.checksum` | Alternating words update two seeds by wrapping addition within each byte. |
| `entry2` | `read.run` | The single-row loop counts the same bits with a different batch size. |

For the two counts, `exact_counts` states equality to a sum of
natural numbers. Inputs are arbitrary lists shorter than 2³²
words containing complete rows. The checksum requires complete
pairs. All three theorems use a bound of one more than the input
length on each invocation of a loop. `none` cannot satisfy them.

## Why two checks

In a scratch copy of [lanes.lsrk](../lanes/lanes.lsrk), change
`d=s.d` to `d=s.c` inside `paired`. Build with the same selection
and a fresh output path, omitting the object size demand. The
machine substitutions still check. [Folds.lean](Folds.lean) no
longer proves the result. Append [Counterexample.lean](Counterexample.lean)
alone to the changed `caller.lean` to prove that the caller returns
zero on a row with exactly one bit set.

The reported graph identity and file digest identify the evidence
to replay. Local function IDs and packet indices follow this build.
A different selection or module order can change the identifiers
used in the proofs. The [compiler regression](../../../../crates/laser-cli/tests/outcomes/caller_equations.rs)
inserts a second forwarding import and replays these same proofs
unchanged. They follow the wrappers and check each guard using
the existing length hypotheses. The translation into Lean, the actual pointer
and ABI behavior, the compiler backend and the final link are outside
the functional theorem. See [the assessment](../../../../llp/0049.012.002-caller-equations.rfc.md#assessment)
for the scope and limitations.
