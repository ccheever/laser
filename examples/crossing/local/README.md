# Choose two registers for ordinary K

Run these examples from the repository root. The [experiment](../../../llp/0049.004-local-placement.rfc.md)
adds a test-only route from a checked K function to a private Arm64
region. [braid](../braid.lsrk) has no machine declarations. To see
the default choices, request the function alone. To choose registers,
add source locals by name.

```sh
cargo build --offline -p laser-cli
tmp=$(mktemp -d)
k=examples/crossing/braid.lsrk
laser=target/debug/laser
"$laser" query region "$k" --place-arm64=braid
"$laser" query region "$k" --place-arm64=braid,a=x9,b=x12
"$laser" query region "$k" --place-arm64=braid,a=x12,b=x9 --json
```

The first accumulator lives through the back edge in x9 in the
second command. Check the load, both operands of the XOR, the add
and the store in the expanded listing. Try `a=x9,b=x9` for a refusal.
Choosing x0 and x3 instead moves the cursor and count out of the way.
These are private registers inside the loop. A caller can still pay
to move values.

## Take over the instructions

```sh
pick=--place-arm64=braid,a=x9,b=x12
"$laser" query region "$k" "$pick" --listing > "$tmp/choice.lsrm"
"$laser" query region "$k" "$tmp/choice.lsrm" --json
"$laser" query region "$k" "$pick" --value-input --caller checked > "$tmp/check.lean"
```

The exported file is a complete, editable machine listing. Loading
it by path uses the usual graph rules. There is no continuing link
to the local placement request. After edits, ask again with the file
path and check the new words. `--value-input` prints a proof obligation.
See [the proof guide](../values_proof/README.md) and [the harness](linked.rs)
for what it takes to establish one.

## Replay the result

```sh
rustc +1.99.1 --edition=2024 -O examples/crossing/oracle.rs -o "$tmp/oracle"
"$tmp/oracle" > "$tmp/cases"
"$laser" query region "$k" "$pick" --replay "$tmp/cases" --strict
```

The following native trial requires Darwin Arm64 and Clang. Using a
placement request directly in `test-region` requires both `--exact-body`
and a caller. It checks the linked site against the requested words
and replays the cases. It does no Lean proof and enables no production
selection.

```sh
"$laser" test-region "$k" "$pick" --replay "$tmp/cases" --exact-body --caller checked --json
```

Try [integrate](integrate.lsrk) with
`--place-arm64=integrate,velocity=x9,position=x12` and its own
[case generator](oracle.rs). To reproduce the checks for both loops,
including the separate pinned Lean proofs in the last command, run

```sh
cargo test --offline -p laser-pilot region::tests::locals
cargo test --offline -p laser-cli --test outcomes placed::
cargo test --offline -p laser-cli --test outcomes linked_values::locals:: -- --ignored --nocapture --test-threads=1
```

Inspect the equivalent safe [Rust loops](loops.rs) independently with

```sh
rustc +1.99.1 --edition=2024 -O -C target-cpu=native --crate-type lib --emit=asm examples/crossing/local/loops.rs -o "$tmp/loops.s"
```

## Several views

Use the [ordinary two-edit helper](../paired.lsrk) without changing
its caller. Both views come from one checked split. The two guards
precede both loads. Each successful iteration writes the left word
and then the right word. A zero right word returns early.

```sh
d=examples/crossing
pair=--place-arm64=pair_edit,a=x9,b=x12
"$laser" query region "$d/paired.lsrk" "$pair" --listing
rustc +1.99.1 --edition=2024 -O "$d/splits/oracle.rs" -o "$tmp/paired"
"$tmp/paired" > "$tmp/outer"
"$laser" test-region "$d/paired.lsrk" "$pair" --replay "$tmp/outer" --exact-body --caller paired --json
```

The outer cases contain a buffer and a cut. To query the helper
alone, use two buffers instead.

```sh
echo '[1,2] [3] => 1 [12,2] [2]' > "$tmp/inner"
"$laser" query region "$d/paired.lsrk" "$pair" --replay "$tmp/inner" --strict
```

Try [offsets](offsets.lsrk) for two read views and a separate
edited output. The mixed caller is outside the current caller
proof language. The body still has a [separate proof](Offsets.lean).

```sh
cargo test --offline -p laser-pilot region::tests::joint
cargo test --offline -p laser-cli --test outcomes linked_values::joint:: -- --ignored --nocapture --test-threads=1
```

