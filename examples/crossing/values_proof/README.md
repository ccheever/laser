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

## Include the caller

Use the same variables and working directory. This example connects the
shorter body to the actual K caller that clips just its left operand.

```sh
cat "$d/paired.lsrk" "$d/splits/prefix.lsrk" > "$work/pair.lsrk"
target/debug/laser query region "$work/pair.lsrk" "$d/splits/clipped.lsrm" \
  --value-input --caller prefix > "$work/caller.lean"
cat "$work/caller.lean" "$v/Common.lean" "$v/Pair.lean" "$v/Route.lean" \
  "$v/Connect.lean" "$v/Paths.lean" > "$work/outer.lean"
cat >> "$work/outer.lean" <<'END'
theorem outer : Direct.ConnectedTo (Split.spec true false) :=
  Split.connect true false Proof.first (by decide +kernel) (by split_views)
#print axioms outer
END
(cd lean/LaserCheck && lean -j2 -M 2048 -DwarningAsError=true "$work/outer.lean")
```

The two booleans in [the reference](Route.lean) choose whether
to clip the left and right views to the shorter length. The compiler
[quotes](../../../crates/laser-pilot/src/region/values/caller.rs)
the actual K caller independently. Its first argument must be an
editable u64 slice. Any remaining parameters are u64 scalars. It can
bind views and scalar locals, compare unsigned values, truncate to
u32, widen to u64, take and drop prefixes, branch and return early.
The final call must pass only editable u64 slices to the specified
region and return its result unchanged. No prior edits, loops,
intervening calls or postprocessing. Unsupported constructs fail.

[Composition](../../../lean/LaserCheck/LaserCheck/CallerModel.lean)
requires an exact match for the status or ordered child windows
on **every** valid parent input. It also requires a reachable call,
nonoverlapping child edits inside the parent, and the value proof
with permissions restricted to the actual children. Every body
precondition is discharged at the call. The early path preserves
the heap. The model starts with an initialized, aligned, exclusively
owned parent. Translation and the surrounding C code remain trusted.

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
`value_input_blake3` for the body and `caller_value_input_blake3` for
the combined question, each including its final newline. A missing
quotation has a null digest and a diagnostic. The combined input
starts with the exact body input. Neither digest includes the
author's reference dispatch, proof, theorem choice or its outcome.
The [test](tests.rs) names the expected theorem explicitly, checks
its axioms and verifies all eight combined digests. It keeps
`test_only` true, `proved` and `selectable` false.

| Caller | Direct body | Sufficient length condition | Dispatch proof |
|---|---|---|---|
| [paired](../paired.lsrk) | [25 words](../splits/pair.lsrm) | Any | [Split](Connect.lean), neither clipped |
| [clipped](../splits/clipped.lsrk) | [22 words](../splits/clipped.lsrm) | Equal | [Split](Connect.lean), both clipped |
| [prefix](../splits/prefix.lsrk) | [22 words](../splits/clipped.lsrm) | Left ≤ right | [Split](Connect.lean), left clipped |
| [checked](../braid.lsrk) | [19 words](../braid.lsrm) | Any | [Whole](Whole.lean), original slice |

The two assignments in [Common](Common.lean) are x9 and x12, then
x12 and x9. The test also executes [both Lean projections](Observe.lean)
on the same Rust inputs using the quoted caller. It compares the return, ordered writes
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
[Caller controls](rejections.rs) change the K source or the quoted
view operation. [Missing](Missing.lean) proves that omitting the
left clip breaks even the corresponding changed specification.
All negative controls stay in the models. A timeout or failed
proof script counts as a failed test.

## Change the machine listing

The same command also runs the [transfer tests](../transfer/README.md)
on four replacements. Each uses a changed numeric image and the
original author proof. The standalone proofs here are unchanged.

## Start with ordinary K locals

The [placement trial](../local/README.md) runs in this suite too.
The [additional tests](../local/linked.rs) use the same proof inputs
and linked replay without requiring an author-written listing.
They also check that changing the operation can falsify the value
claim while leaving both register choices intact.
