# Check what an Arm64 loop actually computed

Read [the decision and assumptions](../../../llp/0049.002-linked-values.rfc.md#decision).
The compiler prints a Lean **question** about a portable K function
and a private machine body. An author supplies the proof. The
compiler never executes the proof or selects a body on this basis.

## One proof

Run from the repository root with the pinned Lean toolchain installed.

```sh
cargo build --offline -p laser-cli
d=examples/crossing
v="$d/values_proof"
work=$(mktemp -d)
target/debug/laser query region "$d/paired.lsrk" "$d/splits/pair.lsrm" \
  --value-input > "$work/input.lean"
cat "$work/input.lean" "$v/Common.lean" "$v/Pair.lean" > "$work/proof.lean"
cat >> "$work/proof.lean" <<'END'
theorem verified : Direct.AllInputs := Pairs.prove false Proof.first (by decide +kernel)
#print axioms verified
END
(cd lean/LaserCheck && lean -j2 -M 2048 -DwarningAsError=true "$work/proof.lean")
```

Expect only `propext`, `Classical.choice` and `Quot.sound`.
The input includes the [semantics](../../../lean/LaserCheck/LaserCheck/ValueModel.lean),
the portable command, the argument and register mapping, the result,
and all direct words in order. Unsupported K constructs are errors.
An unknown word prevents proving either claim. The numeric image
is a proposal at this stage. This command does no linking.

## Check the link and compare results

Use [the Darwin Arm64 setup](../README.md#replay) and Rust 1.99.1.
The [test](tests.rs) builds fresh Rust oracles. It needs no Ibex3 data.

```sh
cargo test --offline -p laser-cli --test outcomes linked_values:: \
  -- --ignored --nocapture --test-threads=1
```

Each positive trial uses the same input for Lean and for the digest
comparison. `test-region --replay … --caller … --exact-body --json`
checks the direct body in its test binary and reports
`value_input_blake3` for this question, including its final newline.
It reports `null` and a reason if the K quotation fails. A digest
does not cover the surrounding caller, admission conditions, proof
or outcome. Compare the source, listing, caller and direct-site
evidence as well. The complete test checks all six digests and
keeps `test_only` true, `proved` and `selectable` false.

| Caller | Direct body | Claim | Author proof |
|---|---|---|---|
| [paired](../paired.lsrk) | [25 words](../splits/pair.lsrm) | `AllInputs` | [Pair](Pair.lean), `short = false` |
| [clipped](../splits/clipped.lsrk) | [22 words](../splits/clipped.lsrm) | `EqualLengths` | [Pair](Pair.lean), `short = true` |
| [checked](../braid.lsrk) | [19 words](../braid.lsrm) | `AllInputs` | [Braid](Braid.lean) |

The two assignments in [Common](Common.lean) are x9 and x12, then
x12 and x9. The test also executes [both Lean projections](Observe.lean)
on the same Rust inputs. It compares the return, ordered writes
between models and final array against Rust. The invalid cuts must
leave the caller buffer unchanged and return 2. They never reach
the modeled loop.

[Refute](Refute.lean) extracts necessary results from a positive
claim. [Wrong](Wrong.lean) disproves six changed claims with concrete
inputs. [Access](Access.lean) moves a load ahead of its guard.
The visible projections still agree with one another. The universal
claim fails on access permission alone, both on entry and after
one successful iteration. [Changed](Changed.lean) alters only the portable helper.
[Short](Short.lean) refutes unrestricted use of the shorter body and
proves the arithmetic of the two clipped lengths and endpoints.
All negative controls stay in the models. A timeout or failed
proof script counts as a failed test.