The [linked tests](joint.rs) exercise the original split caller and
two others. Only [prefix](../splits/prefix.lsrk) and
[clipped](../splits/clipped.lsrk) supply the required length relation
for the hand edit which removes the second countdown. The tests
also disprove that shorter implementation for unrestricted lengths.
See [the assessment](../../../llp/0049.005-joint-placement.rfc.md#decision).

## One countdown without clipping

The general caller can also request a minimum in one W register.
The views keep their original lengths and permissions. Using the
same `laser`, `tmp` and `outer` data as above, try

```sh
pick=--place-arm64=pair_edit,a=x9,b=x12,minlen@w2
"$laser" query region "$d/paired.lsrk" "$pick" --listing > "$tmp/shared.lsrm"
"$laser" query region "$d/paired.lsrk" "$pick" --value-input --caller paired > "$tmp/shared.lean"
"$laser" test-region "$d/paired.lsrk" "$pick" --replay "$tmp/outer" --exact-body --caller paired --json
"$laser" query region "$d/local/offsets.lsrk" --place-arm64=offsets,next=x1,minlen@w4 --listing
```

The listing binds `w2 = minlen(left,right)`. The private caller
supplies the smaller **element count** with arbitrary upper bits.
A hand listing can combine two or more distinct slice parameters.
Each participating view bounds the count. The author still has to
justify every use. The ordinary placement request always includes
every view and refuses a different source bound or a conflicting
register. For example, `a=x2,minlen@w2` conflicts.

[This edit](tail.lsrm) moves the left cursor to x8 and returns
in x0. The [tests](joint.rs) compare that listing with the
exported version, prove the body and caller again and replay both
versions. For a second edit, change only `returns x4` and the
two final `mov x4,` destinations to x0 in `shared.lsrm`. Keep the
cursor in x0 until it dies. The transfer proof needs no register
hint in this case. It compares the results at return separately.

The [left-first](left.lsrm) and [right-first](right.lsrm)
versions use that same convention. They differ by one moved
load. [Order.lean](Order.lean) proves the new order skips
the left word on failure and reuses the original value and
caller proofs. The [load-order trial](../../../llp/0049.006-shared-count.rfc.md#load-order)
gives the commands to check and time both.
See the [assessment](../../../llp/0049.006-shared-count.rfc.md#decision)
for the limit on reusing x0 and the [measurements](../../../llp/0049.006-shared-count.rfc.md#whole-calls)
for the cost of changing the call.

## Current limits

* Read or edit `Slice[u64]` parameters, optional u64 inputs by value
  and a u64 result. One unannotated counted loop followed by a
  return. With multiple views, start at zero and use the exact
  minimum of all lengths. The projector follows copied lengths and
  conditional assignments picking the smaller value using `<` or `>`.
  Index the current element. For each view one store advances its
  cursor, or one load for a scan without a store.
* Start at zero with scalar initialization or, for one view, use a consecutive
  seed prefix as in braid. Check its full length before any load.
  Short input and normal completion must return the same literal
  in the seeded form.
* Bind loads and single-expression scalar calls directly to locals.
  Use u64 locals, literals through 65535, `+%`, `^` and early returns
  guarded by equality with zero. Further region and proof input
  limits apply.
* Request unique u64 locals with uses. Parameters and compiler
  temporaries cannot be pinned. All source u64s keep separate
  locations, including unused ones. If x0 through x15 cannot also
  hold the bindings and expression scratch, the request fails.

Normal builds are unchanged. For an out-of-line private helper,
see the [hand listing](../splits/pair.lsrm).

## Why the load order matters

The [original private listing](../splits/pair.lsrm) passed its
value proof. One left word with no right words refutes the stronger
condition of making zero accesses. Reproduce that result with
the same `tmp` and `laser` variables. The body and caller question
already includes the caller model, so omit its import from the
transfer library.

```sh
d=examples/crossing
v="$d/values_proof"
proof="$tmp/old.lean"
"$laser" query region "$d/paired.lsrk" "$d/splits/pair.lsrm" --value-input --caller paired > "$proof"
tail -n +2 lean/LaserCheck/LaserCheck/BlockTransfer.lean >> "$proof"
cat "$v/Common.lean" "$d/local/Guard.lean" "$v/Refute.lean" "$d/local/ExtraRead.lean" >> "$proof"
(cd lean/LaserCheck && lean -j2 -M 2048 -DwarningAsError=true "$proof")
```

Expect `oldReads` to use only `propext`, `Classical.choice` and
`Quot.sound`. The [linked suite](joint.rs) proves the positive
statement on the three full projections.
