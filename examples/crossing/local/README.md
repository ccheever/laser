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

## Current limits

* One read or edit `Slice[u64]`, optional u64 inputs by value and a
  u64 result. One unannotated counted loop to the slice length,
  followed by the return. Index the current element. One store
  advances the cursor, or one load for a scan without a store.
* Start at zero with scalar initialization or use a consecutive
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

Normal builds are unchanged. For a loop over two edited views,
see the [hand listing](../splits/pair.lsrm).
